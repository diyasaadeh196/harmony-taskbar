//! Harmony Islamic Center — Astronomical Prayer Times Engine.
//!
//! Independently authored for Harmony Taskbar. Uses standard astronomical solar equations
//! (Julian Date, solar declination, equation of time, and hour angles) to compute accurate
//! offline prayer schedules for any location, timezone, calculation method, and Asr madhhab.

use crate::date::Date;
use crate::i18n::tr_h;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// The six daily prayer timetable entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Prayer {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

impl Prayer {
    pub const ALL: [Prayer; 6] = [Prayer::Fajr, Prayer::Sunrise, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];

    /// The five obligatory prayers (excluding Sunrise).
    pub const OBLIGATORY: [Prayer; 5] = [Prayer::Fajr, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];

    pub fn index(self) -> usize {
        match self {
            Prayer::Fajr => 0,
            Prayer::Sunrise => 1,
            Prayer::Dhuhr => 2,
            Prayer::Asr => 3,
            Prayer::Maghrib => 4,
            Prayer::Isha => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Prayer::Fajr => tr_h("Fajr", "الفجر"),
            Prayer::Sunrise => tr_h("Sunrise", "الشروق"),
            Prayer::Dhuhr => tr_h("Dhuhr", "الظهر"),
            Prayer::Asr => tr_h("Asr", "العصر"),
            Prayer::Maghrib => tr_h("Maghrib", "المغرب"),
            Prayer::Isha => tr_h("Isha", "العشاء"),
        }
    }

    pub fn is_obligatory(self) -> bool {
        self != Prayer::Sunrise
    }
}

/// Recognized Islamic prayer time calculation conventions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CalculationMethod {
    #[default]
    UmmAlQura,
    MuslimWorldLeague,
    Egyptian,
    Jordan,
    Isna,
    Karachi,
    Dubai,
    Turkey,
}

impl CalculationMethod {
    pub const ALL: [CalculationMethod; 8] = [
        CalculationMethod::UmmAlQura,
        CalculationMethod::MuslimWorldLeague,
        CalculationMethod::Egyptian,
        CalculationMethod::Jordan,
        CalculationMethod::Isna,
        CalculationMethod::Karachi,
        CalculationMethod::Dubai,
        CalculationMethod::Turkey,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::UmmAlQura => tr_h("Umm al-Qura (Makkah)", "أم القرى (مكة المكرمة)"),
            Self::MuslimWorldLeague => tr_h("Muslim World League", "رابطة العالم الإسلامي"),
            Self::Egyptian => tr_h("Egyptian General Authority", "الهيئة المصرية العامة"),
            Self::Jordan => tr_h("Jordan (Awqaf)", "الأردن (وزارة الأوقاف)"),
            Self::Isna => tr_h("ISNA (North America)", "أمريكا الشمالية (ISNA)"),
            Self::Karachi => tr_h("Karachi (UIS)", "جامعة كراتشي"),
            Self::Dubai => tr_h("Dubai (IACAD)", "دبي"),
            Self::Turkey => tr_h("Turkey (Diyanet)", "تركيا (الشؤون الدينية)"),
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::UmmAlQura => tr_h("Umm al-Qura", "أم القرى"),
            Self::MuslimWorldLeague => tr_h("MWL", "رابطة العالم"),
            Self::Egyptian => tr_h("Egyptian", "المصرية"),
            Self::Jordan => tr_h("Jordan", "الأردن"),
            Self::Isna => tr_h("ISNA", "ISNA"),
            Self::Karachi => tr_h("Karachi", "كراتشي"),
            Self::Dubai => tr_h("Dubai", "دبي"),
            Self::Turkey => tr_h("Diyanet", "ديانت"),
        }
    }

    /// `(fajr_angle_deg, isha_angle_deg_or_none, isha_minutes_after_maghrib)`.
    pub fn params(self, is_ramadan: bool) -> (f64, Option<f64>, Option<f64>) {
        match self {
            Self::UmmAlQura => (18.5, None, Some(if is_ramadan { 120.0 } else { 90.0 })),
            Self::MuslimWorldLeague => (18.0, Some(17.0), None),
            Self::Egyptian => (19.5, Some(17.5), None),
            Self::Jordan => (18.0, Some(18.0), None),
            Self::Isna => (15.0, Some(15.0), None),
            Self::Karachi => (18.0, Some(18.0), None),
            Self::Dubai => (18.2, Some(18.2), None),
            Self::Turkey => (18.0, Some(17.0), None),
        }
    }
}

