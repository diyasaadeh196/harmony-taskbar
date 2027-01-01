//! A notification on a card of its own, in a corner of the screen.
use crate::state::*;
use crate::ui::*;
use harmony_compose::painter::Shared;
use harmony_compose::{Align, TextStyle};
use harmony_core::color::Color;
use harmony_core::i18n::{pair, tr, tr_h};
use harmony_core::{rect, Rect};

const W: f32 = 360.0;
const ATHKAR_W: f32 = 396.0;
/// Where the words begin, and how wide they may be.
const X: f32 = 66.0;
const WORDS: f32 = W - X - 18.0;
const TOP: f32 = 54.0;
/// Four lines.
const MOST: f32 = 68.0;

/// What it says, and where a click on it leads.
pub fn whole(t: &Toast) -> (String, Act) {
    let act = match &t.to {
        To::Sender | To::Flash | To::Timer(_) | To::Event(_) => Act::NoteOpen(t.note.id),
        To::Thread(id) => Act::Agent(id.clone()),
        To::File(p) if harmony_core::downloads::starts_something(p) => Act::Reveal(p.clone()),
        To::File(p) => Act::Url(p.clone()),
        To::Update => Act::Open(What::Update),
        To::Athkar(cat) => Act::OpenAthkar(*cat),
    };
    (pair(t.note.whole_sender(), format!("{}. {}", t.note.title, t.note.body)), act)
}
/// A right click on it leads to a menu about whoever sent it, if that is not us.
pub fn about(st: &State, n: &harmony_platform::notify::Note, flash: bool) -> Option<Act> {
    (!n.aumid.is_empty()).then(|| Act::Open(What::Menu(Menu::Sender(st.sender(n), flash))))
}
/// What else can be done about it: the words on the button, what they mean, and how wide it is.
pub fn extra(sh: &Shared, t: &Toast) -> Option<(String, &'static str, Act, f32)> {
    let (label, name, act) = match &t.to {
        To::Timer(_) => (format!("+5 {}", tr("min")), tr("Five more minutes"), Act::Snooze),
        To::Event(Some(link)) => (tr("Join").into(), tr("Join"), Act::Join(link.clone())),
        To::Athkar(cat) => (tr_h("Open Athkar", "فتح الأذكار").into(), tr_h("Open Athkar", "فتح الأذكار"), Act::OpenAthkar(*cat)),
        _ => return None,
    };
    let w = sh.measure(&label, 13.0, 600, None).0.ceil() + 24.0;
    Some((label, name, act, w))
}
/// Who it is from, or the file or the colour it is about.
pub fn face(ui: &mut Ui, t: &Toast, r: Rect) {
    let n = &t.note;
    if matches!(t.to, To::Athkar(_)) {
        if ui.c.edge.is_none() {
            ui.p.fill_gradient(r, r.h / 2.0, &[(0.0, ui.c.accent.alpha(0.24)), (1.0, ui.c.accent_end.alpha(0.24))], true);
        }
        ui.p.icon(g::MOON, r, 18.0, ui.c.accent);
        return;
    }
    if let To::File(p) = &t.to {
        return ui.picture(&IconRef::File(p.clone()), r.center(32.0, 32.0));
    }
    match Color::parse(&n.body) {
        _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
        Some(picked) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
        None if n.app == harmony_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
        None => ui.p.icon(g::BELL, r, 20.0, ui.c.dim),
    }
}

pub fn size(st: &State, sh: &Shared) -> (f32, f32) {
    if let Some(t) = st.toast.as_ref().filter(|t| matches!(t.to, To::Athkar(_))) {
        let text_w = ATHKAR_W - 36.0;
        let ar_h = sh.measure(&t.note.title, 15.0, 600, Some(text_w)).1.min(120.0).ceil();
        let body_h = if t.note.body.is_empty() { 0.0 } else { sh.measure(&t.note.body, 11.5, 400, Some(text_w)).1.min(96.0).ceil() + 8.0 };
        // Top inset (12) + head (26) + gap (6) + ar_h + ar_pad (4) + body_h + gap (6) + foot (28) + bottom inset (12)
        return (ATHKAR_W, 94.0 + ar_h + body_h);
    }
    let body = st.toast.as_ref().map_or("", |t| &t.note.body);
    let h = if body.is_empty() { 0.0 } else { sh.measure(body, 12.5, 400, Some(WORDS)).1.min(MOST).ceil() + 1.0 };
    (W, TOP + h + 14.0)
}

