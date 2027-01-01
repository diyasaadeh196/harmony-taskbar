//! Harmony Islamic Center — Hijri Calendar, Islamic Events & Ramadan Center.
//!
//! Independently authored for Harmony Taskbar. Provides offline Hijri date conversion
//! (tabular Islamic calendar with configurable day adjustment), major Islamic occasions,
//! and Ramadan tracking (Iftar/Suhoor/Imsak/Eid countdowns, Quran reading progress, and
//! daily Ramadan goals).

use crate::date::Date;
use crate::i18n::tr_h;
use crate::prayer::DaySchedule;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A date in the Islamic (Hijri) calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HijriDate {
    pub year: i32,
    /// Month 1..=12 (1 = Muharram, 9 = Ramadan, 10 = Shawwal, 12 = Dhul-Hijjah).
    pub month: u8,
    /// Day 1..=30.
    pub day: u8,
}

impl HijriDate {
    pub const MONTHS_EN: [&'static str; 12] =
        ["Muharram", "Safar", "Rabi' al-Awwal", "Rabi' al-Thani", "Jumada al-Ula", "Jumada al-Akhirah", "Rajab", "Sha'ban", "Ramadan", "Shawwal", "Dhul-Qa'dah", "Dhul-Hijjah"];

    pub const MONTHS_AR: [&'static str; 12] = ["محرم", "صفر", "ربيع الأول", "ربيع الثاني", "جمادى الأولى", "جمادى الآخرة", "رجب", "شعبان", "رمضان", "شوال", "ذو القعدة", "ذو الحجة"];

    pub fn month_name(self) -> &'static str {
        let idx = (self.month.clamp(1, 12) - 1) as usize;
        tr_h(Self::MONTHS_EN[idx], Self::MONTHS_AR[idx])
    }

    pub fn format(self) -> String {
        format!("{} {} {} {}", self.day, self.month_name(), self.year, tr_h("AH", "هـ"))
    }

    pub fn is_ramadan(self) -> bool {
        self.month == 9
    }
}

/// Convert a Gregorian `Date` to an Islamic `HijriDate` using the standard civil/Kuwaiti
/// astronomical tabular algorithm, plus an optional user adjustment (`offset_days` in `-2..=2`).
pub fn gregorian_to_hijri(date: Date, offset_days: i8) -> HijriDate {
    let adjusted = date.add(offset_days.clamp(-2, 2) as i64);
    let jd = gregorian_to_jdn(adjusted.y, adjusted.m as i32, adjusted.d as i32);
    jdn_to_hijri(jd)
}

/// Convert a Hijri date back to its approximate Gregorian date (with inverse offset applied).
pub fn hijri_to_gregorian(h: HijriDate, offset_days: i8) -> Date {
    let jd = hijri_to_jdn(h.year, h.month as i32, h.day as i32);
    let (y, m, d) = jdn_to_gregorian(jd);
    Date::new(y, m as u8, d as u8).add(-(offset_days.clamp(-2, 2) as i64))
}

fn gregorian_to_jdn(y: i32, m: i32, d: i32) -> i64 {
    let a = (14 - m) / 12;
    let y = (y + 4800 - a) as i64;
    let m = (m + 12 * a - 3) as i64;
    d as i64 + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
}

fn jdn_to_gregorian(jd: i64) -> (i32, i32, i32) {
    let a = jd + 32044;
    let b = (4 * a + 3) / 146097;
    let c = a - (146097 * b) / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - (1461 * d) / 4;
    let m = (5 * e + 2) / 153;
    let day = (e - (153 * m + 2) / 5 + 1) as i32;
    let month = (m + 3 - 12 * (m / 10)) as i32;
    let year = (100 * b + d - 4800 + m / 10) as i32;
    (year, month, day)
}

fn hijri_to_jdn(year: i32, month: i32, day: i32) -> i64 {
    let y = year as i64;
    let m = month as i64;
    let d = day as i64;
    d + ((29.5 * (m - 1) as f64).ceil() as i64) + (y - 1) * 354 + (3 + 11 * y) / 30 + 1948439
}

fn jdn_to_hijri(jd: i64) -> HijriDate {
    let l = jd - 1948440 + 10632;
    let n = (l - 1) / 10631;
    let l = l - 10631 * n + 354;
    let j = ((10985 - l) / 5316) * ((50 * l) / 17719) + (l / 5670) * ((43 * l) / 15238);
    let l = l - ((30 - j) / 15) * ((17719 * j) / 50) - (j / 16) * ((15238 * j) / 43) + 29;
    let month = ((24 * l) / 709) as u8;
    let day = (l - (709 * month as i64) / 24) as u8;
    let year = (30 * n + j - 30) as i32;
    HijriDate { year, month: month.clamp(1, 12), day: day.clamp(1, 30) }
}

/// Notable recurring Islamic occasions by `(month, day)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IslamicEvent {
    pub month: u8,
    pub day: u8,
    pub name_en: &'static str,
    pub name_ar: &'static str,
}