/// Asr juristic shadow ratio convention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AsrMethod {
    /// Shafi'i, Maliki, Hanbali (shadow length = 1x object + noon shadow).
    #[default]
    Standard,
    /// Hanafi (shadow length = 2x object + noon shadow).
    Hanafi,
}

impl AsrMethod {
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => tr_h("Shafi'i / Standard", "الشافعي / الجمهور"),
            Self::Hanafi => tr_h("Hanafi", "الحنفي"),
        }
    }

    fn shadow_factor(self) -> f64 {
        match self {
            Self::Standard => 1.0,
            Self::Hanafi => 2.0,
        }
    }
}

/// Adjustment rules for high latitudes where twilight persists through the night.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HighLatRule {
    #[default]
    AngleBased,
    MiddleOfNight,
    SeventhOfNight,
    None,
}

impl HighLatRule {
    pub fn label(self) -> &'static str {
        match self {
            Self::AngleBased => tr_h("Angle", "الزاوية"),
            Self::MiddleOfNight => tr_h("Mid-night", "منتصف الليل"),
            Self::SeventhOfNight => tr_h("1/7 night", "سبع الليل"),
            Self::None => tr_h("None", "بدون"),
        }
    }
}

/// Preset world cities for convenient manual selection (with exact coordinates and standard UTC offset).
#[derive(Clone, Copy, Debug)]
pub struct CityPreset {
    pub name_en: &'static str,
    pub name_ar: &'static str,
    pub country_en: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub tz_minutes: i32,
    pub method: CalculationMethod,
}

impl CityPreset {
    pub fn label(&self) -> &'static str {
        tr_h(self.name_en, self.name_ar)
    }
}

pub const CITY_PRESETS: &[CityPreset] = &[
    CityPreset { name_en: "Makkah", name_ar: "مكة المكرمة", country_en: "Saudi Arabia", lat: 21.4225, lon: 39.8262, tz_minutes: 180, method: CalculationMethod::UmmAlQura },
    CityPreset { name_en: "Madinah", name_ar: "المدينة المنورة", country_en: "Saudi Arabia", lat: 24.4672, lon: 39.6111, tz_minutes: 180, method: CalculationMethod::UmmAlQura },
    CityPreset { name_en: "Riyadh", name_ar: "الرياض", country_en: "Saudi Arabia", lat: 24.7136, lon: 46.6753, tz_minutes: 180, method: CalculationMethod::UmmAlQura },
    CityPreset { name_en: "Amman", name_ar: "عمّان", country_en: "Jordan", lat: 31.9454, lon: 35.9284, tz_minutes: 180, method: CalculationMethod::Jordan },
    CityPreset { name_en: "Jerusalem", name_ar: "القدس", country_en: "Palestine", lat: 31.7683, lon: 35.2137, tz_minutes: 120, method: CalculationMethod::Jordan },
    CityPreset { name_en: "Cairo", name_ar: "القاهرة", country_en: "Egypt", lat: 30.0444, lon: 31.2357, tz_minutes: 120, method: CalculationMethod::Egyptian },
    CityPreset { name_en: "Dubai", name_ar: "دبي", country_en: "UAE", lat: 25.2048, lon: 55.2708, tz_minutes: 240, method: CalculationMethod::Dubai },
    CityPreset { name_en: "Istanbul", name_ar: "إسطنبول", country_en: "Turkey", lat: 41.0082, lon: 28.9784, tz_minutes: 180, method: CalculationMethod::Turkey },
    CityPreset { name_en: "London", name_ar: "لندن", country_en: "UK", lat: 51.5074, lon: -0.1278, tz_minutes: 0, method: CalculationMethod::MuslimWorldLeague },
    CityPreset { name_en: "New York", name_ar: "نيويورك", country_en: "USA", lat: 40.7128, lon: -74.0060, tz_minutes: -300, method: CalculationMethod::Isna },
    CityPreset { name_en: "Karachi", name_ar: "كراتشي", country_en: "Pakistan", lat: 24.8607, lon: 67.0011, tz_minutes: 300, method: CalculationMethod::Karachi },
    CityPreset { name_en: "Jakarta", name_ar: "جاكرتا", country_en: "Indonesia", lat: -6.2088, lon: 106.8456, tz_minutes: 420, method: CalculationMethod::MuslimWorldLeague },
];

