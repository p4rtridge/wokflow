//! Structured execution error types with diagnostic context.

use std::fmt;

/// Error returned when an internal storage or slot invariant fails during execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionError {
    /// A slot index exceeded the workflow's declared module count.
    InvalidSlot {
        workflow: Option<&'static str>,
        slot: usize,
        slot_count: usize,
    },
    /// A required input or target value was not present in its expected slot.
    MissingValue {
        workflow: Option<&'static str>,
        slot: usize,
        module: Option<&'static str>,
    },
    /// A module attempted to write to a slot that already contained a value.
    OccupiedSlot {
        workflow: Option<&'static str>,
        slot: usize,
        module: Option<&'static str>,
    },
    /// A value stored in a slot did not match the requested concrete Rust type.
    TypeMismatch {
        workflow: Option<&'static str>,
        slot: usize,
        module: Option<&'static str>,
        expected: &'static str,
        declared_output: Option<&'static str>,
    },
}

impl fmt::Display for ExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSlot {
                workflow,
                slot,
                slot_count,
            } => {
                write_workflow_prefix(f, *workflow)?;
                write!(f, "invalid slot {slot} (valid slot count: {slot_count})")
            }
            Self::MissingValue {
                workflow,
                slot,
                module,
            } => {
                write_workflow_prefix(f, *workflow)?;
                write!(f, "missing value at slot {slot}")?;
                write_module_suffix(f, *module)
            }
            Self::OccupiedSlot {
                workflow,
                slot,
                module,
            } => {
                write_workflow_prefix(f, *workflow)?;
                write!(f, "slot {slot}")?;
                write_module_suffix(f, *module)?;
                f.write_str(" is already occupied")
            }
            Self::TypeMismatch {
                workflow,
                slot,
                module,
                expected,
                declared_output,
            } => {
                write_workflow_prefix(f, *workflow)?;
                write!(f, "type mismatch at slot {slot}")?;
                write_module_suffix(f, *module)?;
                write!(f, ": expected `{expected}`")?;
                if let Some(output) = declared_output {
                    write!(f, ", declared output `{output}`")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ExecutionError {}

fn write_workflow_prefix(f: &mut fmt::Formatter<'_>, workflow: Option<&str>) -> fmt::Result {
    if let Some(name) = workflow {
        write!(f, "workflow `{name}`: ")?;
    }
    Ok(())
}

fn write_module_suffix(f: &mut fmt::Formatter<'_>, module: Option<&str>) -> fmt::Result {
    if let Some(name) = module {
        write!(f, " (module `{name}`)")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::ExecutionError;

    #[test]
    fn invalid_slot_display_includes_context() {
        let with_wf = ExecutionError::InvalidSlot {
            workflow: Some("PriceWorkflow"),
            slot: 7,
            slot_count: 4,
        };
        let msg = with_wf.to_string();
        assert!(msg.contains("PriceWorkflow"), "got: {msg}");
        assert!(msg.contains("7"), "got: {msg}");
        assert!(msg.contains("4"), "got: {msg}");

        let without_wf = ExecutionError::InvalidSlot {
            workflow: None,
            slot: 3,
            slot_count: 2,
        };
        let msg2 = without_wf.to_string();
        assert!(!msg2.contains("workflow"), "got: {msg2}");
        assert!(msg2.contains("3"), "got: {msg2}");
        assert!(msg2.contains("2"), "got: {msg2}");
    }

    #[test]
    fn missing_value_display_includes_context() {
        let with_ctx = ExecutionError::MissingValue {
            workflow: Some("PriceWorkflow"),
            slot: 2,
            module: Some("shop::load_prices"),
        };
        let msg = with_ctx.to_string();
        assert!(msg.contains("PriceWorkflow"), "got: {msg}");
        assert!(msg.contains("2"), "got: {msg}");
        assert!(msg.contains("shop::load_prices"), "got: {msg}");

        let bare = ExecutionError::MissingValue {
            workflow: None,
            slot: 1,
            module: None,
        };
        let msg2 = bare.to_string();
        assert!(!msg2.contains("workflow"), "got: {msg2}");
        assert!(!msg2.contains("module"), "got: {msg2}");
        assert!(msg2.contains("1"), "got: {msg2}");
    }

    #[test]
    fn occupied_slot_display_includes_context() {
        let with_ctx = ExecutionError::OccupiedSlot {
            workflow: Some("PriceWorkflow"),
            slot: 0,
            module: Some("shop::receipt"),
        };
        let msg = with_ctx.to_string();
        assert!(msg.contains("PriceWorkflow"), "got: {msg}");
        assert!(msg.contains("0"), "got: {msg}");
        assert!(msg.contains("shop::receipt"), "got: {msg}");
        assert!(msg.contains("occupied"), "got: {msg}");
    }

    #[test]
    fn type_mismatch_display_includes_context_and_implements_error() {
        let err = ExecutionError::TypeMismatch {
            workflow: Some("PriceWorkflow"),
            slot: 1,
            module: Some("shop::shipping"),
            expected: "Subtotal",
            declared_output: Some("Shipping"),
        };
        let msg = err.to_string();
        assert!(msg.contains("PriceWorkflow"), "got: {msg}");
        assert!(msg.contains("1"), "got: {msg}");
        assert!(msg.contains("shop::shipping"), "got: {msg}");
        assert!(msg.contains("Subtotal"), "got: {msg}");
        assert!(msg.contains("Shipping"), "got: {msg}");

        let bare = ExecutionError::TypeMismatch {
            workflow: None,
            slot: 0,
            module: None,
            expected: "u64",
            declared_output: None,
        };
        let msg2 = bare.to_string();
        assert!(msg2.contains("u64"), "got: {msg2}");
        assert!(!msg2.contains("declared output"), "got: {msg2}");

        let dyn_err: &dyn Error = &err;
        assert!(dyn_err.source().is_none());
    }
}
