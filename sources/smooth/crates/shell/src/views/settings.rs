//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::expressive as ex;
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;

use smooth_core::i18n::{plural, tr};

use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let rail = a.cut_left(NAV);
    let tone = ex::pastel(c, match p {
        Page::General | Page::Keys | Page::Privacy => ex::BLUE,
        Page::Bar | Page::Home | Page::Feeds => ex::MINT,
        Page::Look | Page::Alerts => ex::LILAC,
        _ => ex::PEACH,
    });
    let mut nav = rail.inset(12.0, 14.0);
    let mut top = nav.cut_top(if c.material { 62.0 } else { 46.0 });
    top.cut_left(8.0);
    if c.material {
        let b = top.cut_left(42.0).center(42.0, 42.0);
        ex::leaf(ui, b);
    } else {
        mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    }
    top.cut_left(10.0);
    ui.text("RustShell", top, if c.material { 20.0 } else { 15.0 }, 600, c.text);
    nav.cut_top(6.0);
    for x in Page::ALL {
        let r = nav.cut_top(if c.material { ((rail.h - 96.0) / Page::ALL.len() as f32).min(45.0) } else { 40.0 }).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            if c.material {
                ui.p.fill(r, r.h * 0.5, tone);
            } else {
                ui.out.ring = Some((r, 12.0));
            }
        }
        ui.spot(r, name, if c.material { r.h * 0.5 } else { 12.0 }, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on && c.material { ex::ink() } else if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, if on && c.material { ex::ink() } else { c.text });
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    if !c.material { ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line); }
    let mut a = a.inset(if c.material { 16.0 } else { 26.0 }, 16.0);
    if c.material {
        let mut head = a.cut_top(70.0);
        ui.p.fill(head, 24.0, tone);
        head.cut_left(12.0);
        let b = head.cut_left(50.0);
        ui.p.bloom(b.cx(), b.cy(), 25.0, 8, ex::ink());
        ui.p.icon(page(p).0, b, 21.0, tone);
        head.cut_left(12.0);
        let close = head.cut_right(62.0).center(38.0, 38.0);
        ui.p.circle(close.cx(), close.cy(), 19.0, ex::ink().alpha(0.10));
        ui.p.icon(g::CLOSE, close, 15.0, ex::ink());
        ui.spot(close, tr("Close"), 19.0, Act::Close);
        ui.text(page(p).1, head, 26.0, 600, ex::ink());
    } else {
        let mut head = a.cut_top(42.0);
        ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
        ui.text(page(p).1, head, 20.0, 600, c.text);
    }
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true, previous: None };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false, previous: None }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    previous: Option<Rect>,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn design_picker(&mut self) {
        use smooth_core::color::{rgb, Color};
        let row = self.a.cut_top(104.0).inset(0.0, 6.0);
        if self.dry { return; }
        let c = self.ui.c;
        for ((design, name, sub), r) in [
            (Design::Liquid, "Liquid", tr("Glass")),
            (Design::Material, "Material", if c.material { "Expressive" } else { tr("Tonal surfaces") }),
        ].into_iter().zip(row.columns(2, 10.0)) {
            let on = self.ui.st.cfg.look.design == design;
            let mat = design == Design::Material;
            self.ui.p.fill(r, 20.0, if on { c.raised } else { c.card });
            if on { self.ui.p.stroke(r.inset(1.0, 1.0), 19.0, 2.0, c.accent); }
            let mut line = r.inset(14.0, 0.0);
            let art = line.cut_left(86.0).center(86.0, 64.0);
            let p = &self.ui.p;
            if mat {
                p.fill(art, 13.0, rgb(0x232839));
                p.fill(rect(art.x+7.0, art.y+7.0, 43.0, 29.0), 10.0, rgb(0xb7caff));
                p.circle(art.x+64.0, art.y+21.5, 14.5, rgb(0xc5e7cc));
                p.fill(rect(art.x+7.0, art.y+41.0, 72.0, 16.0), 8.0, rgb(0x494e66));
                p.fill(rect(art.x+10.0, art.y+44.0, 30.0, 10.0), 5.0, rgb(0xffd5ba));
            } else {
                p.fill_gradient(art, 13.0, &[(0.0, rgb(0x4478d9)), (1.0, rgb(0xdc88aa))], true);
                for (dx, dy) in [(9.0, 8.0), (26.0, 21.0)] {
                    let pane = rect(art.x+dx, art.y+dy, 50.0, 35.0);
                    p.fill(pane, 10.0, Color::WHITE.alpha(0.23));
                    p.stroke(pane, 10.0, 1.0, Color::WHITE.alpha(0.56));
                }
            }
            line.cut_left(14.0);
            let check = line.cut_right(24.0).center(22.0, 22.0);
            if on {
                p.circle(check.cx(), check.cy(), 11.0, c.accent);
                p.icon(g::CHECK, check, 12.0, c.on_accent);
            } else {
                p.ring(check.cx(), check.cy(), 9.0, 1.5, 1.0, c.faint, c.faint);
            }
            self.ui.text(name, rect(line.x, line.cy()-22.0, line.w, 24.0), 17.0, 600, c.text);
            self.ui.text(sub, rect(line.x, line.cy()+3.0, line.w, 19.0), 12.0, 400, c.dim);
            let s = self.ui.spot(r, name, 20.0, Act::Set(Rc::new(move |cfg| cfg.look.design = design)));
            s.role = Role::Radio(on);
            s.detail = tr("Design").into();
        }
    }

    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(if self.ui.c.material { 7.0 } else { 4.0 }, 0.0), if self.ui.c.material { 14.0 } else { 12.5 }, 600, if self.ui.c.material { self.ui.c.accent } else { self.ui.c.dim });
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, if self.ui.c.material { 1.0 } else { 3.0 });
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        if c.material {
            ex::row(self.ui, r, self.previous);
            self.previous = Some(r);
        } else {
            self.ui.p.fill(r, ROW_RADIUS, c.card);
        }
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), if c.material { 14.5 } else { 13.5 }, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), if c.material { 14.5 } else { 13.5 }, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn percentage(&mut self, title: &str, value: u8, control: Slide) {
        if let Some(q) = self.row(title, "", 268.0) {
            let r = rect(q.right() - 260.0, q.cy() - 15.0, 202.0, 30.0);
            self.ui.slider(r, value as f32 / 100.0, None, title, control);
            self.ui.center(&format!("{value}%"), rect(r.right() + 6.0, q.y, 52.0, q.h), 13.0, 600, self.ui.c.text);
        }
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, if self.ui.c.material { 52.0 } else { 44.0 }) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::RustShell => "RustShell",
        Island::Desktop => tr("Show desktop · Win+D"),
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("RustShell controls"));
            l.toggle(tr("Show RustShell island"), tr("Quick controls are available here even when the island is hidden"), cfg.bar.show_rustshell, |c| c.bar.show_rustshell ^= true);
            l.button(tr("File Explorer"), "Win + E", tr("Open"), Act::Tool(crate::rustshell::Tool::Explorer));
            l.button(tr("Start"), "Win", tr("Open"), Act::Open(What::Start));
            l.button(tr("Task Manager"), "Ctrl + Shift + Esc", tr("Open"), Act::Tool(crate::rustshell::Tool::Tasks));

            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "Русский" => Lang::Ru, "English" => Lang::En, "Polski" => Lang::Pl));
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 ч" => Clock::H24, "12 ч" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.toggle("Показывать приветствие", "", cfg.general.greeting, |c| c.general.greeting ^= true);
            l.section("Windows");
            if !st.preview {
                l.toggle(tr("Use RustShell Start menu"), "Win / Ctrl + Esc", cfg.general.win_key, |c| c.general.win_key ^= true);
                l.toggle(tr("Hide Windows taskbar"), "", cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
                l.toggle(tr("Use RustShell window switcher"), "Alt + Tab", cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
                l.toggle(tr("Open RustShell File Explorer"), "Win + E", cfg.general.win_e, |c| c.general.win_e ^= true);
                l.switch(tr("Default folder explorer"), tr("Open ordinary folders in RustShell; Windows desktop remains available"), st.default_explorer, Act::DefaultExplorer(!st.default_explorer));
                l.toggle(tr("Open RustShell Task Manager"), "Ctrl + Shift + Esc", cfg.general.task_manager_key, |c| c.general.task_manager_key ^= true);

                l.switch("Автозапуск", "Запуск RustShell при входе в Windows", st.autostart, Act::Autostart(!st.autostart));
                l.toggle("Автообновление", "GitHub Releases · установка при простое", cfg.general.auto_update, |c| c.general.auto_update ^= true);
                l.button("Обновления RustShell", "Проверка новых версий на GitHub", "Проверить", Act::Open(What::Update));
            } else {
                l.note("Автозапуск и обновления доступны в обычном режиме.");
            }
            l.section(tr("Power saving"));
            l.toggle(tr("Pause background sampling"), tr("Pause system meters after inactivity; move the pointer to wake them"), cfg.general.auto_sleep, |c| c.general.auto_sleep ^= true);
            l.pick(tr("Idle delay"), "", picks!(cfg.general.sleep_seconds, general.sleep_seconds; "10 s" => 10, "30 s" => 30, "2 min" => 120));
            let status = |active| if st.eco.asleep { tr("Paused") } else if active { tr("Running") } else { tr("Waiting") };
            l.row(tr("System meters"), status(st.eco.polling), 0.0);
            l.row(tr("Audio waveform"), status(st.eco.wave), 0.0);

            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.design_picker();
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            if cfg.look.design == Design::Liquid {
                l.pick(
                    tr("Background"),
                    tr("Transparent edges, no shadow"),
                    picks!(if cfg.look.glass == Glass::Wallpaper { Glass::Live } else { cfg.look.glass }, look.glass; tr("Frosted glass") => Glass::Live, tr("Clear glass") => Glass::Clear),
                );
                if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                    let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                    l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
                }
            } else {
                l.pick(tr("Material blur"), tr("Uses Windows transparency effects"),
                    picks!(cfg.look.material_blur, look.material_blur; tr("No blur") => MaterialBlur::Off, tr("Light blur") => MaterialBlur::Light, tr("Medium blur") => MaterialBlur::Medium));
            }
            l.section("Mica");
            l.note(tr("Wallpaper colour intensity. At 0% the regular background is used."));
            l.percentage(tr("Collapsed islands"), cfg.look.mica_closed, Slide::MicaClosed);
            l.percentage(tr("Expanded panels"), cfg.look.mica_open, Slide::MicaOpen);
            l.percentage(tr("File Explorer"), cfg.look.mica_files, Slide::MicaFiles);
            l.percentage(tr("Task Manager"), cfg.look.mica_tasks, Slide::MicaTasks);
            l.note(tr("Reopen Explorer and Task Manager to apply changes."));
            if !st.look.transparency || !smooth_platform::util::win11() {
                l.note(tr("Requires Windows 11 with transparency effects enabled."));
            }
            l.section(tr("Appearance"));
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Taskbar style"));
            l.pick(tr("Taskbar style"), "", &[
                (tr("Islands"), !cfg.bar.classic, Rc::new(|c: &mut Config| c.bar.switch_classic(false)) as Change),
                (tr("Classic"), cfg.bar.classic, Rc::new(|c: &mut Config| c.bar.switch_classic(true)) as Change),
            ]);
            if cfg.bar.classic { l.note(tr("For an always visible taskbar, set auto-hide to Never. Fullscreen protection still applies.")); }
            l.section(tr("Progressive blur"));
            l.toggle(tr("Edge blur"), tr("Fade the live background blur beneath the taskbar"), cfg.bar.edge_blur, |c| c.bar.edge_blur ^= true);
            if cfg.bar.edge_blur {
                l.percentage(tr("Blur strength"), cfg.bar.blur_strength, Slide::EdgeBlur);
                l.pick(tr("Direction"), "", picks!(cfg.bar.blur_direction, bar.blur_direction;
                    tr("To the edge") => BlurDirection::Edge, tr("Inwards") => BlurDirection::Inward));
                if !st.look.transparency || !smooth_platform::util::win11() {
                    l.note(tr("Requires Windows 11 with transparency effects enabled."));
                }
            }
            l.section(tr("Position"));
            l.note(tr("Positions are saved separately for Islands and Classic."));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Free island placement"), tr("Move islands anywhere along the bar; positions are saved"), cfg.bar.free_position, |c| c.bar.free_position ^= true);
            if cfg.bar.free_position {
                l.button(tr("Reset island positions"), if cfg.bar.classic { "" } else { tr("Return to the centred row without turning off free placement") }, tr("Reset"), Act::Set(Rc::new(|c| c.bar.island_positions.clear())));
            }
            if !cfg.bar.classic {
                l.pick(tr("Screen edge gap"), "", picks!(cfg.bar.edge_gap, bar.edge_gap; tr("Small") => EdgeGap::Small, tr("Normal") => EdgeGap::Normal, tr("Large") => EdgeGap::Large));
                if !cfg.bar.free_position && !cfg.bar.floating_panels {
                    l.toggle(tr("Start above its button"), tr("Keep islands in place when opening Start"), cfg.bar.anchor_start, |c| c.bar.anchor_start ^= true);
                }
                l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            }
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge of the screen to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never if !st.preview && cfg.general.replace_taskbar => l.toggle("Оставлять место для панели", "Развёрнутые окна не перекрывают панель", cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Never => l.note("RustShell отображается над окнами."),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr(if cfg.bar.classic { "Taskbar items" } else { "Islands" }));
            l.toggle(tr("Show RustShell island"), tr("Quick controls are available here even when the island is hidden"), cfg.bar.show_rustshell, |c| c.bar.show_rustshell ^= true);
            l.button(tr("RustShell controls"), "", tr("Open settings"), Act::Open(What::Settings(Page::General)));
            if !cfg.bar.classic || cfg.bar.free_position { l.note(tr(if cfg.bar.free_position { "Drag islands to leave gaps. Shift-drag to move the entire app group." } else { "Drag islands to reorder them. Shift-drag to move the entire app group." })); }
            l.toggle(tr("Combine CPU and memory"), tr("Each half opens its own details"), cfg.bar.meters_joined(), |c| c.bar.set_combined(!c.bar.meters_joined()));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray) {
                if i == Island::Desktop {
                    l.toggle(island_name(i), "", cfg.bar.show_desktop, |c| c.bar.show_desktop ^= true);
                    continue;
                }
                if cfg.bar.meters_joined() && matches!(i, Island::Cpu | Island::Memory) { continue; }
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.pick(tr("Taskbar search"), "", picks!(cfg.bar.bar_search, bar.bar_search; tr("Off") => BarSearch::Off, tr("Search icon") => BarSearch::Icon, tr("Short box") => BarSearch::Short, tr("Long box") => BarSearch::Long));
            l.toggle(tr("Volume and brightness popup"), tr("Show the level separately from the player"), cfg.bar.level_popup, |c| c.bar.level_popup ^= true);
            if cfg.bar.level_popup && !st.preview {
                l.toggle(tr("Volume keys"), tr("Use the RustShell volume indicator instead of Windows"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            }
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            if !cfg.bar.classic { l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true); }
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 с" => 4, "6 с" => 6, "10 с" => 10, "20 с" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.note(tr("Change these shortcuts in General settings")); l.button(tr("RustShell controls"), "", tr("Open settings"), Act::Open(What::Settings(Page::General)));
            for (k, t) in [
                ("Win + D", tr("Show desktop")),
                ("Win + E", "Проводник"),
                ("Ctrl + Shift + Esc", tr("Task Manager")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            if st.claude_ready {
                l.row("Claude Code", tr("Connected: limits update while you use it"), 0.0);
            } else {
                l.button("Claude Code", tr("Reads your limits from its status line, never your account"), tr("Connect"), Act::ClaudeSetup);
            }
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, codes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note("Погода, календари и данные GitHub загружаются при включении этих функций. Веб-поиск открывается в браузере.");
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(concat!("RustShell ", env!("CARGO_PKG_VERSION"), " · Тестовая версия"));
            if !st.preview { l.button("Обновления", "GitHub Releases", "Проверить", Act::Open(What::Update)); }
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        if c.material && *hex == cur { l.ui.p.bloom(r.cx(), r.cy(), 11.0, 8, col); } else { l.ui.p.circle(r.cx(), r.cy(), 10.0, col); }
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
