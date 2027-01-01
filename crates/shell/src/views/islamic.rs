//! Harmony Islamic Center — Prayer Times, Athkar, Ramadan Center & Qibla Compass.
//!
//! Independently authored for Harmony Taskbar. Combines offline astronomical prayer
//! calculations, verified authentic Athkar with interactive counters, seasonal Ramadan
//! tracking, and a native Direct2D Qibla compass dial inside a unified glass panel.

use crate::state::*;
use crate::ui::*;
use harmony_compose::{Align, TextStyle};
use harmony_core::athkar::{self, AthkarCategory};
use harmony_core::color::{rgb, Color, HARMONY_CYAN, HARMONY_PURPLE};
use harmony_core::date::Date;
use harmony_core::i18n::{tr, tr_h};
use harmony_core::prayer::{self, Prayer};
use harmony_core::qibla;
use harmony_core::ramadan::{self, RAMADAN_GOALS};
use harmony_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 448.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W.min(ctx.w - 24.0), 618.0_f32.min(ctx.h - 90.0))
}

/// Decorative 8-pointed Rub el Hizb Islamic geometric star drawn natively with Direct2D contours.
fn draw_rub_el_hizb(ui: &Ui, cx: f32, cy: f32, radius: f32, col: Color) {
    let square = |angle_deg: f32| -> Vec<(f32, f32)> {
        (0..4)
            .map(|i| {
                let a = (angle_deg + i as f32 * 90.0).to_radians();
                (cx + radius * a.cos(), cy + radius * a.sin())
            })
            .collect()
    };
    let s1 = square(45.0);
    let s2 = square(0.0);
    ui.p.contours(&[s1], rect(0.0, 0.0, 1.0, 1.0), col);
    ui.p.contours(&[s2], rect(0.0, 0.0, 1.0, 1.0), col);
}

/// Multi-layered Islamic geometric rosette (outer Rub el Hizb + concentric filigree ring + inner star + jewel center).
fn draw_islamic_rosette(ui: &Ui, cx: f32, cy: f32, radius: f32, primary: Color, secondary: Color) {
    draw_rub_el_hizb(ui, cx, cy, radius, primary);
    ui.p.ring(cx, cy, radius * 0.78, 1.0, 1.0, secondary, secondary);
    draw_rub_el_hizb(ui, cx, cy, radius * 0.54, secondary);
    ui.p.ring(cx, cy, radius * 0.34, 0.9, 1.0, primary, primary);
    ui.p.circle(cx, cy, (radius * 0.10).max(2.0), secondary);
}

/// Ornamental horizontal Islamic divider with flanking lines, twin dots, and a centered 8-point star.
fn draw_islamic_divider(ui: &Ui, r: Rect, col: Color, end_col: Color) {
    let cy = r.cy();
    let cx = r.cx();
    let half_w = ((r.w - 38.0) / 2.0).max(0.0);
    if half_w > 4.0 {
        ui.p.fill_gradient(rect(r.x, cy - 0.6, half_w, 1.2), 0.6, &[(0.0, col.alpha(0.0)), (1.0, col.alpha(0.45))], true);
        ui.p.fill_gradient(rect(cx + 19.0, cy - 0.6, half_w, 1.2), 0.6, &[(0.0, end_col.alpha(0.45)), (1.0, end_col.alpha(0.0))], true);
    }
    ui.p.circle(cx - 13.0, cy, 1.6, col.alpha(0.55));
    ui.p.circle(cx + 13.0, cy, 1.6, end_col.alpha(0.55));
    draw_rub_el_hizb(ui, cx, cy, 5.2, col.alpha(0.68));
}

/// Subtle pointed Mihrab-inspired geometric crown motif at the top center of a card.
fn draw_mihrab_crown(ui: &Ui, card: Rect, col: Color) {
    let cx = card.cx();
    let y = card.y + 1.0;
    let arch = vec![(cx - 46.0, y), (cx - 20.0, y + 6.0), (cx, y + 13.0), (cx + 20.0, y + 6.0), (cx + 46.0, y)];
    ui.p.contours(&[arch], rect(0.0, 0.0, 1.0, 1.0), col);
    draw_rub_el_hizb(ui, cx, y + 6.0, 4.2, col.alpha((col.a * 1.8).min(0.65)));
}

