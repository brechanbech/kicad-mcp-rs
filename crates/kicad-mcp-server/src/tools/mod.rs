//! Tool implementations, one submodule per backend.
//!
//! Each submodule owns its parameter structs (which derive `JsonSchema` so rmcp can
//! advertise the tool's input schema) and an async `execute`-style function. The
//! server's `#[tool]` methods are thin delegators to these, so the server file reads
//! as an index and the real work is grouped by backend.

use rmcp::ErrorData as McpError;

#[cfg(feature = "ipc")]
pub mod board;
pub mod export;
#[cfg(feature = "files")]
pub mod project;
#[cfg(feature = "schematic")]
pub mod schematic;

/// Maps an access-layer error into an MCP protocol error.
///
/// A disabled/missing backend is a client-facing "bad request" (they asked for a
/// capability this build doesn't have); everything else is an internal error.
///
/// The message carries the whole source chain, not just the top-level kind: "kicad-cli
/// invocation failed" alone can't tell a missing binary from a failed run.
// Takes the error by value so it reads as a point-free `.map_err(to_mcp)` at call
// sites; the body only needs a borrow, hence the allow.
#[allow(clippy::needless_pass_by_value)]
pub(crate) fn to_mcp(err: kicad_access::Error) -> McpError {
    let message = error_chain(&err);
    if err.is_backend_disabled() {
        McpError::invalid_params(message, None)
    } else {
        McpError::internal_error(message, None)
    }
}

/// Joins an error and its sources into one line: `outer: inner: innermost`.
fn error_chain(err: &dyn std::error::Error) -> String {
    let mut message = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}

#[cfg(test)]
mod tests {
    use std::fmt;

    use super::error_chain;

    #[derive(Debug)]
    struct Layer(&'static str, Option<Box<Layer>>);

    impl fmt::Display for Layer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.0)
        }
    }

    impl std::error::Error for Layer {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            self.1
                .as_deref()
                .map(|e| e as &(dyn std::error::Error + 'static))
        }
    }

    #[test]
    fn error_chain_joins_every_source() {
        let err = Layer(
            "kicad-cli invocation failed",
            Some(Box::new(Layer(
                "could not start `/x/kicad-cli`",
                Some(Box::new(Layer("No such file or directory", None))),
            ))),
        );
        assert_eq!(
            error_chain(&err),
            "kicad-cli invocation failed: could not start `/x/kicad-cli`: No such file or directory"
        );
    }

    #[test]
    fn error_chain_without_a_source_is_just_the_message() {
        assert_eq!(error_chain(&Layer("plain", None)), "plain");
    }
}