/// Input parameters for computing a prayer timetable.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrayerParams {
    pub lat: f64,
    pub lon: f64,
    /// Local UTC offset in minutes (e.g. +180 for UTC+3, -300 for UTC-5).
    pub tz_minutes: i32,
    pub method: CalculationMethod,
    pub asr: AsrMethod,
    pub high_lat: HighLatRule,
    /// Manual per-prayer correction in minutes: `[Fajr, Sunrise, Dhuhr, Asr, Maghrib, Isha]`.
    pub offsets: [i16; 6],
    /// Whether the date falls in Ramadan (affects Umm al-Qura Isha interval: 120 vs 90 min).
    pub is_ramadan: bool,
}

impl Default for PrayerParams {
    fn default() -> Self {
        Self { lat: 21.4225, lon: 39.8262, tz_minutes: 180, method: CalculationMethod::UmmAlQura, asr: AsrMethod::Standard, high_lat: HighLatRule::AngleBased, offsets: [0; 6], is_ramadan: false }
    }
}

/// Computed prayer schedule for a single Gregorian calendar date.
/// Times are stored as minutes since local midnight `[0..1439]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaySchedule {
    pub date: Date,
    pub fajr: i32,
    pub sunrise: i32,
    pub dhuhr: i32,
    pub asr: i32,
    pub maghrib: i32,
    pub isha: i32,
}

impl DaySchedule {
    /// Minutes since local midnight for a specific prayer.
    pub fn at(&self, p: Prayer) -> i32 {
        match p {
            Prayer::Fajr => self.fajr,
            Prayer::Sunrise => self.sunrise,
            Prayer::Dhuhr => self.dhuhr,
            Prayer::Asr => self.asr,
            Prayer::Maghrib => self.maghrib,
            Prayer::Isha => self.isha,
        }
    }

    /// All six `(Prayer, minutes_since_midnight)` entries in chronological order.
    pub fn entries(&self) -> [(Prayer, i32); 6] {
        [(Prayer::Fajr, self.fajr), (Prayer::Sunrise, self.sunrise), (Prayer::Dhuhr, self.dhuhr), (Prayer::Asr, self.asr), (Prayer::Maghrib, self.maghrib), (Prayer::Isha, self.isha)]
    }

    /// Traditional Imsak time (10 minutes before Fajr).
    pub fn imsak(&self) -> i32 {
        (self.fajr - 10).rem_euclid(1440)
    }

    /// Last third of the night (Qiyam / Tahajjud), between Maghrib and next Fajr.
    pub fn last_third_of_night(&self) -> i32 {
        let night = ((self.fajr + 1440) - self.maghrib).rem_euclid(1440);
        (self.maghrib + (night * 2) / 3).rem_euclid(1440)
    }
}

/// Duration (in seconds) after an obligatory Adhan during which Harmony counts upward
/// before transitioning to the countdown for the next prayer (1 hour = 3600 seconds).
pub const POST_ADHAN_SECS: i64 = 3600;

