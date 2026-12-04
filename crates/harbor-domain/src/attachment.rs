use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttachmentKind {
    Image,
    Text,
}

/// Something pasted into a prompt, which Claude Code's terminal shows only as `[Image #3]` or `[Pasted text #2]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub kind: AttachmentKind,
    /// The number in the placeholder.
    pub number: u32,
    /// For an image, its type, such as `image/png`.
    pub mime: Option<String>,
    /// For pasted text, the text itself. Images are fetched one at a time, as they are large.
    pub text: Option<String>,
}

/// One pasted image, base64-encoded as it is stored in the session file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastedImage {
    pub mime: String,
    pub data: String,
}