/// Delicate geometric corner filigree dots & stars inside cards.
fn draw_card_filigree(ui: &Ui, card: Rect, col: Color) {
    for (x, y) in [(card.x + 11.0, card.y + 11.0), (card.right() - 11.0, card.y + 11.0)] {
        draw_rub_el_hizb(ui, x, y, 3.6, col);
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full = ui.p.area();
    let pat = (st.cfg.islamic.pattern_opacity / 100.0).clamp(0.0, 1.0);
    // Theme-matched centered Islamic geometric pattern across the Prayer & Athkar backdrop.
    if c.edge.is_none() && pat > 0.0 && matches!(st.islamic_tab, IslamicTab::Prayer | IslamicTab::Athkar) {
        draw_islamic_pattern(ui.p, full, c.accent, c.accent_end, if c.dark { pat } else { (pat * 1.08).min(1.0) });
    }
    let mut a = full.inset(18.0, 16.0);

    // Header: Title + Hijri date + City + Settings/Close buttons.
    let mut head = a.cut_top(46.0);
    let close_r = head.cut_right(32.0).center(30.0, 30.0);
    ui.icon_button(close_r, g::CLOSE, tr("Close"), Act::Close);
    head.cut_right(4.0);
    let cfg_r = head.cut_right(32.0).center(30.0, 30.0);
    ui.icon_button(cfg_r, g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Islamic)));
    head.cut_right(8.0);

    let today = Date::of(st.now);
    let hijri = st.hijri_date(today);
    let title = tr_h("Islamic Center", "المركز الإسلامي");
    ui.text(title, rect(head.x, head.y + 1.0, head.w, 22.0), 16.5, 700, c.text);
    let sub = format!("{} · {} · {}", hijri.format(), st.long_date(today), st.islamic_city());
    ui.text(&sub, rect(head.x, head.y + 24.0, head.w, 18.0), 11.5, 400, c.dim);

    a.cut_top(10.0);

    // 4-tab switcher: Prayer | Athkar | Ramadan | Qibla
    let cur = st.islamic_tab;
    let tabs = [
        (tr_h("Prayer", "الصلاة").to_string(), cur == IslamicTab::Prayer, Act::IslamicTab(IslamicTab::Prayer)),
        (tr_h("Athkar", "الأذكار").to_string(), cur == IslamicTab::Athkar, Act::IslamicTab(IslamicTab::Athkar)),
        (tr_h("Ramadan", "رمضان").to_string(), cur == IslamicTab::Ramadan, Act::IslamicTab(IslamicTab::Ramadan)),
        (tr_h("Qibla", "القبلة").to_string(), cur == IslamicTab::Qibla, Act::IslamicTab(IslamicTab::Qibla)),
    ];
    ui.segments(a.cut_top(36.0), &tabs);
    a.cut_top(12.0);

    let h = content_height(ui, a.w);
    ui.out.body = Some((a, h + 10.0));
}

pub fn body(ui: &mut Ui) {
    let a = ui.p.area();
    match ui.st.islamic_tab {
        IslamicTab::Prayer => draw_prayer(ui, a, false),
        IslamicTab::Athkar => draw_athkar(ui, a, false),
        IslamicTab::Ramadan => draw_ramadan(ui, a, false),
        IslamicTab::Qibla => draw_qibla(ui, a, false),
    };
}

fn content_height(ui: &mut Ui, w: f32) -> f32 {
    let box_a = rect(0.0, 0.0, w, 1e5);
    let left = match ui.st.islamic_tab {
        IslamicTab::Prayer => draw_prayer(ui, box_a, true),
        IslamicTab::Athkar => draw_athkar(ui, box_a, true),
        IslamicTab::Ramadan => draw_ramadan(ui, box_a, true),
        IslamicTab::Qibla => draw_qibla(ui, box_a, true),
    };
    1e5 - left
}

