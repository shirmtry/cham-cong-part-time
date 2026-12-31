#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Shift {
    pub id: u64,
    pub date: String,
    pub start: String,
    pub end: String,
    pub rate: f64,
    #[serde(default)]
    pub note: String,
}

fn minutes(time: &str) -> Option<i32> {
    let mut parts = time.split(':');
    let h = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<i32>().ok()?;
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}

/// Equal endpoints represent a full 24-hour shift, as in the original timesheet.
pub fn hours(start: &str, end: &str) -> Option<f64> {
    let mut duration = minutes(end)? - minutes(start)?;
    if duration <= 0 {
        duration += 24 * 60;
    }
    Some(f64::from(duration) / 60.)
}

impl Shift {
    pub fn duration(&self) -> f64 {
        hours(&self.start, &self.end).unwrap_or_default()
    }
    pub fn pay(&self) -> f64 {
        self.duration() * self.rate
    }
}

pub fn month_view<'a>(shifts: &'a [Shift], month: &str) -> Vec<&'a Shift> {
    let mut view: Vec<_> = shifts
        .iter()
        .rev()
        .filter(|s| s.date.starts_with(month))
        .collect();
    view.sort_by(|a, b| b.date.cmp(&a.date));
    view
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supports_day_night_and_full_day() {
        assert_eq!(hours("08:00", "12:15"), Some(4.25));
        assert_eq!(hours("22:30", "01:00"), Some(2.5));
        assert_eq!(hours("00:00", "00:00"), Some(24.));
    }
    #[test]
    fn rejects_missing_or_out_of_range_times() {
        assert_eq!(hours("24:00", "01:00"), None);
        assert_eq!(hours("08:60", ""), None);
    }
    #[test]
    fn filters_by_start_month_and_preserves_previous_storage() {
        let rows: Vec<Shift> = serde_json::from_str(
            r#"[
            {"id":1,"date":"2025-12-31","start":"22:30","end":"01:00","rate":25000,"note":"Ca đêm"},
            {"id":2,"date":"2026-01-01","start":"10:00","end":"20:00","rate":30000}
        ]"#,
        )
        .unwrap();
        assert_eq!(month_view(&rows, "2025-12")[0].pay(), 62_500.);
        assert_eq!(month_view(&rows, "")[0].id, 2);
        assert!(month_view(&rows, "2026-02").is_empty());
    }
}