impl IslamicEvent {
    pub fn name(&self) -> &'static str {
        tr_h(self.name_en, self.name_ar)
    }
}

pub const ISLAMIC_EVENTS: &[IslamicEvent] = &[
    IslamicEvent { month: 1, day: 1, name_en: "Islamic New Year", name_ar: "رأس السنة الهجرية" },
    IslamicEvent { month: 1, day: 10, name_en: "Day of Ashura", name_ar: "يوم عاشوراء" },
    IslamicEvent { month: 9, day: 1, name_en: "First Day of Ramadan", name_ar: "غرة شهر رمضان" },
    IslamicEvent { month: 9, day: 27, name_en: "27th Night of Ramadan", name_ar: "ليلة السابع والعشرين من رمضان" },
    IslamicEvent { month: 10, day: 1, name_en: "Eid al-Fitr", name_ar: "عيد الفطر المبارك" },
    IslamicEvent { month: 12, day: 9, name_en: "Day of Arafah", name_ar: "يوم عرفة" },
    IslamicEvent { month: 12, day: 10, name_en: "Eid al-Adha", name_ar: "عيد الأضحى المبارك" },
];

/// Return the Islamic occasion occurring on `h`, if any.
pub fn event_on(h: HijriDate) -> Option<&'static IslamicEvent> {
    ISLAMIC_EVENTS.iter().find(|e| e.month == h.month && e.day == h.day)
}

/// Live Ramadan Center snapshot calculated from the current Hijri date and configured prayer schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RamadanSnapshot {
    pub hijri: HijriDate,
    pub in_ramadan: bool,
    /// Days until Ramadan starts (0 if currently in Ramadan).
    pub days_to_ramadan: i32,
    /// Days until Eid al-Fitr (1 Shawwal).
    pub days_to_eid: i32,
    /// Seconds until Iftar (Maghrib) — valid during daytime fasting window.
    pub secs_to_iftar: i64,
    /// Seconds until Suhoor ends (Fajr) / Imsak.
    pub secs_to_suhoor: i64,
    pub imsak_minute: i32,
    pub fajr_minute: i32,
    pub maghrib_minute: i32,
    /// True while the user is between Fajr and Maghrib (fasting hours).
    pub fasting_now: bool,
}

/// Compute the live Ramadan snapshot for `today`, `local_secs`, and configured prayer schedules.
pub fn snapshot(today: Date, local_secs: i64, hijri_offset: i8, today_prayers: DaySchedule, tomorrow_prayers: DaySchedule) -> RamadanSnapshot {
    snapshot_with_hijri(today, gregorian_to_hijri(today, hijri_offset), local_secs, hijri_offset, today_prayers, tomorrow_prayers)
}

/// Compute the live Ramadan snapshot using a pre-resolved `HijriDate` (e.g. Windows ICU Umm al-Qura)
/// so the Ramadan Center stays in sync with the taskbar and calendar.
pub fn snapshot_with_hijri(today: Date, hijri: HijriDate, local_secs: i64, hijri_offset: i8, today_prayers: DaySchedule, tomorrow_prayers: DaySchedule) -> RamadanSnapshot {
    let in_ramadan = hijri.is_ramadan();

    let next_ramadan_year = if hijri.month < 9 { hijri.year } else { hijri.year + 1 };
    let next_ramadan_g = hijri_to_gregorian(HijriDate { year: next_ramadan_year, month: 9, day: 1 }, hijri_offset);
    let days_to_ramadan = if in_ramadan { 0 } else { (next_ramadan_g.days() - today.days()).max(0) as i32 };

    let next_eid_year = if hijri.month < 10 { hijri.year } else { hijri.year + 1 };
    let next_eid_g = hijri_to_gregorian(HijriDate { year: next_eid_year, month: 10, day: 1 }, hijri_offset);
    let days_to_eid = (next_eid_g.days() - today.days()).max(0) as i32;

    let sec_of_day = local_secs.rem_euclid(86_400);
    let fajr_s = today_prayers.fajr as i64 * 60;
    let maghrib_s = today_prayers.maghrib as i64 * 60;
    let fasting_now = sec_of_day >= fajr_s && sec_of_day < maghrib_s;

    let secs_to_iftar = if sec_of_day < maghrib_s { maghrib_s - sec_of_day } else { 86_400 - sec_of_day + tomorrow_prayers.maghrib as i64 * 60 };

    let secs_to_suhoor = if sec_of_day < fajr_s { fajr_s - sec_of_day } else { 86_400 - sec_of_day + tomorrow_prayers.fajr as i64 * 60 };

    RamadanSnapshot {
        hijri,
        in_ramadan,
        days_to_ramadan,
        days_to_eid,
        secs_to_iftar,
        secs_to_suhoor,
        imsak_minute: today_prayers.imsak(),
        fajr_minute: today_prayers.fajr,
        maghrib_minute: today_prayers.maghrib,
        fasting_now,
    }
}

