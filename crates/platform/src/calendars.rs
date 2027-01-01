//! Days in the Islamic (Hijri) and Gregorian (Miladi) calendars via Windows ICU.
use harmony_core::calendars::{locale, Day};
use harmony_core::config::Calendar;
use harmony_core::date::Date;
use harmony_core::i18n;
use std::cell::RefCell;
use std::ffi::{c_void, CString};
use std::rc::Rc;
use std::sync::OnceLock;
use windows::core::{s, w};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

/// `UDateFormat` and `UDateTimePatternGenerator`. Nothing went wrong while a status is not above 0.
type Handle = *mut c_void;
type Open = unsafe extern "C" fn(i32, i32, *const i8, *const u16, i32, *const u16, i32, *mut i32) -> Handle;
type Format = unsafe extern "C" fn(Handle, f64, *mut u16, i32, *mut c_void, *mut i32) -> i32;
type OpenWays = unsafe extern "C" fn(*const i8, *mut i32) -> Handle;
type BestWay = unsafe extern "C" fn(Handle, *const u16, i32, *mut u16, i32, *mut i32) -> i32;
type Close = unsafe extern "C" fn(Handle);

struct Icu {
    open: Open,
    format: Format,
    open_ways: OpenWays,
    best_way: BestWay,
    close_ways: Close,
}
fn icu() -> Option<&'static Icu> {
    static ICU: OnceLock<Option<Icu>> = OnceLock::new();
    let load = || unsafe {
        let m = LoadLibraryExW(w!("icu.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        type Any = unsafe extern "system" fn() -> isize;
        Some(Icu {
            open: std::mem::transmute::<Any, Open>(GetProcAddress(m, s!("udat_open"))?),
            format: std::mem::transmute::<Any, Format>(GetProcAddress(m, s!("udat_format"))?),
            open_ways: std::mem::transmute::<Any, OpenWays>(GetProcAddress(m, s!("udatpg_open"))?),
            best_way: std::mem::transmute::<Any, BestWay>(GetProcAddress(m, s!("udatpg_getBestPattern"))?),
            close_ways: std::mem::transmute::<Any, Close>(GetProcAddress(m, s!("udatpg_close"))?),
        })
    };
    ICU.get_or_init(load).as_ref()
}

/// What ICU writes into such a buffer, unless something went wrong.
fn written(write: impl FnOnce(*mut u16, i32, *mut i32) -> i32) -> Option<String> {
    let (mut b, mut status) = ([0u16; 256], 0);
    let n = write(b.as_mut_ptr(), b.len() as i32, &mut status);
    (status <= 0).then(|| b.get(..n as usize).map(String::from_utf16_lossy))?
}

/// Writes days in one calendar and one language. It is never closed: there are only as many as were chosen, and at the end of the program its
/// DLL may be gone before it.
struct Writer(&'static Icu, Handle);
impl Writer {
    fn open_pattern(locale: &str, pattern: &str) -> Option<Self> {
        let icu = icu()?;
        let name = CString::new(locale).ok()?;
        let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let (zone, pattern) = (wide("UTC"), wide(pattern));
        // By the pattern alone, not by a style for the time and one for the date.
        const PATTERN: i32 = -2;
        unsafe {
            let mut status = 0;
            let format = (icu.open)(PATTERN, PATTERN, name.as_ptr(), zone.as_ptr(), zone.len() as i32, pattern.as_ptr(), pattern.len() as i32, &mut status);
            (status <= 0 && !format.is_null()).then_some(Self(icu, format))
        }
    }
    fn new(locale: &str) -> Option<Self> {
        let icu = icu()?;
        let name = CString::new(locale).ok()?;
        let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        unsafe {
            let mut status = 0;
            let ways = (icu.open_ways)(name.as_ptr(), &mut status);
            if status > 0 || ways.is_null() {
                return None;
            }
            let way = |like: &str| {
                let like = wide(like);
                written(|b, len, status| (icu.best_way)(ways, like.as_ptr(), like.len() as i32, b, len, status))
            };
            let full = way("MMMMd");
            let digits = way("yMd");
            (icu.close_ways)(ways);
            Self::open_pattern(locale, &Day::pattern(&full?, &digits?))
        }
    }
    fn format(&self, day: Date) -> Option<String> {
        let noon = day.at(12 * 60) as f64 * 1000.0;
        written(|b, len, status| unsafe { (self.0.format)(self.1, noon, b, len, std::ptr::null_mut(), status) })
    }
    fn day(&self, day: Date) -> Option<Day> {
        Day::read(&self.format(day)?)
    }
}

/// One calendar in one language, with the days that were asked for. A month is drawn many times while it moves.
struct Known {
    of: Calendar,
    tag: &'static str,
    writer: Option<Writer>,
    days: Vec<(Date, Option<Rc<Day>>)>,
}

/// The day as that calendar has it, in the language in use. `None` if Windows does not know.
pub fn day(of: Calendar, day: Date) -> Option<Rc<Day>> {
    thread_local!(static KNOWN: RefCell<Vec<Known>> = const { RefCell::new(vec![]) });
    if of == Calendar::Off {
        return None;
    }
    let tag = i18n::tag();
    KNOWN.with_borrow_mut(|all| {
        let i = all.iter().position(|k| k.of == of && k.tag == tag).unwrap_or_else(|| {
            all.push(Known { of, tag, writer: locale(of, tag).and_then(|l| Writer::new(&l)), days: vec![] });
            all.len() - 1
        });
        let known = &mut all[i];
        if let Some((_, d)) = known.days.iter().find(|(d, _)| *d == day) {
            return d.clone();
        }
        // The pages that somebody turns are soon more than are ever seen again.
        if known.days.len() > 200 {
            known.days.clear();
        }
        let found = known.writer.as_ref().and_then(|w| w.day(day)).map(Rc::new);
        known.days.push((day, found.clone()));
        found
    })
}

/// Numeric Hijri (Umm al-Qura) date for `day` via Windows ICU so every view agrees with the calendar.
pub fn hijri(day: Date) -> Option<harmony_core::ramadan::HijriDate> {
    struct HijriCache {
        writer: Option<Writer>,
        days: Vec<(Date, Option<harmony_core::ramadan::HijriDate>)>,
    }
    thread_local!(static CACHE: RefCell<Option<HijriCache>> = const { RefCell::new(None) });
    CACHE.with_borrow_mut(|slot| {
        let cache = slot.get_or_insert_with(|| HijriCache { writer: Writer::open_pattern("en_US@calendar=islamic-umalqura;numbers=latn", "y|M|d"), days: vec![] });
        if let Some((_, h)) = cache.days.iter().find(|(d, _)| *d == day) {
            return *h;
        }
        if cache.days.len() > 200 {
            cache.days.clear();
        }
        let found = cache.writer.as_ref().and_then(|w| w.format(day)).and_then(|s| {
            let mut p = s.split('|');
            let year: i32 = p.next()?.trim().parse().ok()?;
            let month: u8 = p.next()?.trim().parse().ok()?;
            let day: u8 = p.next()?.trim().parse().ok()?;
            (p.next().is_none() && (1..=12).contains(&month) && (1..=30).contains(&day)).then_some(harmony_core::ramadan::HijriDate { year, month, day })
        });
        cache.days.push((day, found));
        found
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_knows_gregorian_and_islamic_calendars() {
        let on = |of, y, m, d| day(of, Date::new(y, m, d)).map(|d| (*d).clone()).unwrap_or_default();
        assert_eq!(on(Calendar::Islamic, 2026, 5, 14).number, "27");
        assert_eq!(on(Calendar::Gregorian, 2026, 5, 14).full, "May 14");
        assert_eq!(day(Calendar::Off, Date::new(2026, 5, 14)), None);
        let d = Date::new(2027, 1, 1);
        let cal = day(Calendar::Islamic, d).unwrap();
        let h = hijri(d).unwrap();
        assert_eq!(h.day.to_string(), cal.number);
    }
}
