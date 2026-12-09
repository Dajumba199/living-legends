//! Simplified game calendar. MVP uses a fixed 30-day month / 360-day year;
//! real month lengths are a later feature.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameCalendar {
    pub year: u32,
    /// 1-12.
    pub month: u8,
    /// 1-30.
    pub day: u8,
}

impl Default for GameCalendar {
    fn default() -> Self {
        Self {
            year: 0,
            month: 1,
            day: 1,
        }
    }
}

impl GameCalendar {
    pub const DAYS_PER_MONTH: u8 = 30;
    pub const MONTHS_PER_YEAR: u8 = 12;
    pub const DAYS_PER_YEAR: u32 = 360;

    pub fn advance_day(&mut self) {
        self.day += 1;
        if self.day > Self::DAYS_PER_MONTH {
            self.day = 1;
            self.month += 1;
            if self.month > Self::MONTHS_PER_YEAR {
                self.month = 1;
                self.year = self.year.saturating_add(1);
            }
        }
    }

    pub fn advance_days(&mut self, days: u32) {
        for _ in 0..days {
            self.advance_day();
        }
    }

    pub fn advance_years(&mut self, years: u32) {
        self.year = self.year.saturating_add(years);
    }

    pub fn is_valid(&self) -> bool {
        (1..=Self::MONTHS_PER_YEAR).contains(&self.month)
            && (1..=Self::DAYS_PER_MONTH).contains(&self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_across_month_and_year_boundaries() {
        let mut c = GameCalendar {
            year: 0,
            month: 12,
            day: 30,
        };
        c.advance_day();
        assert_eq!(
            c,
            GameCalendar {
                year: 1,
                month: 1,
                day: 1
            }
        );
    }

    #[test]
    fn hundred_years() {
        let mut c = GameCalendar::default();
        c.advance_years(100);
        assert_eq!(c.year, 100);
        assert_eq!(c.month, 1);
        assert_eq!(c.day, 1);
    }

    #[test]
    fn advance_years_saturates_without_overflow() {
        let mut c = GameCalendar::default();
        c.advance_years(u32::MAX);
        assert_eq!(c.year, u32::MAX);
        c.advance_years(1);
        assert_eq!(c.year, u32::MAX);
    }

    #[test]
    fn validates_month_and_day_ranges() {
        assert!(GameCalendar::default().is_valid());
        assert!(!GameCalendar {
            year: 0,
            month: 0,
            day: 1
        }
        .is_valid());
        assert!(!GameCalendar {
            year: 0,
            month: 13,
            day: 1
        }
        .is_valid());
        assert!(!GameCalendar {
            year: 0,
            month: 1,
            day: 0
        }
        .is_valid());
        assert!(!GameCalendar {
            year: 0,
            month: 1,
            day: 31
        }
        .is_valid());
    }
}
