//! Per-run typed value storage and sequential synchronous workflow execution.

use std::any::{Any, type_name};

use crate::error::ExecutionError;
use crate::module::{ModuleInfo, Producer};
use crate::planner::{CompiledWorkflow, TargetPlan};

/// Per-run indexed storage holding each produced module value once.
#[doc(hidden)]
pub struct ValueStore {
    workflow: Option<&'static str>,
    modules: &'static [ModuleInfo],
    slots: Vec<Option<Box<dyn Any>>>,
}

impl ValueStore {
    /// Creates an unattached store with `slot_count` empty slots.
    pub fn new(slot_count: usize) -> Self {
        let mut slots = Vec::with_capacity(slot_count);
        slots.resize_with(slot_count, || None);
        Self {
            workflow: None,
            modules: &[],
            slots,
        }
    }

    /// Creates a store attached to workflow diagnostic metadata.
    pub fn for_workflow(workflow: &'static str, modules: &'static [ModuleInfo]) -> Self {
        let mut slots = Vec::with_capacity(modules.len());
        slots.resize_with(modules.len(), || None);
        Self {
            workflow: Some(workflow),
            modules,
            slots,
        }
    }

    /// Inserts an owned value into an empty slot.
    pub fn insert<T: 'static>(&mut self, slot: usize, value: T) -> Result<(), ExecutionError> {
        let Some(entry) = self.slots.get_mut(slot) else {
            return Err(ExecutionError::InvalidSlot {
                workflow: self.workflow,
                slot,
                slot_count: self.slots.len(),
            });
        };
        if entry.is_some() {
            return Err(ExecutionError::OccupiedSlot {
                workflow: self.workflow,
                slot,
                module: self.module_name(slot),
            });
        }
        *entry = Some(Box::new(value));
        Ok(())
    }

    /// Borrows a stored value by shared reference without requiring `Clone`, `Send`, or `Sync`.
    pub fn get<T: 'static>(&self, slot: usize) -> Result<&T, ExecutionError> {
        let Some(entry) = self.slots.get(slot) else {
            return Err(ExecutionError::InvalidSlot {
                workflow: self.workflow,
                slot,
                slot_count: self.slots.len(),
            });
        };
        let Some(boxed) = entry.as_deref() else {
            return Err(ExecutionError::MissingValue {
                workflow: self.workflow,
                slot,
                module: self.module_name(slot),
            });
        };
        boxed
            .downcast_ref::<T>()
            .ok_or(ExecutionError::TypeMismatch {
                workflow: self.workflow,
                slot,
                module: self.module_name(slot),
                expected: type_name::<T>(),
                declared_output: self.declared_output(slot),
            })
    }

    /// Moves an owned value out of a slot.
    pub fn take<T: 'static>(&mut self, slot: usize) -> Result<T, ExecutionError> {
        let Some(entry) = self.slots.get_mut(slot) else {
            return Err(ExecutionError::InvalidSlot {
                workflow: self.workflow,
                slot,
                slot_count: self.slots.len(),
            });
        };
        let Some(boxed) = entry.take() else {
            return Err(ExecutionError::MissingValue {
                workflow: self.workflow,
                slot,
                module: self.module_name(slot),
            });
        };
        match boxed.downcast::<T>() {
            Ok(value) => Ok(*value),
            Err(original) => {
                *entry = Some(original);
                Err(ExecutionError::TypeMismatch {
                    workflow: self.workflow,
                    slot,
                    module: self.module_name(slot),
                    expected: type_name::<T>(),
                    declared_output: self.declared_output(slot),
                })
            }
        }
    }

    fn module_name(&self, slot: usize) -> Option<&'static str> {
        self.modules.get(slot).map(ModuleInfo::name)
    }

    fn declared_output(&self, slot: usize) -> Option<&'static str> {
        self.modules.get(slot).map(ModuleInfo::output)
    }
}

/// Generated invocation adapter for a `#[module]` function inside workflow `W`.
#[doc(hidden)]
pub trait Invoke<W> {
    fn invoke(store: &mut ValueStore, slot: usize) -> Result<(), ExecutionError>;
}

/// Function pointer type stored in a workflow's static invoker table.
#[doc(hidden)]
pub type Invoker = fn(&mut ValueStore, usize) -> Result<(), ExecutionError>;

/// Links a compiled workflow to its declaration-indexed module invokers.
#[doc(hidden)]
pub trait ExecutableWorkflow: CompiledWorkflow {
    const INVOKERS: &'static [Invoker];
}

