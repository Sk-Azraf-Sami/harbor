use serde::{Deserialize, Serialize};

/// One of the plan's usage windows, as Claude Code reports it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanWindow {
    /// Claude Code's own name for the window, such as `five_hour` or `seven_day`.
    pub name: String,
    /// 0 to 100.
    pub used_percent: f64,
    /// Seconds since 1970, when known.
    pub resets_at: Option<u64>,
}

/// The context window of one session, as Claude Code measures it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveContext {
    pub session_id: String,
    /// The window's size in tokens.
    pub size: u64,
    pub used_percent: f64,
    pub updated_unix: u64,
}

/// What the status line last reported: the plan's limits, and each running session's context.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStatus {
    pub windows: Vec<PlanWindow>,
    /// When the limits were last reported.
    pub updated_unix: Option<u64>,
    pub contexts: Vec<LiveContext>,
}