/// Built-in daily Ramadan goals.
pub const RAMADAN_GOALS: &[(&str, &str, &str)] = &[
    ("fasting", "Fasting observed", "إتمام صيام اليوم"),
    ("prayers", "Five daily prayers on time", "الصلوات الخمس في وقتها"),
    ("quran", "Daily Quran portion (1 Juz / 20 pages)", "ورد القرآن اليومي (جزء واحد)"),
    ("athkar", "Morning & evening Athkar", "أذكار الصباح والمساء"),
    ("taraweeh", "Taraweeh / Night prayer", "صلاة التراويح وقيام الليل"),
    ("charity", "Daily charity / kindness", "صدقة أو عمل خير يومي"),
];

/// Persisted Ramadan Center tracker (Quran progress & daily goals).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RamadanTracker {
    /// Current Quran Mushaf page read (0..=604).
    pub quran_page: u16,
    /// Gregorian date key (`YYYY-MM-DD`) for daily goals.
    pub day_key: String,
    /// Completed goal IDs for `day_key`.
    pub completed_goals: BTreeSet<String>,
}

impl RamadanTracker {
    pub const TOTAL_PAGES: u16 = 604;

    pub fn ensure_day(&mut self, today: Date) {
        let key = format!("{:04}-{:02}-{:02}", today.y, today.m, today.d);
        if self.day_key != key {
            self.day_key = key;
            self.completed_goals.clear();
        }
    }

    pub fn add_pages(&mut self, delta: i16) {
        let next = (self.quran_page as i32 + delta as i32).clamp(0, Self::TOTAL_PAGES as i32);
        self.quran_page = next as u16;
    }

    /// Current Juz (1..=30) based on the standard 604-page Madani Mushaf.
    pub fn current_juz(&self) -> u8 {
        if self.quran_page == 0 {
            1
        } else {
            (((self.quran_page as u32 - 1) * 30) / Self::TOTAL_PAGES as u32 + 1).min(30) as u8
        }
    }

    pub fn quran_percent(&self) -> f32 {
        (self.quran_page as f32 / Self::TOTAL_PAGES as f32).clamp(0.0, 1.0)
    }

    pub fn toggle_goal(&mut self, today: Date, id: &str) {
        self.ensure_day(today);
        if !self.completed_goals.remove(id) {
            self.completed_goals.insert(id.to_string());
        }
    }

    pub fn goal_done(&self, id: &str) -> bool {
        self.completed_goals.contains(id)
    }
}

/// Persisted Harmony Islamic Center user progress & offline prayer cache (`islamic.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IslamicData {
    pub athkar: crate::athkar::AthkarState,
    pub ramadan: RamadanTracker,
    pub cache: crate::prayer::PrayerCache,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prayer::{calculate, PrayerParams};

    #[test]
    fn hijri_roundtrip_and_offset() {
        let g = Date::new(2026, 3, 1);
        let h = gregorian_to_hijri(g, 0);
        assert_eq!(h.year, 1447);
        assert_eq!(h.month, 9); // Ramadan 1447
        let back = hijri_to_gregorian(h, 0);
        assert!((back.days() - g.days()).abs() <= 1);

        let plus1 = gregorian_to_hijri(g, 1);
        assert_eq!(plus1.day, h.day + 1);
    }

    #[test]
    fn ramadan_snapshot_uses_real_prayer_schedule() {
        let d = Date::new(2026, 3, 1);
        let p = PrayerParams { is_ramadan: true, ..Default::default() };
        let t1 = calculate(d, &p);
        let t2 = calculate(d.add(1), &p);
        // 12:00 noon -> fasting window active
        let snap = snapshot(d, 12 * 3600, 0, t1, t2);
        assert!(snap.in_ramadan);
        assert!(snap.fasting_now);
        assert_eq!(snap.days_to_ramadan, 0);
        assert!(snap.days_to_eid > 0 && snap.days_to_eid <= 30);
        assert_eq!(snap.secs_to_iftar, t1.maghrib as i64 * 60 - 12 * 3600);
    }

    #[test]
    fn quran_tracker_clamps_and_computes_juz() {
        let mut tr = RamadanTracker::default();
        assert_eq!(tr.current_juz(), 1);
        tr.add_pages(20);
        assert_eq!(tr.quran_page, 20);
        tr.add_pages(1000);
        assert_eq!(tr.quran_page, 604);
        assert_eq!(tr.current_juz(), 30);
        tr.add_pages(-999);
        assert_eq!(tr.quran_page, 0);
    }
}
