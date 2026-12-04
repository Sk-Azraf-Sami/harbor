use std::{
    collections::BTreeMap,
    fs,
    io::{BufRead, BufReader},
    path::Path,
};

use harbor_domain::{Attachment, AttachmentKind, PastedImage};
use serde_json::Value;

const MAX_TEXT_BYTES: usize = 512 * 1024;
const IMAGE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/// Each numbered image in a session file, with the block that holds it. Lines without the marker are
/// skipped before parsing, because a line with an image in it is megabytes long.
fn images(reader: impl BufRead, mut found: impl FnMut(u32, &Value)) {
    for text in reader.lines().map_while(Result::ok) {
        if !text.contains("\"imagePasteIds\"") {
            continue;
        }
        let Ok(line) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let numbers = line["imagePasteIds"].as_array().into_iter().flatten();
        let blocks = line["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| b["type"] == "image");
        // The ids and the image blocks are written in the same order.
        for (number, block) in numbers.zip(blocks) {
            if let Some(number) = number.as_u64().and_then(|n| u32::try_from(n).ok()) {
                found(number, block);
            }
        }
    }
}

fn mime_of(block: &Value) -> Option<&str> {
    block["source"]["media_type"]
        .as_str()
        .filter(|m| IMAGE_TYPES.contains(m))
}

pub fn read_image(reader: impl BufRead, wanted: u32) -> Option<PastedImage> {
    let mut image = None;
    images(reader, |number, block| {
        if number != wanted {
            return;
        }
        if let (Some(mime), Some(data)) = (mime_of(block), block["source"]["data"].as_str()) {
            image = Some(PastedImage {
                mime: mime.into(),
                data: data.into(),
            });
        }
    });
    image
}

/// Pasted text is not in the session file under its number; Claude Code keeps it in its prompt history,
/// either inline or, for long pastes, as a file named after a hash.
fn pasted_text(claude_dir: &Path, session_id: &str) -> BTreeMap<u32, String> {
    let mut found = BTreeMap::new();
    let Ok(history) = fs::File::open(claude_dir.join("history.jsonl")) else {
        return found;
    };
    for text in BufReader::new(history).lines().map_while(Result::ok) {
        if !text.contains(session_id) || !text.contains("\"pastedContents\"") {
            continue;
        }
        let Ok(line) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if line["sessionId"] != session_id {
            continue;
        }
        for paste in line["pastedContents"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(_, v)| v)
        {
            let Some(number) = paste["id"].as_u64().and_then(|n| u32::try_from(n).ok()) else {
                continue;
            };
            if paste["type"] != "text" {
                continue;
            }
            let inline = paste["content"].as_str().map(str::to_string);
            let stored = || {
                let hash = paste["contentHash"].as_str()?;
                // The hash names a file, so it must be nothing but hex.
                let plain = !hash.is_empty() && hash.chars().all(|c| c.is_ascii_hexdigit());
                plain
                    .then(|| {
                        fs::read_to_string(
                            claude_dir.join("paste-cache").join(format!("{hash}.txt")),
                        )
                        .ok()
                    })
                    .flatten()
            };
            if let Some(mut text) = inline.filter(|t| !t.is_empty()).or_else(stored) {
                if text.len() > MAX_TEXT_BYTES {
                    let mut cut = MAX_TEXT_BYTES;
                    while !text.is_char_boundary(cut) {
                        cut -= 1;
                    }
                    text.truncate(cut);
                }
                found.insert(number, text);
            }
        }
    }
    found
}

/// Everything pasted into a session: images from its own file, text from Claude Code's prompt history.
pub fn read_attachments(
    reader: impl BufRead,
    claude_dir: &Path,
    session_id: &str,
) -> Vec<Attachment> {
    let mut pictures = BTreeMap::new();
    images(reader, |number, block| {
        if let Some(mime) = mime_of(block) {
            pictures.insert(number, mime.to_string());
        }
    });
    let pictures = pictures.into_iter().map(|(number, mime)| Attachment {
        kind: AttachmentKind::Image,
        number,
        mime: Some(mime),
        text: None,
    });
    let texts = pasted_text(claude_dir, session_id)
        .into_iter()
        .map(|(number, text)| Attachment {
            kind: AttachmentKind::Text,
            number,
            mime: None,
            text: Some(text),
        });
    pictures.chain(texts).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = r#"{"type":"user","message":{"content":"no images here"}}
{"type":"user","imagePasteIds":[3,4],"message":{"content":[{"type":"text","text":"look"},{"type":"image","source":{"type":"base64","media_type":"image/png","data":"AAAA"}},{"type":"image","source":{"type":"base64","media_type":"image/jpeg","data":"BBBB"}}]}}
{"type":"user","imagePasteIds":[5],"message":{"content":[{"type":"image","source":{"type":"base64","media_type":"text/html","data":"CCCC"}}]}}
"#;

    #[test]
    fn finds_numbered_images_and_refuses_other_types() {
        let dir = std::env::temp_dir().join(format!("harbor-attach-none-{}", std::process::id()));
        let all = read_attachments(SESSION.as_bytes(), &dir, "s");
        let seen: Vec<_> = all.iter().map(|a| (a.number, a.mime.as_deref())).collect();
        assert_eq!(seen, [(3, Some("image/png")), (4, Some("image/jpeg"))]);
        assert_eq!(read_image(SESSION.as_bytes(), 4).unwrap().data, "BBBB");
        assert!(read_image(SESSION.as_bytes(), 5).is_none());
        assert!(read_image(SESSION.as_bytes(), 9).is_none());
    }

    #[test]
    fn reads_pasted_text_for_one_session_inline_or_from_the_cache() {
        let dir = std::env::temp_dir().join(format!("harbor-attach-{}", std::process::id()));
        fs::create_dir_all(dir.join("paste-cache")).unwrap();
        fs::write(dir.join("paste-cache/abc123.txt"), "long paste").unwrap();
        fs::write(
            dir.join("history.jsonl"),
            r#"{"sessionId":"mine","pastedContents":{"1":{"id":1,"type":"text","content":"short paste"},"2":{"id":2,"type":"text","contentHash":"abc123"},"3":{"id":3,"type":"text","contentHash":"../../etc/passwd"}}}
{"sessionId":"other","pastedContents":{"1":{"id":1,"type":"text","content":"not mine"}}}
"#,
        )
        .unwrap();
        let all = read_attachments("".as_bytes(), &dir, "mine");
        fs::remove_dir_all(&dir).unwrap();
        let texts: Vec<_> = all.iter().map(|a| (a.number, a.text.as_deref())).collect();
        assert_eq!(texts, [(1, Some("short paste")), (2, Some("long paste"))]);
    }
}
