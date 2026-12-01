//! Date helpers. Keys are `YYYYMMDD` strings, URLs are `/YYYY/MM/DD/`.

use chrono::{Datelike, Duration, Local, NaiveDate};

pub const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// `20190103`
pub fn ymd(date: NaiveDate) -> String {
    date.format("%Y%m%d").to_string()
}

pub fn parse_ymd(key: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(key.get(0..8)?, "%Y%m%d").ok()
}

/// `/2019/01/03/` or `/2019/01/03/highlights/`
pub fn day_url(date: NaiveDate, suffix: Option<&str>) -> String {
    let base = format!("/{}/{:02}/{:02}/", date.year(), date.month(), date.day());
    match suffix {
        Some(s) if !s.is_empty() => format!("{base}{s}/"),
        _ => base,
    }
}

pub fn today_url() -> String {
    day_url(today(), None)
}

pub fn month_url(year: i32, month: u32) -> String {
    format!("/{year}/{month:02}")
}

pub fn year_url(year: i32) -> String {
    format!("/{year}")
}

pub fn ordinal(n: u32) -> String {
    let suffix = match n {
        1 | 21 | 31 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

pub fn day_name(date: NaiveDate) -> &'static str {
    DAYS[date.weekday().num_days_from_monday() as usize]
}

pub fn month_name(month: u32) -> &'static str {
    MONTHS[(month.clamp(1, 12) - 1) as usize]
}

/// `Thu 3rd Jan`
pub fn short_date(date: NaiveDate) -> String {
    format!("{} {} {}", &day_name(date)[..3], ordinal(date.day()), month_name(date.month()))
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let first = NaiveDate::from_ymd_opt(year, month, 1);
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    match (first, next) {
        (Some(a), Some(b)) => (b - a).num_days() as u32,
        _ => 0,
    }
}

/// (year, month) shifted by `delta` months.
pub fn add_months(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let idx = year * 12 + (month as i32 - 1) + delta;
    (idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32)
}

/// Lower bound (inclusive) for the "Personal Statistics" range filter.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StatRange {
    #[default]
    AllTime,
    Days(i64),
    ThisWeek,
    ThisMonth,
    ThisYear,
}

impl StatRange {
    pub const ALL: [(StatRange, &'static str, &'static str); 8] = [
        (StatRange::AllTime, "all", "All time"),
        (StatRange::Days(7), "7", "7 days"),
        (StatRange::Days(14), "14", "14 days"),
        (StatRange::Days(30), "30", "30 days"),
        (StatRange::Days(365), "365", "365 days"),
        (StatRange::ThisWeek, "week", "This week"),
        (StatRange::ThisMonth, "month", "This month"),
        (StatRange::ThisYear, "year", "This year"),
    ];

    pub fn from_value(v: &str) -> Self {
        Self::ALL.iter().find(|(_, k, _)| *k == v).map(|(r, _, _)| *r).unwrap_or_default()
    }

    pub fn value(self) -> &'static str {
        Self::ALL.iter().find(|(r, _, _)| *r == self).map(|(_, k, _)| *k).unwrap_or("all")
    }

    pub fn start(self, now: NaiveDate) -> Option<NaiveDate> {
        match self {
            StatRange::AllTime => None,
            StatRange::Days(n) => Some(now - Duration::days(n)),
            StatRange::ThisWeek => Some(now - Duration::days(now.weekday().num_days_from_monday() as i64)),
            StatRange::ThisMonth => now.with_day(1),
            StatRange::ThisYear => NaiveDate::from_ymd_opt(now.year(), 1, 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        let d = NaiveDate::from_ymd_opt(2019, 1, 3).unwrap();
        assert_eq!(ymd(d), "20190103");
        assert_eq!(day_url(d, None), "/2019/01/03/");
        assert_eq!(day_url(d, Some("highlights")), "/2019/01/03/highlights/");
        assert_eq!(short_date(d), "Thu 3rd Jan");
        assert_eq!(parse_ymd("20190103"), Some(d));
    }

    #[test]
    fn months() {
        assert_eq!(add_months(2019, 1, -1), (2018, 12));
        assert_eq!(add_months(2019, 12, 1), (2020, 1));
        assert_eq!(days_in_month(2020, 2), 29);
    }
}
