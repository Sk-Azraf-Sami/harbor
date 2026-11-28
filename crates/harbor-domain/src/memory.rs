use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemoryScope {
    /// Applies to every project.
    Central,
    /// Applies to one project.
    Local,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryFile {
    pub scope: MemoryScope,
    pub name: String,
    pub path: String,
    pub content: String,
    /// An estimate from the file size; the real count depends on the model's tokenizer.
    pub tokens: u32,
}
