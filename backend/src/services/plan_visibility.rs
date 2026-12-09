//! Twarda reguła widoczności planu dla zawodnika.
//! Dziś: zawsze. Jutro: tylko od 18:00 czasu Europe/Warsaw.
//! Brak planu -> caller zwraca {"has_plan": false} -> "Brak zajęć" w appce.
use chrono::{NaiveDate, Timelike};

#[allow(dead_code)]
pub const NEXT_DAY_FROM_HOUR: u32 = 18;

/// Twarda reguła widoczności (ARCHITEKTURA.md pkt 4):
/// dziś zawsze, jutro tylko od `hour` (Europe/Warsaw).
pub fn can_view_plan_at(
    requested: NaiveDate,
    now: chrono::DateTime<chrono::FixedOffset>,
    hour: u32,
) -> bool {
    let today = now.date_naive();
    if requested == today {
        return true;
    }
    if requested == today.succ_opt().unwrap_or(today) && now.hour() >= hour {
        return true;
    }
    false
}

#[allow(dead_code)]
pub fn can_view_plan(requested: NaiveDate, now: chrono::DateTime<chrono::FixedOffset>) -> bool {
    can_view_plan_at(requested, now, NEXT_DAY_FROM_HOUR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    fn warsaw() -> chrono::FixedOffset {
        chrono::FixedOffset::east_opt(3600).unwrap()
    }
    #[test]
    fn tomorrow_hidden_before_18() {
        let now = warsaw().with_ymd_and_hms(2026, 12, 9, 17, 59, 0).unwrap();
        assert!(!can_view_plan(
            NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            now
        ));
    }
    #[test]
    fn tomorrow_visible_at_18() {
        let now = warsaw().with_ymd_and_hms(2026, 12, 9, 18, 0, 0).unwrap();
        assert!(can_view_plan(
            NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            now
        ));
    }
}
