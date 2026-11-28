use harbor_domain::TokenUsage;

use crate::line;

pub fn parse_usage(text: &str) -> Option<TokenUsage> {
    Some(line::parse(text)?.message?.usage?.into())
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
