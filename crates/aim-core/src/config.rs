use serde::{Deserialize, Serialize};

pub const ALLOWED_SECONDS: [u32; 3] = [30, 60, 120];
pub const ALLOWED_TARGETS: [u32; 3] = [25, 50, 100];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModeKind {
    Grid,
    Twitch,
}

impl ModeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ModeKind::Grid => "grid",
            ModeKind::Twitch => "twitch",
        }
    }
}

/// A round ends after a fixed time OR after a fixed number of targets (never both).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EndCondition {
    Time { seconds: u32 },
    Count { targets: u32 },
}

impl EndCondition {
    pub fn time(seconds: u32) -> Result<EndCondition, String> {
        if ALLOWED_SECONDS.contains(&seconds) {
            Ok(EndCondition::Time { seconds })
        } else {
            Err(format!("unsupported duration: {seconds} s (use 30, 60 or 120)"))
        }
    }

    pub fn count(targets: u32) -> Result<EndCondition, String> {
        if ALLOWED_TARGETS.contains(&targets) {
            Ok(EndCondition::Count { targets })
        } else {
            Err(format!("unsupported target count: {targets} (use 25, 50 or 100)"))
        }
    }
}
