//! RustShell preview. The timer only controls our own samplers.
use crate::app::{App, Tick};
use crate::state::{Act, Page, What};
use crate::ui::{g, Kind, Ui};
use crate::views::{expressive as ex, topic};
use smooth_core::{config::Island, Rect};
use smooth_platform::files::Hit;
use std::{io, path::Path, process::Command, rc::Rc};

#[derive(Clone, Copy)]
pub enum Tool { Explorer, Tasks }

impl Tool {
    pub fn start(self, path: Option<&Path>, tones: smooth_core::color::Palette) -> io::Result<()> {
        let mut cmd = Command::new(std::env::current_exe()?);
        // Pass the resolved palette even when the wallpaper or settings haven't been saved yet.
        cmd.env("RUSTSHELL_TONES", crate::encode_tones(tones));
        match self {
            Self::Explorer => {
                cmd.arg("--files");
                if let Some(p) = path {
                    if !p.is_absolute() { return Err(io::ErrorKind::InvalidInput.into()); }
                    cmd.arg(p);
                } else if let Some(home) = std::env::var_os("USERPROFILE") {
                    cmd.arg(home);
                }
            }
            Self::Tasks => { cmd.arg("--tasks"); }
        }
        cmd.spawn().map(|_| ())
    }
}

pub fn meter(i: Island) -> bool {
    matches!(i, Island::Cpu | Island::Memory | Island::Gpu | Island::Disk | Island::Network)
}

#[derive(Default)]
pub struct Eco {
    pub asleep: bool,
    pub polling: bool,
    pub wave: bool,
}

impl Eco {
    fn transition(&mut self, enabled: bool, expired: bool, busy: bool) -> bool {
        let sleep = enabled && expired && !busy;
        let changed = self.asleep != sleep;
        self.asleep = sleep;
        changed
    }
}

