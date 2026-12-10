//! Compile-time DAG workflow library.

mod error;
mod module;
mod planner;
mod runtime;

pub use error::ExecutionError;
pub use module::ModuleInfo;
pub use planner::Plan;

#[doc(hidden)]
pub mod __private {
    pub use crate::module::{Dependencies, ModuleMetadata, Producer, RequestedOutput};
    pub use crate::planner::{
        CompileResult, CompiledWorkflow, OrderAccess, TargetPlan, compile_order, compile_target,
        is_connected,
    };
    pub use crate::runtime::{ExecutableWorkflow, Invoke, Invoker, ValueStore, run_workflow};
}