// ---------------------------------------------------------------------------
// Tab 1: Prayer Times (Daily + 7-Day Weekly + Next Prayer Countdown)
// ---------------------------------------------------------------------------
fn draw_prayer(ui: &mut Ui, mut a: Rect, dry: bool) -> f32 {
    let (st, c) = (ui.st, ui.c);
    let today = Date::of(st.now);
    let (today_s, tomorrow_s) = st.prayer_schedules(today);
    let ps = prayer::status(st.now, today_s, tomorrow_s);
    let h24 = st.h24();

    // Hero card: 1-hour post-Adhan count-up timer, or after-Isha today lock (until 00:00), or next-prayer countdown.
    let hero = a.cut_top(102.0);
    if !dry {
        let in_post_adhan = ps.since_adhan.is_some();
        if c.edge.is_none() {
            let (s0, s1, rim) = if in_post_adhan { (c.good.alpha(0.24), c.accent.alpha(0.20), c.good.alpha(0.45)) } else { (c.accent.alpha(0.24), c.accent_end.alpha(0.22), c.accent.alpha(0.35)) };
            ui.p.fill(hero, 18.0, c.solid.alpha(if c.dark { 0.68 } else { 0.72 }));
            ui.p.fill_gradient(hero, 18.0, &[(0.0, s0), (1.0, s1)], true);
            let (p1, p2) = if in_post_adhan { (c.good, c.accent) } else { (c.accent, c.accent_end) };
            let pat = (st.cfg.islamic.pattern_opacity / 100.0).clamp(0.0, 1.0);
            if pat > 0.0 {
                draw_islamic_pattern(ui.p, hero.inset(2.0, 2.0), p1, p2, if c.dark { (pat * 1.06).min(1.0) } else { (pat * 1.12).min(1.0) });
            }
            ui.p.stroke(hero, 18.0, 1.0, rim);
            // Islamic geometric ornamentation: Mihrab crown + star halo behind countdown ring.
            draw_mihrab_crown(ui, hero, if in_post_adhan { c.good.alpha(0.22) } else { c.accent.alpha(0.20) });
            draw_islamic_rosette(ui, hero.right() - 50.0, hero.cy(), 34.0, c.accent.alpha(0.07), c.accent_end.alpha(0.09));
        } else {
            ui.card(hero);
        }
        let mut inner = hero.inset(16.0, 12.0);
        let ring_box = inner.cut_right(68.0);
        inner.cut_right(10.0);

        if let Some((adhan_p, adhan_min, elapsed)) = ps.since_adhan {
            let prog = (elapsed as f32 / prayer::POST_ADHAN_SECS as f32).clamp(0.0, 1.0);
            ui.p.ring(ring_box.cx(), ring_box.cy(), 26.0, 4.0, prog, c.good, c.track);
            ui.center(&prayer::format_elapsed(elapsed), ring_box, 12.0, 700, c.text);

            let lbl = format!("{} · {}", tr_h("Since Adhan", "منذ الأذان"), adhan_p.name());
            ui.text(&lbl, inner.cut_top(20.0), 12.5, 600, c.good);
            ui.text(&prayer::format_elapsed_clock(elapsed), inner.cut_top(34.0), 26.0, 700, c.text);
            let meta = if ps.after_isha_today {
                format!("{} {} · {}", tr_h("Adhan", "الأذان"), prayer::format_time(adhan_min, h24), tr_h("Resets at 00:00", "تتجدد عند ١٢:٠٠ ص"))
            } else {
                format!("{} {} · {} {} {}", tr_h("Adhan", "الأذان"), prayer::format_time(adhan_min, h24), tr_h("Next", "التالية"), ps.next.name(), prayer::format_time(ps.next_minute, h24))
            };
            ui.text(&meta, inner.cut_top(20.0), 11.5, 400, c.dim);
        } else if ps.after_isha_today {
            // Stay on today's schedule until 12:00 midnight (do not flip the page to tomorrow's Fajr early).
            let to_midnight = 86_400 - st.now.rem_euclid(86_400);
            ui.p.ring(ring_box.cx(), ring_box.cy(), 26.0, 4.0, 1.0, c.good, c.track);
            ui.center(&prayer::format_countdown(to_midnight), ring_box, 11.0, 700, c.text);

            let lbl = format!("{} · {}", tr_h("Today Complete", "انتهت صلوات اليوم"), Prayer::Isha.name());
            ui.text(&lbl, inner.cut_top(20.0), 12.5, 600, c.good);
            ui.text(&prayer::format_time(today_s.isha, h24), inner.cut_top(34.0), 26.0, 700, c.text);
            let meta = format!("{} · {} {}", tr_h("Next day at 00:00", "اليوم التالي ١٢:٠٠ ص"), st.cfg.islamic.method.short_label(), st.cfg.islamic.asr.label());
            ui.text(&meta, inner.cut_top(20.0), 11.5, 400, c.dim);
        } else {
            let prog = ps.progress_milli as f32 / 1000.0;
            ui.p.ring(ring_box.cx(), ring_box.cy(), 26.0, 4.0, prog, c.accent, c.track);
            ui.center(&prayer::format_countdown(ps.remaining_secs), ring_box, 11.5, 700, c.text);

            let next_lbl = format!("{} · {}", tr_h("Next Prayer", "الصلاة القادمة"), ps.next.name());
            ui.text(&next_lbl, inner.cut_top(20.0), 12.5, 600, c.accent);
            ui.text(&prayer::format_time(ps.next_minute, h24), inner.cut_top(34.0), 26.0, 700, c.text);
            let meta = format!("{} · {}", st.cfg.islamic.method.short_label(), st.cfg.islamic.asr.label());
            ui.text(&meta, inner.cut_top(20.0), 11.5, 400, c.dim);
        }
    }

    let div_r = a.cut_top(14.0);
    if !dry && c.edge.is_none() {
        draw_islamic_divider(ui, div_r, c.accent, c.accent_end);
    }

    // Daily / Weekly toggle row
    let mut bar = a.cut_top(30.0);
    if !dry {
        let cur_lbl = format!("{}: {}", tr_h("Current", "الحالية"), ps.current.name());
        ui.text(&cur_lbl, rect(bar.x + 2.0, bar.y, bar.w - 148.0, bar.h), 12.5, 600, c.dim);
        let seg_r = bar.cut_right(144.0);
        ui.segments(seg_r, &[(tr_h("Daily", "اليوم").into(), !st.islamic_week, Act::IslamicWeek(false)), (tr_h("7 Days", "أسبوع").into(), st.islamic_week, Act::IslamicWeek(true))]);
    }
    a.cut_top(8.0);

    if !st.islamic_week {
        // Daily 6-prayer schedule (stays locked to today's prayers until 12:00 midnight).
        for (p, mins) in today_s.entries() {
            let row = a.cut_top(42.0).inset(0.0, 2.5);
            if !dry {
                let active_adhan = ps.since_adhan.filter(|(ap, _, _)| *ap == p);
                // Do not highlight the next prayer during the 1-hour post-Adhan counter or after Isha before midnight.
                let is_next = active_adhan.is_none() && ps.since_adhan.is_none() && !ps.after_isha_today && p == ps.next;
                let is_current = p == ps.current || active_adhan.is_some();
                if c.edge.is_none() {
                    ui.p.fill(row, 12.0, c.solid.alpha(if c.dark { 0.70 } else { 0.80 }));
                }
                if active_adhan.is_some() && c.edge.is_none() {
                    ui.p.fill_gradient(row, 12.0, &[(0.0, c.good.alpha(0.22)), (1.0, c.accent.alpha(0.14))], true);
                    ui.p.stroke(row, 12.0, 1.0, c.good.alpha(0.50));
                } else if is_next && c.edge.is_none() {
                    ui.p.fill_gradient(row, 12.0, &[(0.0, c.accent.alpha(0.20)), (1.0, c.accent_end.alpha(0.14))], true);
                    ui.p.stroke(row, 12.0, 1.0, c.accent.alpha(0.45));
                } else if ps.after_isha_today && p == Prayer::Isha && c.edge.is_none() {
                    ui.p.fill_gradient(row, 12.0, &[(0.0, c.good.alpha(0.16)), (1.0, c.accent_end.alpha(0.10))], true);
                    ui.p.stroke(row, 12.0, 1.0, c.good.alpha(0.35));
                } else {
                    ui.plate(row, 12.0, c.card);
                }
                let mut q = row.inset(14.0, 0.0);
                let dot_col = if active_adhan.is_some() || is_current {
                    c.good
                } else if is_next {
                    c.accent
                } else {
                    c.faint
                };
                let dot = q.cut_left(14.0);
                if (active_adhan.is_some() || is_next) && c.edge.is_none() {
                    draw_rub_el_hizb(ui, dot.cx(), dot.cy(), 5.5, dot_col);
                    ui.p.circle(dot.cx(), dot.cy(), 1.8, Color::WHITE);
                } else {
                    ui.p.circle(dot.cx(), dot.cy(), 3.2, dot_col);
                }
                q.cut_left(10.0);
                let bold = active_adhan.is_some() || is_next || (ps.after_isha_today && p == Prayer::Isha);
                ui.text(p.name(), rect(q.x, q.y, q.w - 130.0, q.h), 13.5, if bold { 700 } else { 500 }, c.text);
                if let Some((_, _, elapsed)) = active_adhan {
                    ui.right(&format!("{}  {}", prayer::format_elapsed(elapsed), prayer::format_time(mins, h24)), q, 13.0, 700, c.good);
                } else if is_next {
                    let badge = tr_h("Next", "التالية");
                    ui.right(&format!("{badge}  {}", prayer::format_time(mins, h24)), q, 13.0, 700, c.accent);
                } else {
                    ui.right(&prayer::format_time(mins, h24), q, 13.0, if bold { 700 } else { 500 }, if is_current { c.good } else { c.text });
                }
            }
        }

        a.cut_top(8.0);
        // Footer card: Imsak + Last Third of Night (Qiyam)
        let foot = a.cut_top(48.0);
        if !dry {
            ui.plate(foot, 12.0, c.well);
            let q = foot.inset(14.0, 6.0);
            let half = q.w / 2.0;
            ui.text(tr_h("Imsak", "الإمساك"), rect(q.x, q.y, half, 16.0), 11.0, 600, c.dim);
            ui.text(&prayer::format_time(today_s.imsak(), h24), rect(q.x, q.y + 17.0, half, 18.0), 13.0, 600, c.text);
            ui.right(tr_h("Last Third (Qiyam)", "الثلث الأخير"), rect(q.x + half, q.y, half, 16.0), 11.0, 600, c.dim);
            ui.right(&prayer::format_time(today_s.last_third_of_night(), h24), rect(q.x + half, q.y + 17.0, half, 18.0), 13.0, 600, c.text);
        }
    } else {
        // 7-day weekly schedule table
        let params = st.prayer_params(today);
        let week = prayer::week_schedule(today, &params);
        let hdr = a.cut_top(24.0);
        if !dry {
            let cols = [tr_h("Day", "اليوم"), Prayer::Fajr.name(), Prayer::Dhuhr.name(), Prayer::Asr.name(), Prayer::Maghrib.name(), Prayer::Isha.name()];
            let cw = hdr.w / 6.0;
            for (i, label) in cols.iter().enumerate() {
                ui.center(label, rect(hdr.x + i as f32 * cw, hdr.y, cw, hdr.h), 11.0, 600, c.dim);
            }
        }
        for (idx, ds) in week.iter().enumerate() {
            let row = a.cut_top(38.0).inset(0.0, 2.0);
            if !dry {
                ui.plate(row, 10.0, if idx == 0 { c.raised } else { c.card });
                let cw = row.w / 6.0;
                let day_lbl = format!("{} {}", harmony_core::i18n::weekday_short(ds.date.weekday()), ds.date.d);
                ui.center(&day_lbl, rect(row.x, row.y, cw, row.h), 11.5, if idx == 0 { 700 } else { 500 }, if idx == 0 { c.accent } else { c.text });
                for (ci, p) in Prayer::OBLIGATORY.iter().enumerate() {
                    let t = prayer::format_time(ds.at(*p), true);
                    ui.center(&t, rect(row.x + (ci + 1) as f32 * cw, row.y, cw, row.h), 11.5, 400, c.text);
                }
            }
        }
    }

    a.h
}

