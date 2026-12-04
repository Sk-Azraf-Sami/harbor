use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenUsage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyUsage {
    /// `YYYY-MM-DD`, in UTC as recorded by Claude Code.
    pub day: String,
    pub usage: TokenUsage,
}

/// New tokens used in one clock hour by one model. Kept for recent hours only, to add up short windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HourUsage {
    /// Start of the hour, in seconds since 1970.
    pub hour_unix: u64,
    pub model: String,
    pub fresh: u64,
}

impl TokenUsage {
    pub fn add(&mut self, other: TokenUsage) {
        self.input += other.input;
        self.output += other.output;
        self.cache_read += other.cache_read;
        self.cache_write += other.cache_write;
    }

    /// Tokens sent or written for the first time. Cached reads are the cheap remainder.
    pub fn fresh(&self) -> u64 {
        self.input + self.output + self.cache_write
    }

    pub fn total(&self) -> u64 {
        self.input + self.output + self.cache_read + self.cache_write
    }

    /// Tokens the model had to hold for this turn. Output is excluded: it is produced, not carried in.
    pub fn context(&self) -> u64 {
        self.input + self.cache_read + self.cache_write
    }

    pub fn context_percent(&self, window: u64) -> u8 {
        if window == 0 {
            return 0;
        }
        ((self.context() * 100) / window).min(100) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_percent_is_capped_at_100() {
        let usage = TokenUsage {
            input: 300_000,
            ..Default::default()
        };
        assert_eq!(usage.context_percent(200_000), 100);
    }

    #[test]
    fn context_excludes_output() {
        let usage = TokenUsage {
            input: 10,
            output: 5,
            cache_read: 80,
            cache_write: 10,
        };
        assert_eq!(usage.context(), 100);
        assert_eq!(usage.total(), 105);
    }
}
