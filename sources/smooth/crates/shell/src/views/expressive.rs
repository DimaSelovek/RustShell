//! Shared accents and controls for the Material surfaces.
use super::bar::music_color;
use crate::{state::*, ui::*};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::date::countdown;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;

pub const LILAC: u32 = 0xdcc6ff;
pub const MINT: u32 = 0xaaceac;
pub const BLUE: u32 = 0xb4cbff;
pub const PEACH: u32 = 0xff9982;

pub fn ink() -> Color {
    rgb(0x202136)
}

pub fn pastel(c: Palette, color: u32) -> Color {
    rgb(color).mix(c.accent, if c.dark { 0.1 } else { 0.05 })
}

pub fn album(st: &State) -> Color {
    // Keep a coral base, taking a secondary tint from the cover when enabled.
    let (h, s, _) = music_color(st).hsl();
    let tint = Color::from_hsl(h, s.clamp(0.55, 0.88), 0.76);
    rgb(PEACH).mix(tint, if st.cfg.look.album_colour { 0.25 } else { 0.0 })
}

pub fn leaf(ui: &Ui, r: Rect) {
    ui.p.bloom(r.cx(), r.cy(), r.h * 0.5, 9, ink());
    ui.p.icon(if ui.st.eco.asleep { g::MOON } else { g::LEAF }, r, r.h * 0.54, pastel(ui.c, MINT));
}

/// Join adjacent rows, keeping the large radii only at the ends of each group.
/// The side gutters are free of text and controls.
pub fn row(ui: &Ui, r: Rect, previous: Option<Rect>) {
    ui.p.fill(r, 18.0, ui.c.card);
    if previous.is_some_and(|p| (r.y - p.bottom() - 2.0).abs() < 0.5) {
        for x in [r.x, r.right() - 14.0] {
            for y in [r.y, r.y - 20.0] {
                ui.p.fill(rect(x, y, 14.0, 18.0), 5.0, ui.c.card);
            }
        }
    }
}

pub fn cover(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    let Some(t) = &st.track else { return };
    if let Some(k) = &st.cover {
        ui.p.image(&k.1, r, (r.h * 0.26).min(14.0), 1.0);
    } else {
        ui.p.fill(r, 10.0, ui.c.well);
        ui.picture(&IconRef::App(st.media_icon_key(&t.app)), r.center(r.w * 0.76, r.h * 0.76));
    }
    super::home::media_source(ui,r);
}

pub fn play(ui: &mut Ui, r: Rect, playing: bool, compact: bool) {
    let label = if playing { tr("Pause") } else { tr("Play") };
    let key = "media:play";
    ui.out.sprites.push(Sprite { key: key.into(), r, draw: Drawn::Transport { playing, compact }, badge: None, magnify: false });
    let b = ui.spot(r, label, r.h * 0.5, Act::Media(Cmd::Toggle));
    b.tip = Some(label.into());
    b.pic = Some(key.into());
}

pub const PLAYER_H: f32 = 134.0;

pub fn player(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    ui.p.fill(r, 18.0, c.card);
    let mut a = r.inset(14.0, 14.0);
    cover(ui, a.cut_left(106.0));
    a.cut_left(14.0);
    let mut title = a.cut_top(37.0);
    if super::home::has_lyrics(st) {
        let on = super::home::tab(st) == Some(Tab::Lyrics);
        let b = title.cut_right(32.0).center(28.0, 28.0);
        if on { ui.p.fill(b, 14.0, c.accent.alpha(0.25)); }
        let back = super::home::tabs(st).first().copied().unwrap_or_default();
        ui.icon_button(b, g::TEXT, tr("Lyrics"), Act::Tab(if on { back } else { Tab::Lyrics })).role = Role::Toggle(on);
    }
    if t.sources > 1 {
        let b = title.cut_right(32.0);
        ui.icon_button(b, g::CAST, tr("Another player"), Act::Media(Cmd::Source(t.source.map_or(0, |i| (i + 1) % t.sources))));
    }
    ui.text(&t.title, title.cut_top(20.0), 15.0, 600, c.text);
    ui.text(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, title, 13.0, 400, c.dim);
    let keys = a.cut_bottom(32.0);
    play(ui, keys.center(54.0, 32.0), t.playing, false);
    for (dx, glyph, label, enabled, cmd) in [
        (-58.0, g::PREV, tr("Previous"), t.can_prev, Cmd::Prev),
        (58.0, g::NEXT, tr("Next"), t.can_next, Cmd::Next),
    ] {
        let b = keys.center(40.0, 32.0).offset(dx, 0.0);
        ui.p.icon(glyph, b, 16.0, if enabled { c.text } else { c.faint.alpha(0.48) });
        if enabled { ui.spot(b, label, 16.0, Act::Media(cmd)); }
    }
    if t.duration <= 0.0 { return; }
    let now = t.now();
    let v = ((now / t.duration) as f32).clamp(0.0, 1.0);
    let line = a.cut_top(20.0).inset(2.0, 0.0);
    ui.text(&countdown(now as i64), a, 11.5, 400, c.dim);
    ui.right(&countdown(t.duration as i64), a, 11.5, 400, c.dim);
    let x = line.x + line.w * v;
    let wave = if c.dark { c.accent.mix(rgb(LILAC), 0.38) } else { c.accent };
    // The remaining time is a quiet straight track; the played portion alone animates.
    let rest = rect(x, line.cy() - 2.0, (line.right() - x).max(0.0), 4.0);
    if rest.w > 0.0 {
        ui.p.fill(rest, 2.0, c.track);
        ui.p.stroke(rest, 2.0, 1.0, c.faint);
    }
    if t.playing && ui.live && !st.eco.asleep && line.w > 0.0 {
        // Keep the moving strip just behind the playhead. Windows Composition moves it
        // without polling or redrawing this UI on each frame.
        let fraction = if t.can_seek { (v - 5.0 / line.w).max(0.0) } else { v };
        ui.out.seek_wave = Some((line, wave, fraction));
    } else if t.playing && v > 0.0 {
        // Reduced motion and offscreen previews keep the design, but never move the wave.
        let period = 32.0;
        let cycles = (line.w / period).ceil().max(1.0) as usize;
        let points: Vec<_> = (0..=2 * cycles).map(|i| (i % 2) as f32).collect();
        ui.p.clip(rect(line.x, line.y, line.w * v, line.h));
        ui.p.chart(rect(line.x, line.cy() - 3.0, cycles as f32 * period, 6.0), &points, 3.2, wave, false);
        ui.p.unclip();
    } else if v > 0.0 {
        let q = rect(line.x, line.cy() - 2.0, line.w * v, 4.0);
        ui.p.fill(q, 2.0, wave);
    }
    if t.can_seek {
        ui.p.circle(x, line.cy(), 6.5, wave);
        let s = ui.spot(line.center(line.w, 24.0), tr("Position"), 0.0, Act::Slide(Slide::Seek));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
}
