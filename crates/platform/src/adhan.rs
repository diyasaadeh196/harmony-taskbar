//! Harmony Islamic Center — Native Windows Prayer Alert Audio & Timezone Helper.
//!
//! Independently authored for Harmony Taskbar. Supports silent mode, a gentle built-in
//! Windows notification chime, or playback of a user-chosen local `.wav` Adhan audio file
//! via `PlaySoundW` without requiring external codecs or blocking the UI thread.

use crate::util;
use windows::core::{w, HSTRING};
use windows::Win32::Media::Audio::*;

/// Compute the current local timezone offset from UTC in minutes (including Daylight Saving Time).
pub fn local_tz_offset_minutes() -> i32 {
    let diff = util::local_now() - util::now();
    ((diff + if diff >= 0 { 30 } else { -30 }) / 60) as i32
}

/// Play a soft Windows calendar/notification chime asynchronously.
pub fn play_chime() {
    let calendar_wav = HSTRING::from(util::system("..\\Media\\Windows Notify Calendar.wav"));
    let ok = unsafe { PlaySoundW(&calendar_wav, None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT).as_bool() };
    if !ok {
        let _ = unsafe { PlaySoundW(w!("SystemNotification"), None, SND_ALIAS | SND_ASYNC | SND_NODEFAULT | SND_SYSTEM) };
    }
}

/// Play a user-selected local `.wav` Adhan file asynchronously. Falls back to `play_chime()` if missing.
pub fn play_file(path: &str) {
    let clean = path.trim().trim_matches('"');
    if !clean.is_empty() && std::path::Path::new(clean).is_file() {
        let file = HSTRING::from(clean);
        if unsafe { PlaySoundW(&file, None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT).as_bool() } {
            return;
        }
    }
    play_chime();
}

/// Immediately silence any currently playing Adhan or chime audio.
pub fn stop() {
    let _ = unsafe { PlaySoundW(None, None, SND_PURGE) };
}