impl App {
    pub fn eco_timer(&mut self, expired: bool) {
        let busy = self.panel().is_some_and(|p| !matches!(p, What::Widget(Island::RustShell)));
        let enabled = self.st.cfg.general.auto_sleep;
        if self.st.eco.transition(enabled, expired, busy) {
            self.dirty = topic::ALL;
            if !self.st.eco.asleep {
                self.after(Tick::Limits, 0);
            } else {
                self.cancel(Tick::Limits);
                self.cancel(Tick::Stats);
            }
        }
        self.cancel(Tick::Eco);
        if enabled && !self.st.eco.asleep {
            self.after(Tick::Eco, self.st.cfg.general.sleep_seconds * 1000);
        }
    }
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let cfg = &st.cfg.general;
    if c.material {
        let mut head = a.cut_top(42.0);
        ex::leaf(ui, head.cut_left(42.0));
        head.cut_left(10.0);
        ui.text("RustShell", head.cut_left(118.0), 23.0, 650, c.text);
        let b = head.cut_right(36.0).center(36.0, 36.0);
        ui.p.circle(b.cx(), b.cy(), 18.0, c.card);
        ui.icon_button(b, g::CLOSE, "Закрыть", Act::Close);
        ui.text(concat!("Material  ·  ", env!("CARGO_PKG_VERSION")), head, 12.0, 500, c.dim);
        a.cut_top(8.0);
        let actions = [
            (g::FOLDER, "Файлы", ex::BLUE, Act::Tool(Tool::Explorer)),
            (g::APPS, "Пуск", ex::MINT, Act::Open(What::Start)),
            (g::CPU, "Процессы", ex::LILAC, Act::Tool(Tool::Tasks)),
        ];
        for (r, (icon, name, tone, act)) in a.cut_top(60.0).columns(3, 5.0).into_iter().zip(actions) {
            let radius = if icon == g::APPS { 30.0 } else { 17.0 };
            ui.p.fill(r, radius, ex::pastel(c, tone));
            ui.p.icon(icon, r.center(r.w, 24.0).offset(0.0, -10.0), 19.0, ex::ink());
            ui.center(name, r.center(r.w, 20.0).offset(0.0, 12.0), 13.0, 600, ex::ink());
            ui.spot(r, name, radius, act);
        }
        a.cut_top(9.0);
    } else {
        let mut head = a.cut_top(30.0);
        ui.icon_button(head.cut_right(30.0), g::CLOSE, "Закрыть", Act::Close);
        ui.text("RustShell", head.cut_left(101.0), 21.0, 650, c.text);
        ui.text(concat!(env!("CARGO_PKG_VERSION"), "  /  ТЕСТ"), head, 11.0, 600, c.dim);
        a.cut_top(13.0);
        let buttons = a.cut_top(40.0).columns(3, 7.0);
        ui.button(buttons[0], Some(g::FOLDER), "Файлы", Kind::Normal, Act::Tool(Tool::Explorer));
        ui.button(buttons[1], Some(g::APPS), "Пуск", Kind::Primary, Act::Open(What::Start));
        ui.button(buttons[2], Some(g::CPU), "Процессы", Kind::Normal, Act::Tool(Tool::Tasks));
        a.cut_top(14.0);
    }
    if st.preview {
        let r = a.cut_top(48.0);
        ui.card(r);
        ui.center("Режим просмотра · управление у Windows", r, 13.0, 500, c.dim);
    } else {
        let mut area = if c.material {
            a.cut_top(288.0)
        } else {
            let card = a.cut_top(286.0);
            ui.card(card);
            card.inset(0.0, 7.0)
        };
        let mut previous = None;
        let mut next_row = |ui: &Ui| {
            if !c.material { return area.cut_top(34.0); }
            let r = area.cut_top(36.0).inset(0.0, 1.0);
            ex::row(ui, r, previous);
            previous = Some(r);
            r
        };
        for (glyph, name, key, on, set) in [
            (g::APPS, "Меню «Пуск»", "Win", cfg.win_key, (|g: &mut smooth_core::config::General| g.win_key ^= true) as fn(&mut smooth_core::config::General)),
            (g::WINDOW, "Скрыть панель Windows", "", cfg.replace_taskbar, |g| g.replace_taskbar ^= true),
            (g::SPEED, "Переключение окон", "Alt + Tab", cfg.alt_tab, |g| g.alt_tab ^= true),
            (g::FOLDER, "Проводник", "Win + E", cfg.win_e, |g| g.win_e ^= true),
            (g::CPU, "Диспетчер задач", "Ctrl+Shift+Esc", cfg.task_manager_key, |g| g.task_manager_key ^= true),
            (g::HOME, "Приветствие", "", cfg.greeting, |g| g.greeting ^= true),
        ] {
            let r = next_row(ui);
            let mut line = r.inset(14.0, 0.0);
            ui.p.icon(glyph, line.cut_left(20.0), 16.0, if on { c.accent } else { c.dim });
            line.cut_left(8.0);
            line.cut_right(54.0);
            if !key.is_empty() { ui.right(key, line.cut_right(94.0), 12.0, 500, c.dim); }
            ui.text(name, line, 14.0, 600, c.text);
            ui.toggle(r, 14.0, 12.0, on, name, Act::Set(Rc::new(move |c| set(&mut c.general))));
        }
        for (glyph, name, on, act) in [
            (g::POWER, "Автозапуск", st.autostart, Act::Autostart(!st.autostart)),
            (g::DOWNLOAD, "Автообновление", cfg.auto_update, Act::Set(Rc::new(|c| c.general.auto_update ^= true))),
        ] {
            let r = next_row(ui);
            let mut line = r.inset(14.0, 0.0);
            ui.p.icon(glyph, line.cut_left(20.0), 16.0, if on { c.accent } else { c.dim });
            line.cut_left(8.0);
            line.cut_right(54.0);
            ui.text(name, line, 14.0, 600, c.text);
            ui.toggle(r, 14.0, 12.0, on, name, act);
        }
    }
    a.cut_top(if c.material { 8.0 } else { 14.0 });
    let card = a.cut_top(180.0);
    if c.material {
        ui.p.fill(card, 20.0, c.card.mix(c.good, 0.09));
    } else {
        ui.card(card);
    }
    let mut inner = card.inset(14.0, 10.0);
    let mut row = inner.cut_top(31.0);
    ui.toggle(row, 0.0, 12.0, cfg.auto_sleep, "Автоотключение",
        Act::Set(Rc::new(|cfg| cfg.general.auto_sleep ^= true)));
    ui.p.icon(g::LEAF, row.cut_left(20.0), 17.0, if cfg.auto_sleep { c.good } else { c.dim });
    row.cut_left(8.0);
    ui.text("Автоотключение", row, 16.0, 600, c.text);
    let hint = if cfg.auto_sleep { "После простоя панели. Наведите мышь для запуска." }
               else { "Приостановка фоновых замеров выключена." };
    ui.text(hint, inner.cut_top(24.0), 12.0, 400, c.dim);
    inner.cut_top(6.0);
    for (r, (seconds, label)) in inner.cut_top(32.0).columns(3, 6.0).into_iter().zip([(10, "10 сек"), (30, "30 сек"), (120, "2 мин")]) {
        let kind = if cfg.auto_sleep && cfg.sleep_seconds == seconds { Kind::Primary } else { Kind::Normal };
        ui.button(r, None, label, kind, Act::Set(Rc::new(move |cfg| {
            cfg.general.sleep_seconds = seconds;
            cfg.general.auto_sleep = true;
        })));
    }
    inner.cut_top(10.0);
    for (label, active) in [("Системные показатели", st.eco.polling), ("Звуковая волна", st.eco.wave)] {
        let mut r = inner.cut_top(26.0);
        let text = if st.eco.asleep { "Пауза" } else if active { "В работе" } else { "Ожидание" };
        let color = if active && !st.eco.asleep { c.good } else { c.dim };
        ui.right(text, r.cut_right(83.0), 12.5, 600, color);
        ui.text(label, r, 13.0, 400, c.text);
    }
    a.cut_top(if c.material { 8.0 } else { 14.0 });
    let [left, right] = a.cut_top(36.0).columns(2, 8.0).try_into().unwrap();
    ui.button(left, Some(g::SETTINGS), "Настройки", if c.material { Kind::Primary } else { Kind::Quiet }, Act::Open(What::Settings(Page::General)));
    ui.button(right, Some(g::POWER), "Выйти из RustShell", Kind::Quiet, Act::Quit);
}

