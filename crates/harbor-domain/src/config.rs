use serde::{Deserialize, Serialize};

use crate::MemoryScope;

/// An MCP server as configured. Environment values and headers are never read into this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServer {
    pub scope: MemoryScope,
    pub name: String,
    /// `stdio`, `http` or `sse`.
    pub transport: String,
    /// The command line or the address, with any query string removed.
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hook {
    pub scope: MemoryScope,
    pub event: String,
    pub matcher: Option<String>,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRule {
    pub scope: MemoryScope,
    /// `allow`, `ask` or `deny`.
    pub kind: String,
    pub rule: String,
}

/// What Claude Code is set up with, read from its settings files. Read-only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeConfig {
    pub mcp: Vec<McpServer>,
    pub hooks: Vec<Hook>,
    pub permissions: Vec<PermissionRule>,
}
