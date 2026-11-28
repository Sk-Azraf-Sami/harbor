use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LiveState {
    /// Claude is working.
    Running,
    /// Claude has stopped to ask something, usually permission to use a tool.
    Waiting,
    /// Claude finished its turn and the next move is the user's.
    Done,
}

/// What a running Claude Code session last reported about itself through Harbor's plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStatus {
    pub session_id: String,
    pub state: LiveState,
    /// Claude Code's own words when it is waiting, such as which tool it wants to use.
    pub message: Option<String>,
    pub cwd: Option<String>,
    pub updated_unix: u64,
}