// ---------------------------------------------------------------------------
// Tab 2: Interactive Athkar (6 Categories + Favorites + Repeat Counters)
// ---------------------------------------------------------------------------
fn draw_athkar(ui: &mut Ui, mut a: Rect, dry: bool) -> f32 {
    let (st, c) = (ui.st, ui.c);
    let cat = st.athkar_cat;
    let fav_only = st.athkar_fav_only;

    // Two compact rows of category pills (3 per row) + Favorites button
    let cats = AthkarCategory::ALL;
    for chunk in cats.chunks(3) {
        let mut row = a.cut_top(32.0);
        if !dry {
            let w = (row.w - 8.0) / 3.0;
            for (i, &item) in chunk.iter().enumerate() {
                let r = row.cut_left(w);
                if i < 2 {
                    row.cut_left(4.0);
                }
                let on = !fav_only && item == cat;
                ui.button(r, None, item.label(), if on { Kind::Primary } else { Kind::Normal }, Act::AthkarCategory(item));
            }
        }
        a.cut_top(4.0);
    }

    // Progress summary & Favorites filter row
    let (done, total) = st.islamic_data.athkar.category_progress(cat);
    let mut top = a.cut_top(34.0);
    if !dry {
        let fav_lbl = if fav_only { tr_h("★ Favorites", "★ المفضلة") } else { tr_h("☆ Favorites", "☆ المفضلة") };
        let fav_r = top.cut_right(104.0);
        ui.button(fav_r, None, fav_lbl, if fav_only { Kind::Primary } else { Kind::Normal }, Act::AthkarFavorites);
        top.cut_right(6.0);
        let bell_r = top.cut_right(32.0).center(30.0, 30.0);
        ui.icon_button(bell_r, g::BELL, tr_h("Show Athkar notification", "عرض إشعار الأذكار"), Act::ShowAthkarNote);
        top.cut_right(8.0);

        let prog_lbl = if fav_only { tr_h("Saved Favorites", "الأذكار المفضلة").to_string() } else { format!("{} · {done}/{total}", cat.full_label()) };
        ui.text(&prog_lbl, rect(top.x, top.y, top.w, 18.0), 12.5, 600, c.text);
        // Thin progress bar
        let bar_r = rect(top.x, top.y + 22.0, top.w, 6.0);
        ui.plate(bar_r, 3.0, c.track);
        let pct = if total > 0 { done as f32 / total as f32 } else { 0.0 };
        if pct > 0.0 {
            let fill = rect(bar_r.x, bar_r.y, (bar_r.w * pct).max(6.0), bar_r.h);
            if c.edge.is_none() {
                ui.p.fill_gradient(fill, 3.0, &[(0.0, c.accent), (1.0, c.accent_end)], true);
            } else {
                ui.p.fill(fill, 3.0, c.accent);
            }
        }
    }
    a.cut_top(8.0);

    let entries: Vec<&'static athkar::Thikr> = if fav_only { athkar::ATHKAR.iter().filter(|t| st.islamic_data.athkar.is_favorite(t.id)).collect() } else { athkar::by_category(cat) };

    if entries.is_empty() {
        let r = a.cut_top(86.0);
        if !dry {
            ui.empty(r, g::STAR, tr_h("No favorite Athkar yet", "لا توجد أذكار مفضلة بعد"), tr_h("Tap ☆ on any card to save it here", "اضغط ☆ على أي ذكر لحفظه هنا"));
        }
        return a.h;
    }

    let show_en = !st.rtl;
    for t in entries {
        let count = st.islamic_data.athkar.count(t.id);
        let completed = count >= t.target;
        let fav = st.islamic_data.athkar.is_favorite(t.id);
        let card_w = a.w - 28.0;
        let ar_h = ui.p.shared().measure(t.arabic, 15.5, 600, Some(card_w)).1.ceil();
        let tr_h_px = if show_en { ui.p.shared().measure(t.transliteration, 11.5, 400, Some(card_w)).1.ceil() + 4.0 } else { 0.0 };
        let en_h = if show_en { ui.p.shared().measure(t.translation, 12.0, 400, Some(card_w)).1.ceil() + 4.0 } else { 0.0 };
        let total_h = 14.0 + ar_h + 14.0 + tr_h_px + en_h + 18.0 + 38.0 + 14.0;

        let card = a.cut_top(total_h).inset(0.0, 4.0);
        if !dry {
            // High-opacity frosted plate behind Athkar text so Arabic & English read effortlessly over the pattern.
            if c.edge.is_none() {
                ui.p.fill(card, 14.0, c.solid.alpha(if c.dark { 0.74 } else { 0.82 }));
            }
            ui.plate(card, 14.0, if completed { c.well } else { c.card });
            if c.edge.is_none() {
                // Large-scale subtle Islamic geometric Girih lattice + corner filigree on each Athkar card.
                let (p1, p2) = if completed { (c.good, c.accent) } else { (c.accent, c.accent_end) };
                let pat = (st.cfg.islamic.pattern_opacity / 100.0).clamp(0.0, 1.0);
                if pat > 0.0 {
                    draw_islamic_pattern(ui.p, card.inset(2.0, 2.0), p1, p2, if c.dark { (pat * 0.85).min(1.0) } else { (pat * 0.94).min(1.0) });
                }
                draw_card_filigree(ui, card, if completed { c.good.alpha(0.32) } else { c.accent.alpha(0.26) });
                if completed {
                    ui.p.stroke(card, 14.0, 1.0, c.good.alpha(0.45));
                } else {
                    ui.p.stroke(card, 14.0, 0.8, c.line);
                }
            }
            let mut q = card.inset(14.0, 11.0);
            // Arabic text (right-aligned in LTR UI, leading/right in RTL UI)
            let ar_rect = q.cut_top(ar_h + 2.0);
            ui.p.text(t.arabic, ar_rect, TextStyle { size: 15.5, weight: 600, align: if ui.p.mirrored() { Align::Left } else { Align::Right }, color: c.text, wrap: true });
            let sep_r = q.cut_top(14.0);
            if c.edge.is_none() {
                draw_islamic_divider(ui, sep_r, c.accent, c.accent_end);
            }
            if show_en {
                let tr_rect = q.cut_top(tr_h_px);
                ui.para(t.transliteration, tr_rect, 11.5, c.accent);
                let en_rect = q.cut_top(en_h);
                ui.para(t.translation, en_rect, 12.0, c.dim);
            }
            // Authentic source reference
            ui.text(t.reference(), q.cut_top(18.0), 11.0, 400, c.faint);
            q.cut_top(6.0);

            // Action footer: Tap-to-count pill + Reset + Favorite star
            let mut foot = q.cut_top(32.0);
            let fav_btn = foot.cut_right(34.0);
            ui.button(fav_btn, None, if fav { "★" } else { "☆" }, if fav { Kind::Primary } else { Kind::Quiet }, Act::ThikrFav(t.id));
            foot.cut_right(6.0);
            if count > 0 {
                let rst = foot.cut_right(34.0);
                ui.icon_button(rst, g::REFRESH, tr_h("Reset", "إعادة"), Act::ThikrReset(t.id));
                foot.cut_right(6.0);
            }
            let btn_lbl = if completed { format!("✓ {count} / {}", t.target) } else { format!("{} · {count} / {}", tr_h("Count", "تسبيح"), t.target) };
            ui.button(foot, None, &btn_lbl, if completed { Kind::Normal } else { Kind::Primary }, Act::ThikrTap(t.id, t.target));
        }
    }

    a.h
}

