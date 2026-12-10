//! Module metadata and compile-time dependency resolution traits.

/// Static diagnostic metadata describing a declared workflow module.
///
/// Textual type descriptions are for inspection and diagnostics only;
/// dependency edges are resolved by Rust type identity at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleInfo {
    name: &'static str,
    inputs: &'static [&'static str],
    output: &'static str,
}

impl ModuleInfo {
    #[doc(hidden)]
    pub const fn new(
        name: &'static str,
        inputs: &'static [&'static str],
        output: &'static str,
    ) -> Self {
        Self {
            name,
            inputs,
            output,
        }
    }

    /// Returns the module's qualified function name.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns textual descriptions of the module's input types in parameter order.
    pub const fn inputs(&self) -> &'static [&'static str] {
        self.inputs
    }

    /// Returns a textual description of the module's output type.
    pub const fn output(&self) -> &'static str {
        self.output
    }
}

/// Marker consumer type used when a caller requests a target output directly.
#[doc(hidden)]
pub struct RequestedOutput;

/// Compile-time metadata implemented by the hidden marker type of a `#[module]` function.
#[doc(hidden)]
pub trait ModuleMetadata {
    type Output: 'static;
    const INFO: ModuleInfo;
}

/// Maps an output type `T` to its producing module's declaration-local slot index in a workflow.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "workflow `{Self}` has no producer for `{T}` required by `{Consumer}`",
    label = "no module in `{Self}` produces `{T}`",
    note = "add a `#[wokflow::module]` function returning `{T}` to `{Self}`"
)]
pub trait Producer<T, Consumer = RequestedOutput> {
    const MODULE_INDEX: usize;
}

/// Resolves the declaration-local slot indices of a module's dependencies inside workflow `W`.
#[doc(hidden)]
pub trait Dependencies<W> {
    const DEPS: &'static [usize];
}

#[cfg(test)]
mod tests {
    use super::ModuleInfo;

    #[test]
    fn module_info_exposes_name_inputs_and_output() {
        const INPUTS: &[&str] = &["Prices", "Discount"];
        const INFO: ModuleInfo = ModuleInfo::new("shop::subtotal", INPUTS, "Subtotal");

        assert_eq!(INFO.name(), "shop::subtotal");
        assert_eq!(INFO.inputs(), &["Prices", "Discount"]);
        assert_eq!(INFO.output(), "Subtotal");
    }
}