/// Active prayer status at a specific local timestamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrayerStatus {
    /// The prayer period currently active (the most recent prayer that has already entered).
    pub current: Prayer,
    /// The upcoming prayer.
    pub next: Prayer,
    /// Scheduled minute-of-day of the upcoming prayer.
    pub next_minute: i32,
    /// Remaining seconds until `next` prayer enters (always >= 0).
    pub remaining_secs: i64,
    /// Fraction `[0.0..1.0]` elapsed between `current` and `next` prayer.
    pub progress_milli: u16,
    /// Active 1-hour count-up window after an obligatory Adhan: `Some((prayer, adhan_minute, elapsed_secs))`
    /// where `0 <= elapsed_secs < POST_ADHAN_SECS`.
    pub since_adhan: Option<(Prayer, i32, i64)>,
    /// True after today's Isha has entered and before 12:00 midnight (`00:00`), keeping the
    /// Adhan times page locked to today's schedule until midnight.
    pub after_isha_today: bool,
}

/// Offline local cache of calculated schedules (for fast lookups & offline viewing).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PrayerCache {
    pub key: String,
    pub days: Vec<DaySchedule>,
}

impl PrayerCache {
    pub fn cache_key(p: &PrayerParams) -> String {
        format!("{:.3},{:.3},{},{:?},{:?},{:?},{:?},{}", p.lat, p.lon, p.tz_minutes, p.method, p.asr, p.high_lat, p.offsets, p.is_ramadan)
    }

    pub fn get_or_compute(&mut self, date: Date, params: &PrayerParams) -> DaySchedule {
        let key = Self::cache_key(params);
        if self.key != key {
            self.key = key;
            self.days.clear();
        }
        if let Some(found) = self.days.iter().find(|d| d.date == date) {
            return *found;
        }
        let s = calculate(date, params);
        self.days.push(s);
        if self.days.len() > 45 {
            self.days.remove(0);
        }
        s
    }
}

/// Compute a single day's prayer timetable using solar astronomical equations.
pub fn calculate(date: Date, params: &PrayerParams) -> DaySchedule {
    let lat = params.lat.clamp(-66.0, 66.0);
    let lon = params.lon.clamp(-180.0, 180.0);
    let tz_hours = params.tz_minutes as f64 / 60.0;

    let jd = julian_day(date.y, date.m as i32, date.d as i32) - lon / (15.0 * 24.0);

    // Initial estimates in fractions of a day (hours / 24).
    let mut fajr_h = 5.0;
    let mut sunrise_h = 6.0;
    let mut dhuhr_h = 12.0;
    let mut asr_h = 15.0;
    let mut maghrib_h = 18.0;
    let mut isha_h = 19.5;

    let (fajr_angle, isha_angle, isha_interval) = params.method.params(params.is_ramadan);

    // Two iterations refine solar coordinates to sub-second accuracy.
    for _ in 0..2 {
        dhuhr_h = compute_mid_day(jd + dhuhr_h / 24.0);

        let sun_alt = 0.833; // Solar radius + atmospheric refraction at sea level.
        sunrise_h = compute_time(jd + sunrise_h / 24.0, lat, -sun_alt, false).unwrap_or(dhuhr_h - 6.0);
        maghrib_h = compute_time(jd + maghrib_h / 24.0, lat, -sun_alt, true).unwrap_or(dhuhr_h + 6.0);

        asr_h = compute_asr(jd + asr_h / 24.0, lat, params.asr.shadow_factor()).unwrap_or(dhuhr_h + 3.5);

        let raw_fajr = compute_time(jd + fajr_h / 24.0, lat, -fajr_angle, false);
        let raw_isha = match (isha_angle, isha_interval) {
            (Some(ang), _) => compute_time(jd + isha_h / 24.0, lat, -ang, true),
            (None, Some(mins)) => Some(maghrib_h + mins / 60.0),
            _ => Some(maghrib_h + 1.5),
        };

        let night_hours = (sunrise_h + 24.0 - maghrib_h).rem_euclid(24.0);
        fajr_h = adjust_high_lat(raw_fajr, sunrise_h, night_hours, fajr_angle, true, params.high_lat);
        isha_h = if let Some(ang) = isha_angle { adjust_high_lat(raw_isha, maghrib_h, night_hours, ang, false, params.high_lat) } else { raw_isha.unwrap_or(maghrib_h + 1.5) };
    }

    let shift = tz_hours - lon / 15.0;
    let to_min = |hours: f64, offset: i16| -> i32 {
        let m = ((hours + shift) * 60.0).round() as i32 + offset as i32;
        m.rem_euclid(1440)
    };

    // Standard Dhuhr safety margin (+1 min past exact solar transit for zawal).
    DaySchedule {
        date,
        fajr: to_min(fajr_h, params.offsets[0]),
        sunrise: to_min(sunrise_h, params.offsets[1]),
        dhuhr: to_min(dhuhr_h + 1.0 / 60.0, params.offsets[2]),
        asr: to_min(asr_h, params.offsets[3]),
        maghrib: to_min(maghrib_h, params.offsets[4]),
        isha: to_min(isha_h, params.offsets[5]),
    }
}

