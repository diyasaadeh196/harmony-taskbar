//! Dual calendar support for Harmony Taskbar: Gregorian (Miladi) and Islamic (Hijri / Umm al-Qura).
//! All of this is only about what is shown; a `Date` stays Gregorian internally.
use crate::config::Calendar;
use crate::date::Date;

/// A day as another calendar has it, all of it in words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day {
    /// Its number in the month.
    pub number: String,
    /// The month, as it stands in a date and as it stands alone.
    pub month: String,
    pub title: String,
    pub year: String,
    /// E.g. `27 Dhul-Qa'dah` / `27 ذو القعدة`.
    pub full: String,
    /// Numeric short form.
    pub digits: String,
}

impl Day {
    /// What ICU is to write, given its own ways to write a day with its month and a date in numbers.
    pub fn pattern(full: &str, digits: &str) -> String {
        // Which calendar it is needs no words: it was chosen.
        let digits = digits.replace('G', "");
        format!("d|MMMM|LLLL|y|{full}|{}", digits.trim())
    }
    /// And what came of it.
    pub fn read(s: &str) -> Option<Self> {
        let mut parts = s.split('|').map(String::from);
        let mut next = || parts.next();
        let mut day = Self { number: next()?, month: next()?, title: next()?, year: next()?, full: next()?, digits: next()? };
        // Windows knows nothing of the `1er` of French.
        if let Some(month) = day.full.strip_prefix("1 ") {
            day.full = format!("{} {month}", crate::i18n::first_day());
        }
        Some(day)
    }
    pub fn first(&self) -> bool {
        self.number == "1"
    }
    /// The days highlighted in the month grid: the first day of each month.
    pub fn marked(&self, _of: Calendar) -> bool {
        self.first()
    }
}

/// How ICU is asked for a calendar in the language with that tag.
pub fn locale(of: Calendar, tag: &str) -> Option<String> {
    let calendar = match of {
        Calendar::Off => return None,
        Calendar::Gregorian => "gregorian",
        Calendar::Islamic => "islamic-umalqura",
    };
    Some(format!("{}@calendar={calendar};numbers=latn", tag.replace('-', "_")))
}

/// The first day of the month a day is in, and how many days that has. `number`: which day of the month a day is.
pub fn month(day: Date, number: impl Fn(Date) -> Option<i64>) -> Option<(Date, i64)> {
    let first = day.add(1 - number(day)?);
    (28..=31).find(|n| number(first.add(*n)) == Some(1)).map(|n| (first, n))
}
/// The same day so many months further, or the last one where a month has fewer.
pub fn further(day: Date, months: i64, number: impl Fn(Date) -> Option<i64>) -> Option<Date> {
    let (mut first, mut len) = month(day, &number)?;
    let at = day.days() - first.days();
    for _ in 0..months.abs() {
        (first, len) = month(first.add(if months > 0 { len } else { -1 }), &number)?;
    }
    Some(first.add(at.min(len - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_windows_writes_is_taken_apart() {
        assert_eq!(Day::pattern("d MMMM", "G y/M/d"), "d|MMMM|LLLL|y|d MMMM|y/M/d");
        let day = Day::read("1|Ramadan|Ramadan|1447|1 Ramadan|9/1/1447").unwrap();
        assert_eq!((day.first(), day.year.as_str(), day.digits.as_str()), (true, "1447", "9/1/1447"));
        assert!(day.marked(Calendar::Islamic));
        assert!(Day::read("1|2").is_none());
    }
    #[test]
    fn locales_support_gregorian_and_islamic() {
        assert_eq!(locale(Calendar::Gregorian, "en-US").unwrap(), "en_US@calendar=gregorian;numbers=latn");
        assert_eq!(locale(Calendar::Islamic, "ar-SA").unwrap(), "ar_SA@calendar=islamic-umalqura;numbers=latn");
        assert_eq!(locale(Calendar::Off, "en"), None);
    }
    #[test]
    fn months_are_found_and_turned() {
        let number = |d: Date| Some(d.d as i64);
        for (y, m, d) in [(2026, 1, 31), (2024, 2, 29), (2027, 2, 1), (2026, 12, 24)] {
            let day = Date::new(y, m, d);
            assert_eq!(month(day, number), Some((Date::new(y, m, 1), day.month_len() as i64)));
            for n in [-14, -1, 0, 1, 12] {
                assert_eq!(further(day, n as i64, number), Some(day.add_months(n)), "{day:?} {n}");
            }
        }
        assert_eq!(month(Date::new(2026, 1, 1), |_| None), None);
        // Lunar months of 29 and 30 days in turn.
        let moons = |d: Date| Some((d.days().rem_euclid(59)) % 30 + 1);
        assert_eq!(month(Date::from_days(59 + 40), moons), Some((Date::from_days(59 + 30), 29)));
        assert_eq!(further(Date::from_days(59 + 29), 1, moons), Some(Date::from_days(59 + 58)));
    }
}
