use harbor_domain::TokenUsage;
use serde::Deserialize;

#[derive(Deserialize)]
struct Line {
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    usage: Option<RawUsage>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_read_input_tokens: u64,
    cache_creation_input_tokens: u64,
}

/// The transcript format is undocumented, so any line we cannot read is skipped rather than failed.
pub fn parse_usage(line: &str) -> Option<TokenUsage> {
    let raw = serde_json::from_str::<Line>(line).ok()?.message?.usage?;
    Some(TokenUsage {
        input: raw.input_tokens,
        output: raw.output_tokens,
        cache_read: raw.cache_read_input_tokens,
        cache_write: raw.cache_creation_input_tokens,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_usage_from_an_assistant_line() {
        let line = r#"{"type":"assistant","message":{"usage":{"input_tokens":3,"output_tokens":7,"cache_read_input_tokens":90}}}"#;
        let usage = parse_usage(line).unwrap();
        assert_eq!(
            (
                usage.input,
                usage.output,
                usage.cache_read,
                usage.cache_write
            ),
            (3, 7, 90, 0)
        );
    }

    #[test]
    fn skips_lines_without_usage_or_with_bad_json() {
        assert!(parse_usage(r#"{"type":"user","message":{"content":"hi"}}"#).is_none());
        assert!(parse_usage("not json").is_none());
    }
}
