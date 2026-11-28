use harbor_app::{ports::Schedules, AppError};
use harbor_domain::{Repeat, Schedule};

/// A schedule this late is skipped, not run: a prompt meant for 09:00 should not start at 17:00
/// just because Harbor was closed all day.
pub const GRACE_SECS: u64 = 60 * 60;
// Fixed 24 hours, so a daily time drifts by an hour across a daylight-saving change.
const DAY_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Wait,
    Run,
    Missed,
}

pub fn verdict(schedule: &Schedule, now: u64) -> Verdict {
    if !schedule.enabled || schedule.next_unix > now {
        Verdict::Wait
    } else if now - schedule.next_unix <= GRACE_SECS {
        Verdict::Run
    } else {
        Verdict::Missed
    }
}

/// Moves a schedule past `now`: a one-off is switched off, a daily one goes to its next day.
pub fn advance(schedule: &mut Schedule, now: u64, ran: bool) {
    if ran {
        schedule.last_run_unix = Some(now);
    }
    match schedule.repeat {
        Repeat::Once => schedule.enabled = false,
        Repeat::Daily => {
            let behind = now.saturating_sub(schedule.next_unix);
            schedule.next_unix += (behind / DAY_SECS + 1) * DAY_SECS;
        }
    }
}

/// The schedules to start now. Each is advanced and saved first, so none can be handed out twice.
pub fn take_due(store: &impl Schedules, now: u64) -> Result<Vec<Schedule>, AppError> {
    let mut due = Vec::new();
    for mut schedule in store.list()? {
        let found = verdict(&schedule, now);
        if found == Verdict::Wait {
            continue;
        }
        let as_planned = schedule.clone();
        advance(&mut schedule, now, found == Verdict::Run);
        store.save(&schedule)?;
        if found == Verdict::Run {
            due.push(as_planned);
        }
    }
    Ok(due)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule(next_unix: u64, repeat: Repeat) -> Schedule {
        Schedule {
            id: 1,
            name: "Morning review".into(),
            cwd: "/work".into(),
            prompt: "review".into(),
            model: None,
            next_unix,
            repeat,
            enabled: true,
            last_run_unix: None,
        }
    }

    #[test]
    fn runs_on_time_waits_before_and_skips_when_far_too_late() {
        let s = schedule(1_000, Repeat::Once);
        assert_eq!(verdict(&s, 999), Verdict::Wait);
        assert_eq!(verdict(&s, 1_000), Verdict::Run);
        assert_eq!(verdict(&s, 1_000 + GRACE_SECS), Verdict::Run);
        assert_eq!(verdict(&s, 1_001 + GRACE_SECS), Verdict::Missed);
        let off = Schedule {
            enabled: false,
            ..s
        };
        assert_eq!(verdict(&off, 5_000), Verdict::Wait);
    }

    #[test]
    fn a_one_off_switches_off_and_a_daily_one_moves_past_now() {
        let mut once = schedule(1_000, Repeat::Once);
        advance(&mut once, 1_010, true);
        assert_eq!((once.enabled, once.last_run_unix), (false, Some(1_010)));

        let mut daily = schedule(1_000, Repeat::Daily);
        advance(&mut daily, 1_000 + 3 * DAY_SECS + 5, false);
        assert_eq!(daily.next_unix, 1_000 + 4 * DAY_SECS);
        assert_eq!((daily.enabled, daily.last_run_unix), (true, None));
    }
}