/// Only ask already-running WinRust indexes. Never install a service or invoke a shell.
pub fn indexed(query: &str, max: usize) -> Vec<Hit> {
    if query.trim().is_empty() || query.len() > winrust_common::search::REQUEST_MAX || query.chars().any(char::is_control) {
        return Vec::new();
    }
    winrust_common::search::ask_all(query).into_iter().filter_map(|path| {
        let p = Path::new(&path);
        if !matches!(p.components().next(), Some(std::path::Component::Prefix(x)) if matches!(x.kind(), std::path::Prefix::Disk(_))) || !p.is_absolute() {
            return None;
        }
        let name = p.file_name()?.to_str()?.to_owned();
        let folder = p.metadata().ok()?.is_dir();
        Some(Hit { name, folder, path })
    }).take(max).collect()
}

/// A bounded fallback for PCs without either index. No recursive scan, file content or cache.
pub fn nearby(query: &str, max: usize, current: &dyn Fn() -> bool) -> Vec<Hit> {
    let Some(home) = std::env::var_os("USERPROFILE") else { return vec![] };
    let roots = ["Desktop", "Downloads", "Documents"].map(|name| Path::new(&home).join(name));
    names(&roots, query, max, current)
}

fn names(roots: &[std::path::PathBuf], query: &str, max: usize, current: &dyn Fn() -> bool) -> Vec<Hit> {
    use winrust_common::search;
    let rules = search::excludes();
    let words: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() { return vec![]; }
    let mut paths = Vec::new();
    for dir in roots {
        if !current() { return vec![]; }
        let Ok(entries) = dir.read_dir() else { continue };
        for item in entries.take(1024).flatten() {
            if !current() { return vec![]; }
            let name = item.file_name().to_string_lossy().to_lowercase();
            if !words.iter().all(|w| name.contains(w)) { continue; }
            let path = item.path().to_string_lossy().into_owned();
            if !search::hidden(&rules, &path) { paths.push(path); }
        }
    }
    search::sort_paths(&mut paths, query);
    paths.into_iter().take(max).filter_map(|path| {
        let p = Path::new(&path);
        let name = p.file_name()?.to_str()?.to_owned();
        Some(Hit { name, folder: p.is_dir(), path })
    }).collect()
}

pub fn merge(hits: &mut Vec<Hit>, extra: Vec<Hit>, max: usize) {
    for h in extra {
        if hits.len() >= max { break; }
        if !hits.iter().any(|old| old.path.eq_ignore_ascii_case(&h.path)) { hits.push(h); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_and_resume() {
        let mut e = Eco::default();
        assert!(!e.transition(true, true, true));
        assert!(e.transition(true, true, false) && e.asleep);
        assert!(!e.transition(true, true, false));
        assert!(e.transition(true, false, false) && !e.asleep);
        assert!(e.transition(true, true, false));
        assert!(e.transition(false, true, false) && !e.asleep);
    }
    #[test]
    fn local_search_handles_spaces_and_cyrillic() {
        let dir = std::env::temp_dir().join(format!("RustShell-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("Привет мир.txt");
        std::fs::write(&file, "").unwrap();
        let roots = [dir.clone()];
        let results = names(&roots, "мир ПРИ", 8, &|| true);
        let cancelled = names(&roots, "мир", 8, &|| false);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert_eq!(results[0].name, "Привет мир.txt");
        assert!(cancelled.is_empty());
    }
    #[test]
    fn results_are_unique_and_bounded() {
        let hit = |s: &str| Hit { name: s.into(), path: s.into(), folder: false };
        let mut hits = vec![hit("A")];
        merge(&mut hits, vec![hit("a"), hit("b"), hit("c")], 2);
        assert_eq!(hits, [hit("A"), hit("b")]);
        assert!(indexed("\u{2}folder", 3).is_empty());
    }
}
