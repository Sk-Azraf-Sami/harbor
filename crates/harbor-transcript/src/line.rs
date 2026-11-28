use serde::Deserialize;

/// One line of a Claude Code session file. Only the fields Harbor reads are listed;
/// the format is undocumented, so everything is optional.
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Line {
    #[serde(rename = "type")]
    pub kind: String,
    pub ai_title: Option<String>,
    pub cwd: Option<String>,
    pub git_branch: Option<String>,
    pub permission_mode: Option<String>,
    pub timestamp: Option<String>,
    pub is_meta: bool,
    pub is_sidechain: bool,
    pub message: Option<Message>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Message {
    pub id: Option<String>,
    pub model: Option<String>,
    pub content: Content,
    pub usage: Option<RawUsage>,
}

#[derive(Deserialize, Default)]
#[serde(untagged)]
pub(crate) enum Content {
    Text(String),
    Blocks(Vec<Block>),
    #[default]
    None,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct Block {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: Option<String>,
    pub name: Option<String>,
    pub input: Option<serde_json::Value>,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
pub(crate) struct RawUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_input_tokens: u64,
    pub cache_creation_input_tokens: u64,
}

impl From<RawUsage> for harbor_domain::TokenUsage {
    fn from(raw: RawUsage) -> Self {
        Self {
            input: raw.input_tokens,
            output: raw.output_tokens,
            cache_read: raw.cache_read_input_tokens,
            cache_write: raw.cache_creation_input_tokens,
        }
    }
}

pub(crate) fn parse(line: &str) -> Option<Line> {
    serde_json::from_str(line).ok()
}