/// Compute a 7-day weekly prayer schedule starting from `start_date`.
pub fn week_schedule(start_date: Date, params: &PrayerParams) -> Vec<DaySchedule> {
    (0..7).map(|i| calculate(start_date.add(i), params)).collect()
}

/// Determine current active prayer, next upcoming prayer, 1-hour post-Adhan count-up state,
/// and whether the page should remain locked on today's schedule until 12:00 midnight.
/// `local_secs` is local Unix timestamp (as returned by `util::local_now()`).
pub fn status(local_secs: i64, today: DaySchedule, tomorrow: DaySchedule) -> PrayerStatus {
    let sec_of_day = local_secs.rem_euclid(86_400);
    let entries = today.entries();

    // Find the most recent obligatory Adhan prayer that has entered today within the last 1 hour.
    let since_adhan = Prayer::OBLIGATORY.iter().rev().find_map(|&p| {
        let mins = today.at(p);
        let adhan_sec = mins as i64 * 60;
        let elapsed = sec_of_day - adhan_sec;
        (0..POST_ADHAN_SECS).contains(&elapsed).then_some((p, mins, elapsed))
    });

    for (idx, &(p, mins)) in entries.iter().enumerate() {
        let target = mins as i64 * 60;
        if sec_of_day < target {
            let (prev_p, prev_secs) = if idx == 0 { (Prayer::Isha, (today.isha as i64 * 60) - 86_400) } else { (entries[idx - 1].0, entries[idx - 1].1 as i64 * 60) };
            let span = (target - prev_secs).max(1);
            let elapsed = (sec_of_day - prev_secs).clamp(0, span);
            return PrayerStatus {
                current: prev_p,
                next: p,
                next_minute: mins,
                remaining_secs: target - sec_of_day,
                progress_milli: ((elapsed * 1000) / span) as u16,
                since_adhan,
                after_isha_today: false,
            };
        }
    }

    // Past today's Isha, before 12:00 midnight -> keep the Adhan times page on today until 00:00.
    let target = 86_400 + tomorrow.fajr as i64 * 60;
    let prev_secs = today.isha as i64 * 60;
    let span = (target - prev_secs).max(1);
    let elapsed = (sec_of_day - prev_secs).clamp(0, span);
    PrayerStatus {
        current: Prayer::Isha,
        next: Prayer::Fajr,
        next_minute: tomorrow.fajr,
        remaining_secs: target - sec_of_day,
        progress_milli: ((elapsed * 1000) / span) as u16,
        since_adhan,
        after_isha_today: true,
    }
}

/// Format elapsed time since an Adhan in compact form (`+0m` .. `+59m` / `+14د`).
pub fn format_elapsed(secs: i64) -> String {
    let m = (secs.max(0) / 60).min(60);
    format!("+{m}{}", tr_h("m", "د"))
}