pub fn draw(ui: &mut Ui) {
    let (st, c, a) = (ui.st, ui.c, ui.p.area());
    let Some(t) = &st.toast else { return };
    if let To::Athkar(cat) = t.to {
        return draw_athkar_card(ui, t, cat);
    }
    let n = &t.note;
    let (label, act) = whole(t);
    let s = ui.spot(a, &label, super::radius(st, &What::Note, (a.w, a.h)), act);
    s.take = super::bar::offered(st);
    s.alt = about(st, n, t.to == To::Flash).unwrap_or(Act::None);
    face(ui, t, rect(16.0, 16.0, 36.0, 36.0));
    ui.text(&n.app, rect(X, 13.0, WORDS - 58.0, 17.0), 11.5, 400, c.faint);
    ui.headline(if n.title.is_empty() { &n.app } else { &n.title }, n.source.as_deref(), rect(X, 31.0, WORDS, 20.0), 13.5);
    ui.p.text(&n.body, rect(X, TOP, WORDS, a.h - TOP - 14.0), TextStyle { size: 12.5, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    if let Some((label, name, act, w)) = extra(ui.p.shared(), t) {
        ui.button(rect(a.w - w - 14.0, a.h - 42.0, w, 28.0), None, &label, Kind::Normal, act).label = name.into();
    }
    ui.icon_button(rect(a.w - 38.0, 8.0, 28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
    if let To::File(p) = &t.to {
        ui.icon_button(rect(a.w - 68.0, 8.0, 28.0, 28.0), g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()));
    }
}

/// Dedicated frosted-glass Athkar notification card positioned at the top-right of the screen.
fn draw_athkar_card(ui: &mut Ui, t: &Toast, cat: harmony_core::athkar::AthkarCategory) {
    let (st, c, a) = (ui.st, ui.c, ui.p.area());
    let n = &t.note;
    let (label, act) = whole(t);
    ui.spot(a, &label, super::radius(st, &What::Note, (a.w, a.h)), act);

    // High-opacity frosted backing + centered theme-matched Islamic geometric pattern for effortless reading.
    if c.edge.is_none() {
        ui.p.fill(a, super::radius(st, &What::Note, (a.w, a.h)), c.solid.alpha(if c.dark { 0.80 } else { 0.86 }));
        let pat = (st.cfg.islamic.pattern_opacity / 100.0).clamp(0.0, 1.0);
        if pat > 0.0 {
            draw_islamic_pattern(ui.p, a.inset(2.0, 2.0), c.accent, c.accent_end, if c.dark { (pat * 0.95).min(1.0) } else { (pat * 1.05).min(1.0) });
        }
        ui.p.fill_gradient(rect(a.x + 18.0, a.y + 1.0, a.w - 36.0, 2.5), 1.25, &[(0.0, c.accent), (1.0, c.accent_end)], true);
    }

    let mut q = a.inset(18.0, 12.0);
    // Header: Crescent badge + Category title + Dismiss button.
    let mut head = q.cut_top(26.0);
    ui.icon_button(head.cut_right(26.0).center(26.0, 26.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
    head.cut_right(6.0);
    face(ui, t, head.cut_left(24.0).center(24.0, 24.0));
    head.cut_left(8.0);
    ui.text(cat.full_label(), head, 12.5, 700, c.accent);
    q.cut_top(6.0);

    // Footer reserved at the bottom: reference + Open Athkar button.
    let mut foot = q.cut_bottom(28.0);
    q.cut_bottom(6.0);
    let btn_lbl = tr_h("Open Athkar", "فتح الأذكار");
    let btn_w = ui.p.measure(btn_lbl, 12.0, 600).ceil() + 24.0;
    ui.button(foot.cut_right(btn_w), None, btn_lbl, Kind::Primary, Act::OpenAthkar(cat));
    foot.cut_right(8.0);
    if let Some(src) = &n.source {
        ui.text(src, foot, 11.0, 400, c.faint);
    }

    // Arabic Thikr text (right-aligned in LTR UI, leading/right in Arabic RTL UI).
    let ar_h = ui.p.shared().measure(&n.title, 15.0, 600, Some(q.w)).1.min(120.0).ceil();
    let ar_r = q.cut_top(ar_h + 2.0);
    ui.p.text(&n.title, ar_r, TextStyle { size: 15.0, weight: 600, align: if ui.p.mirrored() { Align::Left } else { Align::Right }, color: c.text, wrap: true });
    q.cut_top(6.0);
    if !n.body.is_empty() && q.h > 10.0 {
        ui.p.text(&n.body, q, TextStyle { size: 11.5, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    }
}