// ---------------------------------------------------------------------------
// Tab 3: Ramadan Center (Iftar/Suhoor/Eid + Quran Tracker + Goals + Theme)
// ---------------------------------------------------------------------------
fn draw_ramadan(ui: &mut Ui, mut a: Rect, dry: bool) -> f32 {
    let (st, c) = (ui.st, ui.c);
    let today = Date::of(st.now);
    let (t1, t2) = st.prayer_schedules(today);
    let snap = ramadan::snapshot_with_hijri(today, st.hijri_date(today), st.now, st.cfg.islamic.hijri_offset, t1, t2);
    let h24 = st.h24();

    // Hero Ramadan banner
    let hero = a.cut_top(108.0);
    if !dry {
        if c.edge.is_none() {
            ui.p.fill_gradient(hero, 18.0, &[(0.0, rgb(0x472a7a).alpha(0.55)), (1.0, rgb(0x9a671e).alpha(0.42))], true);
            ui.p.stroke(hero, 18.0, 1.0, rgb(0xf6c453).alpha(0.45));
        } else {
            ui.card(hero);
        }
        let mut q = hero.inset(16.0, 12.0);
        let headline = if snap.in_ramadan {
            format!("{} {}", tr_h("Ramadan Day", "رمضان اليوم"), snap.hijri.day)
        } else {
            format!("{} {}", snap.days_to_ramadan, tr_h("days until Ramadan", "يوماً حتى رمضان"))
        };
        ui.text(&headline, q.cut_top(26.0), 19.0, 700, c.text);
        let eid_line = format!("{} · {} {}", snap.hijri.format(), snap.days_to_eid, tr_h("days to Eid al-Fitr", "يوماً لعيد الفطر"));
        ui.text(&eid_line, q.cut_top(20.0), 12.0, 400, c.dim);
        q.cut_top(8.0);

        // Dual Iftar / Suhoor mini-cards inside hero
        let half = (q.w - 8.0) / 2.0;
        let left_r = q.cut_left(half);
        q.cut_left(8.0);
        let right_r = q;

        ui.plate(left_r, 10.0, c.well);
        ui.text(&format!("{} ({})", tr_h("Iftar", "الإفطار"), prayer::format_time(snap.maghrib_minute, h24)), rect(left_r.x + 8.0, left_r.y + 3.0, left_r.w - 16.0, 14.0), 10.5, 600, c.dim);
        ui.text(&prayer::format_countdown(snap.secs_to_iftar), rect(left_r.x + 8.0, left_r.y + 17.0, left_r.w - 16.0, 18.0), 13.0, 700, c.accent);

        ui.plate(right_r, 10.0, c.well);
        ui.text(
            &format!("{} ({})", tr_h("Suhoor / Imsak", "السحور / الإمساك"), prayer::format_time(snap.imsak_minute, h24)),
            rect(right_r.x + 8.0, right_r.y + 3.0, right_r.w - 16.0, 14.0),
            10.5,
            600,
            c.dim,
        );
        ui.text(&prayer::format_countdown(snap.secs_to_suhoor), rect(right_r.x + 8.0, right_r.y + 17.0, right_r.w - 16.0, 18.0), 13.0, 700, c.text);
    }
    a.cut_top(10.0);

    // Quran Reading Progress Card
    let qcard = a.cut_top(104.0);
    if !dry {
        ui.card(qcard);
        let mut q = qcard.inset(14.0, 12.0);
        let tracker = &st.islamic_data.ramadan;
        let pct_int = (tracker.quran_percent() * 100.0).round() as u32;
        ui.text(tr_h("Quran Reading Progress", "متابعة ختم القرآن الكريم"), q.cut_top(20.0), 13.5, 700, c.text);
        let sub = format!("{} {} / {} · {} {} ({pct_int}%)", tr_h("Page", "صفحة"), tracker.quran_page, ramadan::RamadanTracker::TOTAL_PAGES, tr_h("Juz", "الجزء"), tracker.current_juz());
        ui.text(&sub, q.cut_top(18.0), 12.0, 400, c.dim);
        q.cut_top(6.0);
        let bar_r = q.cut_top(7.0);
        ui.plate(bar_r, 3.5, c.track);
        if tracker.quran_page > 0 {
            let fill = rect(bar_r.x, bar_r.y, (bar_r.w * tracker.quran_percent()).max(7.0), bar_r.h);
            if c.edge.is_none() {
                ui.p.fill_gradient(fill, 3.5, &[(0.0, c.accent), (1.0, c.accent_end)], true);
            } else {
                ui.p.fill(fill, 3.5, c.accent);
            }
        }
        q.cut_top(8.0);
        let mut btns = q.cut_top(26.0);
        let bw = (btns.w - 18.0) / 4.0;
        for (i, &(label, delta)) in [("-1", -1i16), ("+1", 1), ("+5", 5), ("+20", 20)].iter().enumerate() {
            let br = btns.cut_left(bw);
            if i < 3 {
                btns.cut_left(6.0);
            }
            ui.button(br, None, label, if delta == 20 { Kind::Primary } else { Kind::Normal }, Act::QuranPages(delta));
        }
    }
    a.cut_top(8.0);

    // Ramadan Theme Toggle Row
    let theme_r = a.cut_top(48.0);
    if !dry {
        ui.card(theme_r);
        let q = theme_r.inset(14.0, 0.0);
        ui.text(tr_h("Ramadan Golden Theme", "سمة رمضان الذهبية"), rect(q.x, q.y, q.w - 56.0, q.h), 13.0, 600, c.text);
        ui.toggle(theme_r, 14.0, 14.0, st.cfg.islamic.ramadan_theme, tr_h("Ramadan Golden Theme", "سمة رمضان الذهبية"), Act::Set(Rc::new(|cfg| cfg.islamic.ramadan_theme ^= true)));
    }
    a.cut_top(10.0);

    // Daily Ramadan Goals Checklist
    let hdr = a.cut_top(22.0);
    if !dry {
        ui.text(tr_h("Daily Ramadan Goals", "أهداف رمضان اليومية"), hdr, 12.5, 600, c.dim);
    }
    a.cut_top(4.0);
    for &(id, en, ar) in RAMADAN_GOALS {
        let row = a.cut_top(38.0).inset(0.0, 2.0);
        if !dry {
            let done = st.islamic_data.ramadan.goal_done(id);
            ui.plate(row, 11.0, if done { c.well } else { c.card });
            let mut q = row.inset(12.0, 0.0);
            let chk = q.cut_left(20.0);
            if done {
                ui.p.circle(chk.cx(), chk.cy(), 8.5, c.good);
                ui.p.icon(g::CHECK, chk, 10.0, Color::WHITE);
            } else {
                ui.p.ring(chk.cx(), chk.cy(), 8.0, 1.5, 1.0, c.faint, c.faint);
            }
            q.cut_left(10.0);
            let label = tr_h(en, ar);
            ui.text(label, q, 13.0, if done { 500 } else { 400 }, if done { c.dim } else { c.text });
            ui.spot(row, label, 11.0, Act::RamadanGoal(id)).role = Role::Toggle(done);
        }
    }

    a.h
}

