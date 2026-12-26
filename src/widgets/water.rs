//! Daily water intake tracker (local atomic JSON via `kept.rs`).

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::config;
use crate::kept;

const FILE: &str = "water.json";
pub const DEFAULT_GOAL_ML: u32 = 2000;
pub const CUP_ML: u32 = 250;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaterLog {
    pub day: String,
    pub drunk_ml: u32,
    pub goal_ml: u32,
}

impl Default for WaterLog {
    fn default() -> Self {
        Self { day: today_key(), drunk_ml: 0, goal_ml: DEFAULT_GOAL_ML }
    }
}

pub fn today_key() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

impl WaterLog {
    /// Ensures stale records from previous days roll over cleanly to zero.
    pub fn for_day(self, today: &str) -> Self {
        if self.day == today {
            self
        } else {
            Self { day: today.to_string(), drunk_ml: 0, goal_ml: self.goal_ml.max(CUP_ML) }
        }
    }

    pub fn add(&mut self, ml: u32) {
        self.drunk_ml = self.drunk_ml.saturating_add(ml);
    }

    pub fn reset(&mut self) {
        self.drunk_ml = 0;
    }

    pub fn fraction(&self) -> f32 {
        if self.goal_ml == 0 {
            return 0.0;
        }
        (self.drunk_ml as f32 / self.goal_ml as f32).clamp(0.0, 1.0)
    }

    pub fn cups(&self) -> u32 {
        self.drunk_ml / CUP_ML
    }
}

pub fn load() -> WaterLog {
    kept::load::<WaterLog>(&config::data_dir().join(FILE)).for_day(&today_key())
}

pub fn save(log: &WaterLog) {
    let _ = kept::save(&config::data_dir().join(FILE), log);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_rolls_over_on_new_day_and_clamps_progress() {
        let mut w = WaterLog { day: "2026-12-26".into(), drunk_ml: 1500, goal_ml: 2000 };
        assert_eq!(w.cups(), 6);
        assert!((w.fraction() - 0.75).abs() < 0.001);
        w.add(1000);
        assert_eq!(w.fraction(), 1.0);

        let next = w.for_day("2026-12-27");
        assert_eq!(next.drunk_ml, 0);
        assert_eq!(next.goal_ml, 2000);
    }
}
