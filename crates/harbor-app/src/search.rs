use harbor_domain::{SearchMatch, Turn};
use regex::{Regex, RegexBuilder};

use crate::AppError;

const CONTEXT_CHARS: usize = 60;

/// A search over transcripts. Always case-insensitive.
pub struct Query {
    pattern: Regex,
}

impl Query {
    pub fn new(text: &str, is_regex: bool) -> Result<Self, AppError> {
        let source = if is_regex {
            text.to_string()
        } else {
            regex::escape(text)
        };
        let pattern = RegexBuilder::new(&source)
            .case_insensitive(true)
            // A pattern typed into a search box must not be able to exhaust memory.
            .size_limit(1 << 20)
            .build()
            .map_err(|e| AppError::InvalidPattern(e.to_string()))?;
        Ok(Self { pattern })
    }

    /// The first match in each turn's text and tool labels.
    pub fn matches(&self, turns: &[Turn]) -> Vec<SearchMatch> {
        let mut found = Vec::new();
        for turn in turns {
            let texts =
                std::iter::once(turn.text.as_str()).chain(turn.tools.iter().map(String::as_str));
            for text in texts {
                let Some(hit) = self.pattern.find(text).filter(|m| !m.is_empty()) else {
                    continue;
                };
                found.push(SearchMatch {
                    role: turn.role,
                    before: tail(&text[..hit.start()]),
                    hit: hit.as_str().to_string(),
                    after: head(&text[hit.end()..]),
                });
            }
        }
        found
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn head(text: &str) -> String {
    let cut: String = text.chars().take(CONTEXT_CHARS).collect();
    let more = if text.chars().count() > CONTEXT_CHARS {
        "…"
    } else {
        ""
    };
    let lead = if cut.starts_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    format!("{lead}{}{more}", one_line(&cut))
}

fn tail(text: &str) -> String {
    let count = text.chars().count();
    let cut: String = text
        .chars()
        .skip(count.saturating_sub(CONTEXT_CHARS))
        .collect();
    let more = if count > CONTEXT_CHARS { "…" } else { "" };
    let trail = if cut.ends_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    format!("{more}{}{trail}", one_line(&cut))
}

#[cfg(test)]
mod tests {
    use harbor_domain::Role;

    use super::*;

    fn turns() -> Vec<Turn> {
        vec![
            Turn {
                role: Role::User,
                text: "Add a fallback for empty results".into(),
                tools: vec![],
            },
            Turn {
                role: Role::Assistant,
                text: "Done.".into(),
                tools: vec!["Edit  src/Fallback.ts".into()],
            },
        ]
    }

    #[test]
    fn plain_text_is_matched_without_case_and_with_context() {
        let found = Query::new("FALLBACK", false).unwrap().matches(&turns());
        assert_eq!(found.len(), 2);
        assert_eq!(
            (
                found[0].before.as_str(),
                found[0].hit.as_str(),
                found[0].after.as_str()
            ),
            ("Add a ", "fallback", " for empty results")
        );
        assert_eq!(found[1].role, Role::Assistant);
    }

    #[test]
    fn plain_text_is_not_read_as_a_pattern() {
        let turns = vec![Turn {
            role: Role::User,
            text: "what does a.b mean, not axb".into(),
            tools: vec![],
        }];
        let found = Query::new("a.b", false).unwrap().matches(&turns);
        assert_eq!(found[0].hit, "a.b");
    }

    #[test]
    fn patterns_work_and_bad_ones_are_reported() {
        let found = Query::new(r"src/\w+\.ts", true).unwrap().matches(&turns());
        assert_eq!(found[0].hit, "src/Fallback.ts");
        assert!(matches!(
            Query::new("(", true),
            Err(AppError::InvalidPattern(_))
        ));
    }

    #[test]
    fn long_context_is_cut_on_both_sides() {
        let text = format!("{} needle {}", "a".repeat(200), "b".repeat(200));
        let turns = vec![Turn {
            role: Role::User,
            text,
            tools: vec![],
        }];
        let found = Query::new("needle", false).unwrap().matches(&turns);
        assert!(found[0].before.starts_with('…') && found[0].after.ends_with('…'));
        assert!(found[0].before.chars().count() <= CONTEXT_CHARS + 2);
    }
}
