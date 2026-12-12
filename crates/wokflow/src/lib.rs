#![doc = include_str!("../../../README.md")]

mod error;
mod module;
mod planner;
mod runtime;

pub use error::ExecutionError;
pub use module::ModuleInfo;
pub use planner::Plan;
pub use wokflow_macros::{module, workflow};

#[doc(hidden)]
pub mod __private {
    pub use crate::module::{Dependencies, ModuleMetadata, Producer, RequestedOutput};
    pub use crate::planner::{
        CompileResult, CompiledWorkflow, OrderAccess, TargetPlan, compile_order, compile_target,
        is_connected,
    };
    pub use crate::runtime::{ExecutableWorkflow, Invoke, Invoker, ValueStore, run_workflow};
}
