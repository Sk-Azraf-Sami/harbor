use std::{
    collections::{BTreeMap, HashSet},
    io::BufRead,
};

use chrono::{DateTime, Local, TimeZone};
use harbor_domain::{DailyUsage, SessionDetails, TokenUsage};

use crate::line::{self, Content};

const TITLE_MAX: usize = 80;

/// Days are the user's own calendar days, so "today" means what it does on their clock.
pub fn summarise(reader: impl BufRead) -> SessionDetails {
    summarise_in(reader, &Local)
}

fn summarise_in<Tz: TimeZone>(reader: impl BufRead, zone: &Tz) -> SessionDetails
where
    Tz::Offset: std::fmt::Display,
{
    let mut details = SessionDetails::default();
    let mut first_prompt = None;
    let mut seen = HashSet::new();
    let mut daily: BTreeMap<String, TokenUsage> = BTreeMap::new();

    for text in reader.lines().map_while(Result::ok) {
        let Some(line) = line::parse(&text) else {
            continue;
        };
        if line.ai_title.is_some() {
            details.title = line.ai_title;
        }
        // A session can change directory as it runs; the first one is the project it was started in.
        if details.cwd.is_none() {
            details.cwd = line.cwd;
        }
        if line.git_branch.as_deref().is_some_and(|b| !b.is_empty()) {
            details.git_branch = line.git_branch;
        }
        if line.permission_mode.is_some() {
            details.permission_mode = line.permission_mode;
        }
        if line.is_sidechain {
            continue;
        }
        let Some(message) = line.message else {
            continue;
        };
        match line.kind.as_str() {
            "user" if !line.is_meta => {
                if let Content::Text(prompt) = &message.content {
                    // Slash commands and injected reminders arrive as user text wrapped in tags.
                    if !prompt.trim_start().starts_with('<') {
                        details.messages += 1;
                        first_prompt.get_or_insert_with(|| shorten(prompt));
                    }
                }
            }
            "assistant" => {
                // One reply is written as several lines, one per content block, all repeating its usage.
                let fresh = message.id.as_ref().is_none_or(|id| seen.insert(id.clone()));
                if let (true, Some(raw)) = (fresh, message.usage) {
                    let usage = TokenUsage::from(raw);
                    details.usage.add(usage);
                    if let Some(day) = line.timestamp.as_deref().and_then(|t| day_in(t, zone)) {
                        daily.entry(day).or_default().add(usage);
                    }
                    details.context_tokens = usage.context();
                    details.messages += 1;
                }
                if message.model.is_some() {
                    details.model = message.model;
                }
            }
            _ => {}
        }
    }
    details.daily = daily
        .into_iter()
        .map(|(day, usage)| DailyUsage { day, usage })
        .collect();
    if details.title.is_none() {
        details.title = first_prompt;
    }
    details
}

fn shorten(text: &str) -> String {
    let line = text
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default()
        .trim();
    if line.chars().count() <= TITLE_MAX {
        return line.to_string();
    }
    let cut: String = line.chars().take(TITLE_MAX).collect();
    format!("{}…", cut.trim_end())
}

fn day_in<Tz: TimeZone>(timestamp: &str, zone: &Tz) -> Option<String>
where
    Tz::Offset: std::fmt::Display,
{
    let moment = DateTime::parse_from_rfc3339(timestamp).ok()?;
    Some(moment.with_timezone(zone).format("%Y-%m-%d").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"type":"permission-mode","permissionMode":"plan"}
{"type":"user","cwd":"/home/me/app","gitBranch":"feat/x","message":{"role":"user","content":"<system-reminder>ignore</system-reminder>"}}
{"type":"user","cwd":"/home/me/app","gitBranch":"feat/x","message":{"role":"user","content":"Fix the login bug\nplease"}}
{"type":"assistant","message":{"id":"m1","model":"claude-opus","content":[{"type":"text","text":"On it"}],"usage":{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":100}}}
{"type":"assistant","message":{"id":"m1","model":"claude-opus","content":[{"type":"tool_use","name":"Read"}],"usage":{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":100}}}
{"type":"assistant","isSidechain":true,"message":{"id":"side","usage":{"input_tokens":999}}}
not json at all
{"type":"assistant","timestamp":"2026-11-28T06:30:00.000Z","message":{"id":"m2","usage":{"input_tokens":20,"output_tokens":1,"cache_read_input_tokens":200}}}
"#;

    #[test]
    fn collects_details_and_counts_each_reply_once() {
        let d = summarise_in(SAMPLE.as_bytes(), &chrono::Utc);
        assert_eq!(d.title.as_deref(), Some("Fix the login bug"));
        assert_eq!(d.cwd.as_deref(), Some("/home/me/app"));
        assert_eq!(d.git_branch.as_deref(), Some("feat/x"));
        assert_eq!(d.model.as_deref(), Some("claude-opus"));
        assert_eq!(d.permission_mode.as_deref(), Some("plan"));
        assert_eq!(d.messages, 3);
        assert_eq!(
            (d.usage.input, d.usage.output, d.usage.cache_read),
            (30, 6, 300)
        );
        assert_eq!(d.context_tokens, 220);
        assert_eq!(d.daily.len(), 1);
        assert_eq!(
            (d.daily[0].day.as_str(), d.daily[0].usage.input),
            ("2026-11-28", 20)
        );
    }

    #[test]
    fn generated_title_wins_over_the_first_prompt() {
        let text = "{\"type\":\"user\",\"message\":{\"content\":\"hello\"}}\n{\"type\":\"ai-title\",\"aiTitle\":\"Greeting\"}\n";
        assert_eq!(
            summarise(text.as_bytes()).title.as_deref(),
            Some("Greeting")
        );
    }

    #[test]
    fn long_prompts_are_cut() {
        let prompt = "x".repeat(200);
        let text = format!("{{\"type\":\"user\",\"message\":{{\"content\":\"{prompt}\"}}}}\n");
        let title = summarise(text.as_bytes()).title.unwrap();
        assert_eq!(title.chars().count(), TITLE_MAX + 1);
        assert!(title.ends_with('…'));
    }

    #[test]
    fn a_late_evening_reply_counts_on_the_local_day() {
        let east = chrono::FixedOffset::east_opt(6 * 3600).unwrap();
        assert_eq!(
            day_in("2026-11-28T19:30:00.000Z", &east).as_deref(),
            Some("2026-11-29")
        );
        assert_eq!(
            day_in("2026-11-28T19:30:00.000Z", &chrono::Utc).as_deref(),
            Some("2026-11-28")
        );
        assert_eq!(day_in("not a time", &chrono::Utc), None);
    }
}
