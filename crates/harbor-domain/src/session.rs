use serde::{Deserialize, Serialize};

use crate::{DailyUsage, TokenUsage};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(pub String);

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDetails {
    pub title: Option<String>,
    pub cwd: Option<String>,
    pub git_branch: Option<String>,
    pub model: Option<String>,
    pub permission_mode: Option<String>,
    pub messages: u32,
    pub usage: TokenUsage,
    /// Context held by the most recent turn, not a running total.
    pub context_tokens: u64,
    pub daily: Vec<DailyUsage>,
}

impl SessionDetails {
    /// The last folder name of the start folder, or a label for the home folder.
    pub fn repo_name(&self) -> String {
        let Some(cwd) = self.cwd.as_deref() else {
            return "Unknown folder".into();
        };
        let parts: Vec<_> = cwd.split('/').filter(|p| !p.is_empty()).collect();
        match parts.as_slice() {
            ["home" | "Users", _] | [] => "Home folder".into(),
            [.., last] => (*last).to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: SessionId,
    pub project: String,
    pub updated_unix: Option<u64>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(flatten)]
    pub details: SessionDetails,
}