/// Executes a compiled workflow sequentially for target type `T` using fresh per-run storage.
#[doc(hidden)]
pub fn run_workflow<W, T, const N: usize>() -> Result<T, ExecutionError>
where
    W: ExecutableWorkflow + TargetPlan<T, N> + Producer<T>,
    T: 'static,
{
    let plan = W::TARGET_PLAN_REF;
    let mut store = ValueStore::for_workflow(W::NAME, W::MODULES);
    for &slot in plan.indices() {
        let Some(&invoker) = W::INVOKERS.get(slot) else {
            return Err(ExecutionError::InvalidSlot {
                workflow: Some(W::NAME),
                slot,
                slot_count: W::INVOKERS.len(),
            });
        };
        invoker(&mut store, slot)?;
    }
    store.take::<T>(<W as Producer<T>>::MODULE_INDEX)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{ExecutableWorkflow, Invoker, ValueStore, run_workflow};
    use crate::error::ExecutionError;
    use crate::module::{ModuleInfo, Producer};
    use crate::planner::{CompiledWorkflow, OrderAccess};

    struct NonCloneLocal {
        marker: Rc<Cell<u32>>,
    }

    const MODULES: [ModuleInfo; 3] = [
        ModuleInfo::new("demo::source", &[], "u32"),
        ModuleInfo::new("demo::target", &["u32"], "String"),
        ModuleInfo::new("demo::unrelated", &["u32"], "bool"),
    ];

    #[test]
    fn store_borrows_non_clone_non_send_non_sync_by_shared_identity_and_takes_owned() {
        let mut store = ValueStore::for_workflow("Demo", &MODULES);
        let rc = Rc::new(Cell::new(42));
        store
            .insert(0, NonCloneLocal { marker: rc.clone() })
            .expect("insert must succeed");

        let first = store
            .get::<NonCloneLocal>(0)
            .expect("first borrow must succeed");
        let second = store
            .get::<NonCloneLocal>(0)
            .expect("second borrow must succeed");
        assert!(std::ptr::eq(first, second));
        assert_eq!(first.marker.get(), 42);

        let owned = store
            .take::<NonCloneLocal>(0)
            .expect("take must move owned value");
        assert_eq!(owned.marker.get(), 42);

        let missing = store.get::<NonCloneLocal>(0);
        assert_eq!(
            missing.err(),
            Some(ExecutionError::MissingValue {
                workflow: Some("Demo"),
                slot: 0,
                module: Some("demo::source"),
            })
        );
    }

    #[test]
    fn store_reports_enriched_invalid_slot_occupied_missing_and_type_mismatch() {
        let mut store = ValueStore::for_workflow("Demo", &MODULES);

        assert_eq!(
            store.insert(3, 1u32),
            Err(ExecutionError::InvalidSlot {
                workflow: Some("Demo"),
                slot: 3,
                slot_count: 3,
            })
        );
        assert_eq!(
            store.get::<u32>(3).err(),
            Some(ExecutionError::InvalidSlot {
                workflow: Some("Demo"),
                slot: 3,
                slot_count: 3,
            })
        );
        assert_eq!(
            store.take::<u32>(3),
            Err(ExecutionError::InvalidSlot {
                workflow: Some("Demo"),
                slot: 3,
                slot_count: 3,
            })
        );

        assert_eq!(
            store.take::<u32>(0),
            Err(ExecutionError::MissingValue {
                workflow: Some("Demo"),
                slot: 0,
                module: Some("demo::source"),
            })
        );

        store.insert(0, 10u32).expect("first insert must succeed");
        assert_eq!(
            store.insert(0, 20u32),
            Err(ExecutionError::OccupiedSlot {
                workflow: Some("Demo"),
                slot: 0,
                module: Some("demo::source"),
            })
        );

        assert_eq!(
            store.get::<String>(0).err(),
            Some(ExecutionError::TypeMismatch {
                workflow: Some("Demo"),
                slot: 0,
                module: Some("demo::source"),
                expected: std::any::type_name::<String>(),
                declared_output: Some("u32"),
            })
        );

        // Failed take must report TypeMismatch and preserve the stored value.
        assert_eq!(
            store.take::<String>(0),
            Err(ExecutionError::TypeMismatch {
                workflow: Some("Demo"),
                slot: 0,
                module: Some("demo::source"),
                expected: std::any::type_name::<String>(),
                declared_output: Some("u32"),
            })
        );
        assert_eq!(store.take::<u32>(0), Ok(10));
    }

    #[test]
    fn unattached_store_reports_none_for_workflow_and_module_metadata() {
        let mut store = ValueStore::new(1);
        assert_eq!(
            store.get::<u32>(0).err(),
            Some(ExecutionError::MissingValue {
                workflow: None,
                slot: 0,
                module: None,
            })
        );
        store.insert(0, 7u32).expect("insert must succeed");
        assert_eq!(
            store.get::<i32>(0).err(),
            Some(ExecutionError::TypeMismatch {
                workflow: None,
                slot: 0,
                module: None,
                expected: std::any::type_name::<i32>(),
                declared_output: None,
            })
        );
    }

    static SOURCE_RUNS: AtomicUsize = AtomicUsize::new(0);
    static TARGET_RUNS: AtomicUsize = AtomicUsize::new(0);
    static UNRELATED_RUNS: AtomicUsize = AtomicUsize::new(0);

    struct MockWorkflow;

    impl CompiledWorkflow for MockWorkflow {
        const NAME: &'static str = "MockWorkflow";
        const MODULES: &'static [ModuleInfo] = &MODULES;
    }

    impl OrderAccess<3> for MockWorkflow {
        const DEPS: [&'static [usize]; 3] = [&[], &[0], &[0]];
    }

    impl<Consumer> Producer<u32, Consumer> for MockWorkflow {
        const MODULE_INDEX: usize = 0;
    }

    impl<Consumer> Producer<String, Consumer> for MockWorkflow {
        const MODULE_INDEX: usize = 1;
    }

    impl<Consumer> Producer<bool, Consumer> for MockWorkflow {
        const MODULE_INDEX: usize = 2;
    }

    fn invoke_source(store: &mut ValueStore, slot: usize) -> Result<(), ExecutionError> {
        let n = SOURCE_RUNS.fetch_add(1, Ordering::SeqCst) + 1;
        store.insert(slot, u32::try_from(n * 10).unwrap_or(0))
    }

    fn invoke_target(store: &mut ValueStore, slot: usize) -> Result<(), ExecutionError> {
        TARGET_RUNS.fetch_add(1, Ordering::SeqCst);
        let value = *store.get::<u32>(0)?;
        store.insert(slot, format!("val={value}"))
    }

    fn invoke_unrelated(store: &mut ValueStore, slot: usize) -> Result<(), ExecutionError> {
        UNRELATED_RUNS.fetch_add(1, Ordering::SeqCst);
        let value = *store.get::<u32>(0)?;
        store.insert(slot, value > 0)
    }

    impl ExecutableWorkflow for MockWorkflow {
        const INVOKERS: &'static [Invoker] = &[invoke_source, invoke_target, invoke_unrelated];
    }

    #[test]
    fn run_workflow_executes_selected_plan_once_per_run_and_skips_unrelated_branch() {
        SOURCE_RUNS.store(0, Ordering::SeqCst);
        TARGET_RUNS.store(0, Ordering::SeqCst);
        UNRELATED_RUNS.store(0, Ordering::SeqCst);

        let first = run_workflow::<MockWorkflow, String, 3>().expect("first run must succeed");
        assert_eq!(first, "val=10");
        assert_eq!(SOURCE_RUNS.load(Ordering::SeqCst), 1);
        assert_eq!(TARGET_RUNS.load(Ordering::SeqCst), 1);
        assert_eq!(UNRELATED_RUNS.load(Ordering::SeqCst), 0);

        let second = run_workflow::<MockWorkflow, String, 3>().expect("second run must succeed");
        assert_eq!(second, "val=20");
        assert_eq!(SOURCE_RUNS.load(Ordering::SeqCst), 2);
        assert_eq!(TARGET_RUNS.load(Ordering::SeqCst), 2);
        assert_eq!(UNRELATED_RUNS.load(Ordering::SeqCst), 0);
    }

    struct ShortInvokersWorkflow;

    impl CompiledWorkflow for ShortInvokersWorkflow {
        const NAME: &'static str = "ShortInvokersWorkflow";
        const MODULES: &'static [ModuleInfo] = &MODULES;
    }

    impl OrderAccess<3> for ShortInvokersWorkflow {
        const DEPS: [&'static [usize]; 3] = [&[], &[0], &[0]];
    }

    impl<Consumer> Producer<String, Consumer> for ShortInvokersWorkflow {
        const MODULE_INDEX: usize = 1;
    }

    impl ExecutableWorkflow for ShortInvokersWorkflow {
        const INVOKERS: &'static [Invoker] = &[invoke_source];
    }

    #[test]
    fn run_workflow_reports_invalid_slot_when_invoker_table_is_short() {
        let result = run_workflow::<ShortInvokersWorkflow, String, 3>();
        assert_eq!(
            result,
            Err(ExecutionError::InvalidSlot {
                workflow: Some("ShortInvokersWorkflow"),
                slot: 1,
                slot_count: 1,
            })
        );
    }
}
