use serde::{Deserialize, Serialize};

use crate::{DailyUsage, HourUsage, TokenUsage};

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
    /// The most context the session has ever held. Tells a large-window session from a standard one
    /// even after compacting has brought it back down.
    #[serde(default)]
    pub peak_context_tokens: u64,
    pub daily: Vec<DailyUsage>,
    /// The last eight days, hour by hour and model by model.
    #[serde(default)]
    pub hourly: Vec<HourUsage>,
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

/// What the user has attached to a session inside Harbor. Kept apart from Claude Code's own files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionMark {
    pub pinned: bool,
    pub archived: bool,
    pub title: Option<String>,
    pub folder: Option<u32>,
}

/// A folder the user made in Harbor to group sessions. It has nothing to do with folders on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: SessionId,
    pub project: String,
    pub updated_unix: Option<u64>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub archived: bool,
    /// True when `title` is one the user typed in Harbor, not the one Claude Code recorded.
    #[serde(default)]
    pub renamed: bool,
    #[serde(default)]
    pub folder_id: Option<u32>,
    #[serde(flatten)]
    pub details: SessionDetails,
}
