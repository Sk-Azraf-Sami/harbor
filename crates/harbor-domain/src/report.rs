use serde::{Deserialize, Serialize};

use crate::{DailyUsage, SessionId, TokenUsage};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageBucket {
    pub name: String,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUsage {
    pub session_id: SessionId,
    pub title: Option<String>,
    pub repo: String,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageReport {
    pub total: TokenUsage,
    pub sessions: u32,
    /// Only days with activity, oldest first.
    pub days: Vec<DailyUsage>,
    pub by_repo: Vec<UsageBucket>,
    pub by_model: Vec<UsageBucket>,
    pub top_sessions: Vec<SessionUsage>,
}
