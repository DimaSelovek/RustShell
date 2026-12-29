//! Start and search are one panel: typing turns the first into the second.
use super::expressive as ex;
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps && matches!(st.scope, SearchScope::All | SearchScope::Apps) {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

fn pinned_height(st: &State, cap: bool) -> f32 {
    if !matches!(st.scope, SearchScope::All | SearchScope::Apps) { return 0.0; }
    let count = pinned(st).len().div_ceil(COLS).max(1);
    30.0 + if cap { count.min(3) } else { count } as f32 * TILE
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let extra = if st.pal.material { 38.0 } else { 0.0 };
    if searching(st) || st.search_only {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(if st.search_only { ROWS as f32 * ROW } else { CARD + 3.0 * LINE });
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + extra + list + 12.0 + 20.0 + PAD);
    }
    let recent = recent(st).div_ceil(2) as f32;
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = pinned_height(st, true) + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    let w = if st.pal.material { 692.0f32.min(ctx.w - 24.0) } else { 640.0 };
    (w, (PAD + 48.0 + 12.0 + extra + (if st.pal.material { list.max(140.0) } else { list }) + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, "Поиск приложений, файлов и сайтов", Some(g::SEARCH), 15.0);
    if c.material {
        let chips = [
            (SearchScope::All, "Все"), (SearchScope::Apps, "Приложения"),
            (SearchScope::Files, "Файлы"), (SearchScope::Web, "Сайты"),
        ];
        let width = |s: &str| ui.p.measure(s, 13.0, 600).ceil() + 26.0;
        let widths = chips.map(|(_, name)| width(name));
        let mut line = a.cut_top(38.0).center(widths.iter().sum::<f32>() + 21.0, 31.0).offset(0.0, 3.0);
        for ((scope, name), w) in chips.into_iter().zip(widths) {
            let b = line.cut_left(w);
            line.cut_left(7.0);
            let on = scope == st.scope;
            ui.p.fill(b, 16.0, if on { ex::pastel(c, ex::PEACH) } else { c.card });
            ui.center(name, b, 13.0, 600, if on { ex::ink() } else { c.text });
            ui.spot(b, name, 16.0, Act::Scope(scope)).role = Role::Radio(on);
        }
    }
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    if st.search_only { return; }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let list = pinned_height(st, false)
        + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE };
    if list > 0.0 {
        ui.out.body = Some((a, list));
    } else if st.scope == SearchScope::Web {
        ui.empty(a, g::GLOBE, "Поиск в интернете", "Введите запрос или адрес сайта");
    } else {
        let hint = if st.cfg.search.files { "Введите хотя бы два символа" } else { "Поиск файлов выключен в настройках" };
        ui.empty(a, g::FILE, "Поиск файлов", hint);
    }
    if c.material { ui.p.fill(rect(foot.x, foot.y - 6.0, foot.w, 1.0), 0.0, c.line); }

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    if c.material { ui.p.ring(pic.cx(), pic.cy(), 18.0, 1.8, 0.55, ex::pastel(c, ex::PEACH), c.accent); }
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        if c.material { ui.p.fill(b.center(36.0, 36.0), 18.0, c.raised); }
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent && st.scope.files() {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str, pin: Option<usize>) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    let mut fg = ui.c.text;
    if let Some(i) = pin.filter(|_| ui.c.material) {
        let tones = [0x344c72, 0xffc882, 0xd3beff, 0xa2e6df, ex::PEACH, ex::BLUE];
        let index = i % tones.len();
        let col = ex::pastel(ui.c, tones[index]);
        fg = if index == 0 { smooth_core::color::Color::WHITE } else { ex::ink() };
        match index {
            1 | 3 => {
                let n = if index == 1 { 2 } else { 3 };
                let d = if n == 2 { 0.32 } else { 0.244 };
                let radius = q.h * d;
                ui.p.fill(q.inset(radius * 0.45, radius * 0.45), 8.0, col);
                for ix in 0..n {
                    for iy in 0..n {
                        let x = q.x + radius + (q.w - 2.0 * radius) * ix as f32 / (n - 1) as f32;
                        let y = q.y + radius + (q.h - 2.0 * radius) * iy as f32 / (n - 1) as f32;
                        ui.p.circle(x, y, radius, col);
                    }
                }
                if index == 3 { ui.p.bloom(q.cx(), q.cy() - 3.0, q.h * 0.42, 8, smooth_core::color::Color::WHITE.alpha(0.32)); }
            }
            _ => ui.p.fill(q, 18.0, col),
        }
    } else if ui.c.material { ui.p.fill(q, 16.0, ui.c.card); }
    ui.spot(q, &name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, if ui.c.material { 500 } else { 400 }, fg);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if matches!(st.scope, SearchScope::All | SearchScope::Apps) {
        ui.text("Закреплённые", a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        let pins = pinned(st);
        if pins.is_empty() {
            ui.text("Нажмите правой кнопкой мыши на приложение, чтобы закрепить его здесь", a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
        }
        for row in pins.chunks(COLS) {
            for (i, (id, r)) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)).enumerate() {
                tile(ui, r, id, Some(i));
            }
        }
    }
    if recent(st) > 0 {
        ui.text("Недавние", a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                if c.material { ui.p.fill(r, 12.0, c.card); }
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text("Все приложения", a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, &app.id, None);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", "Открыть"), ("Ctrl + Enter", "От администратора"), ("↑ ↓", "Выбрать"), ("Esc", "Закрыть")] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, "Ничего не найдено", st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, "Открыть", Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}
