use std::collections::BTreeMap;

use harbor_domain::{DailyUsage, Session, SessionUsage, TokenUsage, UsageBucket, UsageReport};

const TOP_SESSIONS: usize = 8;

pub fn usage_report(sessions: &[Session]) -> UsageReport {
    let mut total = TokenUsage::default();
    let mut days: BTreeMap<&str, TokenUsage> = BTreeMap::new();
    let mut repos: BTreeMap<String, TokenUsage> = BTreeMap::new();
    let mut models: BTreeMap<&str, TokenUsage> = BTreeMap::new();

    for session in sessions {
        let details = &session.details;
        total.add(details.usage);
        repos
            .entry(details.repo_name())
            .or_default()
            .add(details.usage);
        models
            .entry(details.model.as_deref().unwrap_or("Unknown model"))
            .or_default()
            .add(details.usage);
        for day in &details.daily {
            days.entry(&day.day).or_default().add(day.usage);
        }
    }

    let mut top: Vec<&Session> = sessions
        .iter()
        .filter(|s| s.details.usage.total() > 0)
        .collect();
    top.sort_by_key(|s| std::cmp::Reverse(s.details.usage.fresh()));

    UsageReport {
        total,
        sessions: sessions.len() as u32,
        days: days
            .into_iter()
            .map(|(day, usage)| DailyUsage {
                day: day.to_string(),
                usage,
            })
            .collect(),
        by_repo: buckets(repos),
        by_model: buckets(
            models
                .into_iter()
                .map(|(name, usage)| (name.to_string(), usage))
                .collect(),
        ),
        top_sessions: top
            .into_iter()
            .take(TOP_SESSIONS)
            .map(|s| SessionUsage {
                session_id: s.id.clone(),
                title: s.details.title.clone(),
                repo: s.details.repo_name(),
                usage: s.details.usage,
            })
            .collect(),
    }
}

fn buckets(map: BTreeMap<String, TokenUsage>) -> Vec<UsageBucket> {
    let mut list: Vec<_> = map
        .into_iter()
        .map(|(name, usage)| UsageBucket { name, usage })
        .collect();
    list.sort_by_key(|b| std::cmp::Reverse(b.usage.fresh()));
    list
}

#[cfg(test)]
mod tests {
    use harbor_domain::{SessionDetails, SessionId};

    use super::*;

    fn session(id: &str, cwd: &str, model: &str, day: &str, fresh: u64) -> Session {
        let usage = TokenUsage {
            input: fresh,
            ..Default::default()
        };
        Session {
            id: SessionId(id.into()),
            project: "p".into(),
            updated_unix: None,
            pinned: false,
            archived: false,
            renamed: false,
            folder_id: None,
            details: SessionDetails {
                cwd: Some(cwd.into()),
                model: Some(model.into()),
                usage,
                daily: vec![DailyUsage {
                    day: day.into(),
                    usage,
                }],
                ..Default::default()
            },
        }
    }

    #[test]
    fn groups_by_day_repo_and_model() {
        let sessions = [
            session("a", "/home/me/work/shop-api", "opus", "2026-11-27", 100),
            session("b", "/home/me/work/shop-api", "sonnet", "2026-11-28", 50),
            session("c", "/home/me", "opus", "2026-11-28", 30),
        ];
        let report = usage_report(&sessions);

        assert_eq!(report.total.input, 180);
        assert_eq!(report.sessions, 3);
        let days: Vec<_> = report
            .days
            .iter()
            .map(|d| (d.day.as_str(), d.usage.input))
            .collect();
        assert_eq!(days, [("2026-11-27", 100), ("2026-11-28", 80)]);
        let repos: Vec<_> = report
            .by_repo
            .iter()
            .map(|b| (b.name.as_str(), b.usage.input))
            .collect();
        assert_eq!(repos, [("shop-api", 150), ("Home folder", 30)]);
        let models: Vec<_> = report
            .by_model
            .iter()
            .map(|b| (b.name.as_str(), b.usage.input))
            .collect();
        assert_eq!(models, [("opus", 130), ("sonnet", 50)]);
        assert_eq!(report.top_sessions[0].session_id.0, "a");
    }

    #[test]
    fn an_empty_list_gives_an_empty_report() {
        assert_eq!(usage_report(&[]), UsageReport::default());
    }
}
