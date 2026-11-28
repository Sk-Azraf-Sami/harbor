use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    Once,
    Daily,
}

/// A prompt to start in a project folder at a set time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    /// Zero until it has been saved.
    pub id: u32,
    pub name: String,
    pub cwd: String,
    pub prompt: String,
    pub model: Option<String>,
    pub next_unix: u64,
    pub repeat: Repeat,
    pub enabled: bool,
    pub last_run_unix: Option<u64>,
}