/// Format elapsed time since an Adhan in clock form (`+00:14` out of `01:00`).
pub fn format_elapsed_clock(secs: i64) -> String {
    let s = secs.clamp(0, POST_ADHAN_SECS);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    format!("+{h:02}:{m:02}")
}

/// Format a minute-of-day `[0..1439]` in 24h (`05:14`) or 12h (`5:14 AM`) format.
pub fn format_time(mins: i32, h24: bool) -> String {
    let m = mins.rem_euclid(1440);
    let h = m / 60;
    let min = m % 60;
    if h24 {
        format!("{h:02}:{min:02}")
    } else {
        let h12 = match h % 12 {
            0 => 12,
            x => x,
        };
        let suffix = if h < 12 { tr_h("AM", "ص") } else { tr_h("PM", "م") };
        format!("{h12}:{min:02} {suffix}")
    }
}

/// Format a countdown in compact form: `1h 24m` / `1س 24د` or `12m` / `12د` or `45s` / `45ث`.
pub fn format_countdown(secs: i64) -> String {
    let s = secs.max(0);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let rem_s = s % 60;
    if h > 0 {
        format!("{h}{} {m:02}{}", tr_h("h", "س"), tr_h("m", "د"))
    } else if m > 0 {
        format!("{m}{}", tr_h("m", "د"))
    } else {
        format!("{rem_s}{}", tr_h("s", "ث"))
    }
}

// --- Solar astronomy internals (USNO / Meeus low-precision ephemeris, accuracy < 1 arcmin) ---

fn julian_day(year: i32, month: i32, day: i32) -> f64 {
    let (y, m) = if month <= 2 { (year - 1, month + 12) } else { (year, month) };
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor() + (30.6001 * (m as f64 + 1.0)).floor() + day as f64 + b - 1524.5
}

/// Returns `(declination_rad, equation_of_time_hours)` for Julian day `jd`.
fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0);
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let l = (q + 1.915 * deg_sin(g) + 0.020 * deg_sin(2.0 * g)).rem_euclid(360.0);

    let e = 23.439 - 0.00000036 * d;
    let ra = rad_to_deg(deg_cos(e).mul_add(deg_sin(l), 0.0).atan2(deg_cos(l))).rem_euclid(360.0) / 15.0;
    let decl = (deg_sin(e) * deg_sin(l)).asin();
    let eqt = q / 15.0 - ra;
    let eqt = if eqt > 12.0 {
        eqt - 24.0
    } else if eqt < -12.0 {
        eqt + 24.0
    } else {
        eqt
    };
    (decl, eqt)
}

fn compute_mid_day(jd: f64) -> f64 {
    let (_, eqt) = sun_position(jd);
    (12.0 - eqt).rem_euclid(24.0)
}

fn compute_time(jd: f64, lat_deg: f64, altitude_deg: f64, afternoon: bool) -> Option<f64> {
    let (decl, _) = sun_position(jd);
    let mid = compute_mid_day(jd);
    let lat = deg_to_rad(lat_deg);
    let alt = deg_to_rad(altitude_deg);
    let cos_ha = (alt.sin() - lat.sin() * decl.sin()) / (lat.cos() * decl.cos());
    if !(-1.0..=1.0).contains(&cos_ha) {
        return None;
    }
    let ha_hours = rad_to_deg(cos_ha.acos()) / 15.0;
    Some(if afternoon { mid + ha_hours } else { mid - ha_hours })
}

fn compute_asr(jd: f64, lat_deg: f64, shadow_factor: f64) -> Option<f64> {
    let (decl, _) = sun_position(jd);
    let lat = deg_to_rad(lat_deg);
    let angle = rad_to_deg((1.0 / (shadow_factor + (lat - decl).abs().tan())).atan());
    compute_time(jd, lat_deg, angle, true)
}

