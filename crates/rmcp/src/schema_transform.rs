#[cfg(feature = "server")]
use schemars::{
    Schema,
    transform::{Transform, transform_subschemas},
};

/// Schemars can emit non-standard `format` values like `uint32`/`uint` for unsigned ints.
/// Some MCP clients (e.g. Opencode's JSONSchema7 path) warn on unknown formats.
///
/// This transform strips any `format` that begins with `uint`.
#[cfg(feature = "server")]
#[derive(Debug, Clone, Default)]
pub struct StripUintFormats;

#[cfg(feature = "server")]
impl Transform for StripUintFormats {
    fn transform(&mut self, schema: &mut Schema) {
        if schema
            .get("format")
            .and_then(|v| v.as_str())
            .is_some_and(|fmt| fmt.starts_with("uint"))
        {
            schema.remove("format");
        }

        transform_subschemas(self, schema);
    }
}
