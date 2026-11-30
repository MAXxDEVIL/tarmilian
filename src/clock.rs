//! Timestamps without a date-time dependency.
//!
//! Files in the state directory and log lines use UTC. The civil-date math is
//! Howard Hinnant's `civil_from_days` algorithm.

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Utc {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// Convert a Unix timestamp to a UTC calendar date.
pub fn from_unix(seconds: i64) -> Utc {
    let days = seconds.div_euclid(86_400);
    let within = seconds.rem_euclid(86_400);

    // Shift the epoch to 0000-03-01 so leap days land at the end of a cycle.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);

    Utc {
        year,
        month: month as u32,
        day: day as u32,
        hour: (within / 3_600) as u32,
        minute: ((within % 3_600) / 60) as u32,
        second: (within % 60) as u32,
    }
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

pub fn now() -> Utc {
    from_unix(now_secs())
}

impl Utc {
    /// `20261130-231512`, used for backup directories.
    pub fn compact(self) -> String {
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }

    /// `2026-11-30T23:15:12Z`, used in manifests and logs.
    pub fn iso(self) -> String {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_leap_years() {
        assert_eq!(from_unix(0).iso(), "1970-01-01T00:00:00Z");
        assert_eq!(from_unix(1_700_000_000).iso(), "2023-11-14T22:13:20Z");
        assert_eq!(from_unix(1_735_689_599).iso(), "2024-12-31T23:59:59Z");
        assert_eq!(from_unix(1_735_689_600).iso(), "2025-01-01T00:00:00Z");
        // 2000-02-29 (leap day in a century leap year).
        assert_eq!(from_unix(951_782_400).iso(), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn compact_format() {
        assert_eq!(from_unix(1_735_689_599).compact(), "20241231-235959");
    }
}
