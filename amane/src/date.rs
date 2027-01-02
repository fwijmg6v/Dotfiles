//! Calendar dates for the calendar popup: parsing `YYYY-MM-DD`, weekdays, and
//! moving by days and months. Proleptic Gregorian, no time zones (the helper
//! script and `date` already give local dates).

/// Month names, January first.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Weekday names, Monday first (weeks start on Monday).
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// A day. Fields in this order so the derived ordering is chronological.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    /// 1..=12
    pub month: u32,
    /// 1..=31
    pub day: u32,
}

impl Date {
    /// `YYYY-MM-DD` (surrounding whitespace allowed); `None` unless it's a real day.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        let valid = (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day);
        valid.then_some(Self { year, month, day })
    }

    /// The first day of this date's month.
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// The same day `count` months later (or earlier), clamped to the end of
    /// shorter months (31 Jan + 1 month = 28/29 Feb).
    pub fn add_months(self, count: i32) -> Self {
        let index = self.year * 12 + self.month as i32 - 1 + count;
        let year = index.div_euclid(12);
        let month = index.rem_euclid(12) as u32 + 1;
        Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }

    /// `count` days later (or earlier).
    pub fn add_days(self, count: i32) -> Self {
        from_days(to_days(self) + i64::from(count))
    }

    /// How many days `other` is after this one.
    pub fn days_until(self, other: Self) -> i64 {
        to_days(other) - to_days(self)
    }

    /// 0 = Monday … 6 = Sunday.
    pub fn weekday(self) -> u32 {
        // 1970-01-01 was a Thursday (3)
        (to_days(self) + 3).rem_euclid(7) as u32
    }

    /// The Monday on or before the 1st of this date's month: the top-left cell
    /// of a month grid.
    pub fn grid_start(self) -> Self {
        let first = self.first_of_month();
        first.add_days(-(first.weekday() as i32))
    }

    /// Panics for a month outside 1..=12, which `parse` and the moves never make.
    pub fn month_name(self) -> &'static str {
        MONTHS[self.month as usize - 1]
    }

    pub fn weekday_name(self) -> &'static str {
        WEEKDAYS[self.weekday() as usize]
    }

    /// Whether `other` is in the same month of the same year.
    pub fn same_month(self, other: Self) -> bool {
        (self.year, self.month) == (other.year, other.month)
    }
}

/// Two-letter weekday headers, Monday first.
pub fn weekday_initials() -> impl Iterator<Item = &'static str> {
    WEEKDAYS.iter().map(|name| &name[..2])
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
fn to_days(date: Date) -> i64 {
    let year = i64::from(date.year) - i64::from(date.month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(date.month);
    let day_of_year =
        (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(date.day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The inverse of `to_days` (Hinnant's `civil_from_days`).
fn from_days(days: i64) -> Date {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    Date {
        year: year as i32,
        month,
        day,
    }
}

#[cfg(test)]
mod tests {
    use super::{Date, days_in_month, from_days, to_days, weekday_initials};

    fn date(text: &str) -> Date {
        Date::parse(text).expect(text)
    }

    #[test]
    fn parsing() {
        assert_eq!(
            Date::parse("2026-12-20\n"),
            Some(Date {
                year: 2026,
                month: 12,
                day: 20
            })
        );
        assert_eq!(Date::parse("2028-02-29").map(|d| d.day), Some(29));
        assert_eq!(Date::parse("2026-02-29"), None);
        assert_eq!(Date::parse("2026-13-01"), None);
        assert_eq!(Date::parse("2026-12-00"), None);
        assert_eq!(Date::parse("2026-12"), None);
        assert_eq!(Date::parse(""), None);
        assert_eq!(Date::parse("today"), None);
    }

    #[test]
    fn day_numbers_round_trip() {
        assert_eq!(to_days(date("1970-01-01")), 0);
        assert_eq!(to_days(date("2000-03-01")), 11_017);
        for days in -800_000..800_000 {
            if days % 997 == 0 {
                assert_eq!(to_days(from_days(days)), days);
            }
        }
    }

    #[test]
    fn days_between() {
        assert_eq!(date("2026-12-28").days_until(date("2027-01-02")), 5);
        assert_eq!(date("2027-01-02").days_until(date("2027-01-01")), -1);
    }

    #[test]
    fn weekdays() {
        assert_eq!(date("2026-12-20").weekday_name(), "Sunday");
        assert_eq!(date("2026-12-21").weekday(), 0);
        assert_eq!(date("2000-02-29").weekday_name(), "Tuesday");
        assert_eq!(date("1969-12-31").weekday_name(), "Wednesday");
        let initials: Vec<_> = weekday_initials().collect();
        assert_eq!(initials, ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]);
    }

    #[test]
    fn moving() {
        assert_eq!(date("2026-12-31").add_days(1), date("2027-01-01"));
        assert_eq!(date("2028-03-01").add_days(-1), date("2028-02-29"));
        assert_eq!(date("2026-12-20").add_months(1), date("2027-01-20"));
        assert_eq!(date("2026-01-15").add_months(-1), date("2025-12-15"));
        assert_eq!(date("2026-01-31").add_months(1), date("2026-02-28"));
        assert_eq!(date("2026-03-31").add_months(-25), date("2024-02-29"));
    }

    #[test]
    fn month_grid_starts_on_monday() {
        // December 2026 starts on a Tuesday
        assert_eq!(date("2026-12-20").grid_start(), date("2026-11-30"));
        // February 2027 starts on a Monday
        assert_eq!(date("2027-02-14").grid_start(), date("2027-02-01"));
        // November 2026 starts on a Sunday: six rows
        assert_eq!(date("2026-11-05").grid_start(), date("2026-10-26"));
    }

    #[test]
    fn month_lengths_and_names() {
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(date("2026-12-01").month_name(), "December");
        assert!(date("2026-12-01").same_month(date("2026-12-31")));
        assert!(!date("2026-12-01").same_month(date("2025-12-01")));
    }
}
