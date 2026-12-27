//! Error types for the MCP HTTP daemon and `stdio` bridge.

use agent_service::ServiceError;
use thiserror::Error;

/// Failure returned by [`crate::serve`], [`crate::start_server`],
/// [`crate::call_daemon`] or [`crate::run_stdio_bridge`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum McpError {
    /// Local filesystem or socket I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Daemon discovery, auto-start, or service lifecycle error.
    #[error("service error: {0}")]
    Service(#[from] ServiceError),
    /// HTTP client transport setup failed.
    #[error("HTTP transport error: {0}")]
    Http(#[from] reqwest::Error),
    /// The daemon could not start or accept the requested operation.
    #[error("daemon unavailable: {0}")]
    Unavailable(String),
    /// Dispatch began, but the caller could not confirm the outcome.
    #[error("{tool} reply unavailable: {detail}")]
    ReplyUnavailable {
        /// MCP tool name.
        tool: String,
        /// Failure reported by the peer.
        detail: String,
    },
    /// Invalid configuration parameter (`--port`, `--search-rps`, `--url`).
    #[error("invalid configuration: {0}")]
    Config(String),
}