// ---------------------------------------------------------------------------
// Tab 4: Qibla Compass Dial (True Bearing + Distance + Explicit Source)
// ---------------------------------------------------------------------------
fn draw_qibla(ui: &mut Ui, mut a: Rect, dry: bool) -> f32 {
    let (st, c) = (ui.st, ui.c);
    let (lat, lon) = st.islamic_coords();
    let info = qibla::calculate(lat, lon);

    // Compass visual card
    let dial_card = a.cut_top(260.0);
    if !dry {
        ui.card(dial_card);
        let cx = dial_card.cx();
        let cy = dial_card.cy() - 4.0;
        let r_outer = 96.0;
        let r_inner = 78.0;

        // Outer compass rings
        ui.p.ring(cx, cy, r_outer, 2.0, 1.0, c.line, c.line);
        ui.p.ring(cx, cy, r_inner, 1.2, 1.0, c.track, c.track);

        // Cardinal labels (N, E, S, W) — fixed geometry regardless of RTL mirroring
        let cardinals = [(tr_h("N", "ش"), 0.0_f32, c.bad), (tr_h("E", "شر"), 90.0_f32, c.dim), (tr_h("S", "ج"), 180.0_f32, c.dim), (tr_h("W", "غ"), 270.0_f32, c.dim)];
        for (lbl, deg, col) in cardinals {
            let rad = (deg - 90.0).to_radians();
            let lx = cx + (r_outer + 15.0) * rad.cos();
            let ly = cy + (r_outer + 15.0) * rad.sin();
            ui.center(lbl, rect(lx - 14.0, ly - 10.0, 28.0, 20.0), 11.5, 700, col);
        }

        // Bearing arc from True North clockwise to Qibla
        let frac = (info.bearing_deg as f32 / 360.0).clamp(0.0, 1.0);
        ui.p.arc(cx, cy, r_outer, 3.5, 0.0, frac, c.accent);

        // Qibla pointer triangle (pointing toward Kaaba bearing clockwise from top)
        let theta = (info.bearing_deg as f32 - 90.0).to_radians();
        let perp = theta + std::f32::consts::FRAC_PI_2;
        let tip = (cx + (r_inner - 6.0) * theta.cos(), cy + (r_inner - 6.0) * theta.sin());
        let base_l = (cx + 11.0 * perp.cos(), cy + 11.0 * perp.sin());
        let base_r = (cx - 11.0 * perp.cos(), cy - 11.0 * perp.sin());
        let tail = (cx - 22.0 * theta.cos(), cy - 22.0 * theta.sin());

        ui.p.contours(&[vec![tip, base_l, base_r]], rect(0.0, 0.0, 1.0, 1.0), if c.edge.is_none() { HARMONY_CYAN } else { c.accent });
        ui.p.contours(&[vec![tail, base_l, base_r]], rect(0.0, 0.0, 1.0, 1.0), if c.edge.is_none() { HARMONY_PURPLE.alpha(0.65) } else { c.dim });
        ui.p.circle(cx, cy, 6.0, c.text);

        // Kaaba marker dot on outer rim at exact bearing
        let kx = cx + r_outer * theta.cos();
        let ky = cy + r_outer * theta.sin();
        ui.p.circle(kx, ky, 6.5, c.accent);
        ui.p.circle(kx, ky, 3.0, Color::WHITE);
    }
    a.cut_top(10.0);

    // Bearing & Distance metrics card
    let stats_r = a.cut_top(74.0);
    if !dry {
        ui.card(stats_r);
        let q = stats_r.inset(16.0, 12.0);
        let half = q.w / 2.0;
        ui.text(tr_h("Qibla Bearing", "زاوية القبلة"), rect(q.x, q.y, half, 18.0), 11.5, 600, c.dim);
        ui.text(&format!("{:.1}° {}", info.bearing_deg, info.cardinal()), rect(q.x, q.y + 20.0, half, 28.0), 20.0, 700, c.accent);
        ui.right(tr_h("Distance to Makkah", "المسافة إلى مكة"), rect(q.x + half, q.y, half, 18.0), 11.5, 600, c.dim);
        ui.right(&format!("{:.0} {}", info.distance_km, tr_h("km", "كم")), rect(q.x + half, q.y + 20.0, half, 28.0), 20.0, 700, c.text);
    }
    a.cut_top(10.0);

    // Honest Location & Sensor Source Card
    let note_r = a.cut_top(70.0);
    if !dry {
        ui.plate(note_r, 14.0, c.well);
        let mut q = note_r.inset(14.0, 10.0);
        let loc_line = format!("{} ({:.3}°, {:.3}°)", st.islamic_city(), lat, lon);
        ui.text(&loc_line, q.cut_top(20.0), 12.5, 600, c.text);
        ui.para(info.source.label(), q, 11.5, c.dim);
    }

    a.h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::Easel;

    #[test]
    fn all_four_islamic_tabs_draw_and_expose_interactive_controls() {
        let easel = Easel::new();
        let look = harmony_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(harmony_core::config::Config::default(), look);
        let ctx = Ctx { apps: 6, monitor: 1, w: 1920.0, h: 1080.0 };
        for tab in [IslamicTab::Prayer, IslamicTab::Athkar, IslamicTab::Ramadan, IslamicTab::Qibla] {
            st.islamic_tab = tab;
            let sz = size(&st, ctx);
            let out = easel.draw(&st, ctx, sz, draw);
            assert!(out.body.is_some(), "{tab:?} must expose scrollable body");
            let (_, body_h) = out.body.unwrap();
            assert!(body_h > 100.0, "{tab:?} body height too small: {body_h}");
            let body_out = easel.draw(&st, ctx, (sz.0 - 36.0, body_h), body);
            if matches!(tab, IslamicTab::Prayer | IslamicTab::Athkar | IslamicTab::Ramadan) {
                assert!(!body_out.spots.is_empty(), "{tab:?} must have clickable controls");
            }
        }
    }

    #[test]
    fn every_athkar_card_emits_counter_spot_even_when_scrolled_tile_only_sees_bottom() {
        let easel = Easel::new();
        let look = harmony_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(harmony_core::config::Config::default(), look);
        st.islamic_tab = IslamicTab::Athkar;
        st.athkar_cat = AthkarCategory::Evening;
        let ctx = Ctx { apps: 6, monitor: 1, w: 1920.0, h: 1080.0 };
        let sz = size(&st, ctx);
        let out = easel.draw(&st, ctx, sz, draw);
        let (area, total) = out.body.unwrap();
        // Paint only a lower strip (as `Body::paint` does for strip 1) and verify card #1 still registers its tap spot.
        let lower_out = easel.draw(&st, ctx, (area.w, 400.0), |ui| {
            ui.p.inner(rect(0.0, -512.0, area.w, total), |p| {
                let mut inner = Ui::new(p, ui.st, ui.ctx);
                body(&mut inner);
                ui.out = inner.done();
            });
        });
        let taps: Vec<&str> = lower_out
            .spots
            .iter()
            .filter_map(|s| match s.act {
                Act::ThikrTap(id, _) => Some(id),
                _ => None,
            })
            .collect();
        let expected: Vec<&str> = athkar::by_category(AthkarCategory::Evening).into_iter().map(|t| t.id).collect();
        assert_eq!(taps, expected, "every Athkar card must keep its counter spot across scroll strips");
    }
}