fn adjust_high_lat(computed: Option<f64>, base: f64, night_hours: f64, angle: f64, before_sunrise: bool, rule: HighLatRule) -> f64 {
    let portion = match rule {
        HighLatRule::None => return computed.unwrap_or(if before_sunrise { base - 1.5 } else { base + 1.5 }),
        HighLatRule::MiddleOfNight => 0.5,
        HighLatRule::SeventhOfNight => 1.0 / 7.0,
        HighLatRule::AngleBased => angle / 60.0,
    };
    let max_diff = portion * night_hours;
    match computed {
        Some(t) => {
            let diff = if before_sunrise { (base - t).rem_euclid(24.0) } else { (t - base).rem_euclid(24.0) };
            if diff > max_diff {
                if before_sunrise {
                    base - max_diff
                } else {
                    base + max_diff
                }
            } else {
                t
            }
        }
        None => {
            if before_sunrise {
                base - max_diff
            } else {
                base + max_diff
            }
        }
    }
}

fn deg_to_rad(d: f64) -> f64 {
    d * PI / 180.0
}
fn rad_to_deg(r: f64) -> f64 {
    r * 180.0 / PI
}
fn deg_sin(d: f64) -> f64 {
    deg_to_rad(d).sin()
}
fn deg_cos(d: f64) -> f64 {
    deg_to_rad(d).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makkah_schedule_is_astronomically_sound() {
        // Makkah on Vernal Equinox (March 21, 2026), UTC+3, Umm al-Qura.
        let p = PrayerParams { lat: 21.4225, lon: 39.8262, tz_minutes: 180, method: CalculationMethod::UmmAlQura, ..Default::default() };
        let s = calculate(Date::new(2026, 3, 21), &p);
        // Expected around: Fajr ~05:05, Sunrise ~06:22, Dhuhr ~12:28, Asr ~15:52, Maghrib ~18:32, Isha ~20:02 (90m after Maghrib)
        assert!((290..=325).contains(&s.fajr), "Fajr = {}", s.fajr);
        assert!((370..=395).contains(&s.sunrise), "Sunrise = {}", s.sunrise);
        assert!((735..=760).contains(&s.dhuhr), "Dhuhr = {}", s.dhuhr);
        assert!((935..=970).contains(&s.asr), "Asr = {}", s.asr);
        assert!((1100..=1125).contains(&s.maghrib), "Maghrib = {}", s.maghrib);
        assert_eq!(s.isha, (s.maghrib + 90).rem_euclid(1440));
        assert!(s.fajr < s.sunrise && s.sunrise < s.dhuhr && s.dhuhr < s.asr && s.asr < s.maghrib && s.maghrib < s.isha);
    }

    #[test]
    fn ramadan_umm_al_qura_uses_120_minute_isha() {
        let p = PrayerParams { is_ramadan: true, ..Default::default() };
        let s = calculate(Date::new(2026, 3, 1), &p);
        assert_eq!((s.isha - s.maghrib).rem_euclid(1440), 120);
    }

    #[test]
    fn hanafi_asr_is_later_than_shafi() {
        let date = Date::new(2026, 6, 21);
        let shafi = calculate(date, &PrayerParams { asr: AsrMethod::Standard, ..Default::default() });
        let hanafi = calculate(date, &PrayerParams { asr: AsrMethod::Hanafi, ..Default::default() });
        assert!(hanafi.asr > shafi.asr + 30, "Hanafi ({}) should be >30m after Shafi ({})", hanafi.asr, shafi.asr);
    }

    #[test]
    fn high_latitude_london_summer_produces_valid_fajr_and_isha() {
        let p = PrayerParams {
            lat: 51.5074,
            lon: -0.1278,
            tz_minutes: 60, // BST
            method: CalculationMethod::MuslimWorldLeague,
            high_lat: HighLatRule::AngleBased,
            ..Default::default()
        };
        let s = calculate(Date::new(2026, 6, 21), &p);
        assert!(s.fajr < s.sunrise && s.sunrise < s.dhuhr && s.dhuhr < s.asr && s.asr < s.maghrib);
        assert!(s.isha > s.maghrib || s.isha < s.fajr);
    }

    #[test]
    fn manual_offsets_shift_exact_prayers() {
        let date = Date::new(2026, 5, 10);
        let base = calculate(date, &PrayerParams::default());
        let shifted = calculate(date, &PrayerParams { offsets: [5, 0, -2, 3, 4, -1], ..Default::default() });
        assert_eq!(shifted.fajr, (base.fajr + 5).rem_euclid(1440));
        assert_eq!(shifted.dhuhr, (base.dhuhr - 2).rem_euclid(1440));
        assert_eq!(shifted.maghrib, (base.maghrib + 4).rem_euclid(1440));
    }

    #[test]
    fn status_rolls_over_after_isha_to_tomorrows_fajr() {
        let d1 = Date::new(2026, 4, 1);
        let d2 = d1.add(1);
        let p = PrayerParams::default();
        let today = calculate(d1, &p);
        let tomorrow = calculate(d2, &p);
        // 23:00 local time (after Isha, before midnight) -> locked on today until 00:00
        let st = status(23 * 3600, today, tomorrow);
        assert_eq!(st.current, Prayer::Isha);
        assert_eq!(st.next, Prayer::Fajr);
        assert!(st.after_isha_today);
        assert_eq!(st.remaining_secs, 3600 + tomorrow.fajr as i64 * 60);

        // 00:05 after midnight -> flipped cleanly to the new day's Fajr
        let after_midnight = status(5 * 60, tomorrow, calculate(d2.add(1), &p));
        assert!(!after_midnight.after_isha_today);
        assert_eq!(after_midnight.next, Prayer::Fajr);
        assert_eq!(after_midnight.since_adhan, None);
    }

    #[test]
    fn one_hour_post_adhan_counter_runs_for_60_minutes_then_advances() {
        let d1 = Date::new(2026, 4, 1);
        let d2 = d1.add(1);
        let p = PrayerParams::default();
        let today = calculate(d1, &p);
        let tomorrow = calculate(d2, &p);

        let asr_sec = today.asr as i64 * 60;
        // 1 minute before Asr -> counting down to Asr, no post-adhan counter
        let before = status(asr_sec - 60, today, tomorrow);
        assert_eq!(before.since_adhan, None);
        assert_eq!(before.next, Prayer::Asr);

        // At exact Asr Adhan -> 1-hour counter begins at 0s
        let at_adhan = status(asr_sec, today, tomorrow);
        assert_eq!(at_adhan.since_adhan, Some((Prayer::Asr, today.asr, 0)));

        // 35 minutes after Asr -> counter still active at 2100s
        let mid = status(asr_sec + 35 * 60, today, tomorrow);
        assert_eq!(mid.since_adhan, Some((Prayer::Asr, today.asr, 35 * 60)));

        // 60 minutes after Asr -> counter ends and switches to next prayer countdown (Maghrib)
        let after_hour = status(asr_sec + 3600, today, tomorrow);
        assert_eq!(after_hour.since_adhan, None);
        assert_eq!(after_hour.next, Prayer::Maghrib);

        // Sunrise does NOT start an Adhan counter
        let at_sunrise = status(today.sunrise as i64 * 60 + 60, today, tomorrow);
        assert!(at_sunrise.since_adhan.is_none_or(|(pr, _, _)| pr == Prayer::Fajr));
    }

    #[test]
    fn weekly_schedule_and_cache_work_offline() {
        let p = PrayerParams::default();
        let week = week_schedule(Date::new(2026, 5, 1), &p);
        assert_eq!(week.len(), 7);
        let mut cache = PrayerCache::default();
        let first = cache.get_or_compute(Date::new(2026, 5, 1), &p);
        assert_eq!(first, week[0]);
        assert_eq!(cache.days.len(), 1);
        let cached = cache.get_or_compute(Date::new(2026, 5, 1), &p);
        assert_eq!(cached, first);
    }
}
