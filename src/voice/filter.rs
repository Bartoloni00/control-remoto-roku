use std::time::{Duration, Instant};

const NOISE_WORDS: &[&str] = &[
    "um", "mhm", "ah", "eh", "oh", "ajá", "la", "las", "el", "los", "un", "una", "uno",
];

pub struct VoiceFilter {
    min_chars: usize,
    cooldown: Duration,
    last_accepted: Option<(String, Instant)>,
}

impl VoiceFilter {
    pub fn new(min_chars: usize, cooldown_ms: u64) -> Self {
        Self {
            min_chars,
            cooldown: Duration::from_millis(cooldown_ms),
            last_accepted: None,
        }
    }

    pub fn should_parse(&mut self, raw_text: &str) -> Option<String> {
        let normalized = raw_text
            .trim()
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        if normalized.chars().count() < self.min_chars {
            return None;
        }

        if NOISE_WORDS.contains(&normalized.as_str()) {
            return None;
        }

        let now = Instant::now();
        if let Some((prev, prev_time)) = &self.last_accepted {
            if prev == &normalized && now.duration_since(*prev_time) < self.cooldown {
                return None;
            }
        }

        self.last_accepted = Some((normalized.clone(), now));
        Some(normalized)
    }
}