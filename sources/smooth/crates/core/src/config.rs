//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(BlurDirection { Edge, Inward });
choice!(BarSearch { Off, Icon, Short, Long });
choice!(EdgeGap { Normal, Small, Large });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Design { Material, Liquid });
choice!(MaterialBlur { Off, Light, Medium });
choice!(Glass { Live, Clear, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, Ru, En, Pl });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    RustShell,
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    Desktop,
}

impl Island {
    pub const ALL: &'static [Island] =
        &[Island::RustShell, Island::Status, Island::Pill, Island::Apps, Island::Desktop, Island::Memory, Island::Cpu, Island::Disk, Island::Network, Island::Ai, Island::Github, Island::ScreenTime, Island::Wallpaper, Island::Tray];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::RustShell | Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub auto_sleep: bool,
    pub greeting: bool,
    pub sleep_seconds: u64,
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub win_e: bool,
    pub task_manager_key: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    /// Automatic installation is an explicit opt-in on this PC.
    pub auto_update: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub design: Design,
    pub theme: Theme,
    pub glass: Glass,
    pub material_blur: MaterialBlur,
    /// Zero keeps the current design. Positive values reveal the wallpaper through a tonal tint.
    pub mica_closed: u8,
    pub mica_open: u8,
    pub mica_files: u8,
    pub mica_tasks: u8,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

/// Positions are remembered separately for the island and continuous taskbar styles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarPlacement {
    pub edge: Edge,
    pub free_position: bool,
    pub order: Vec<Island>,
    pub island_positions: BTreeMap<Island, f32>,
}
impl Default for BarPlacement {
    fn default() -> Self {
        Self { edge: Edge::Bottom, free_position: false, order: vec![], island_positions: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    /// A continuous, edge-to-edge taskbar; island order remains saved independently.
    pub classic: bool,
    pub edge: Edge,
    pub order: Vec<Island>,
    /// Independently positioned islands, with centres relative to the monitor width.
    pub free_position: bool,
    pub anchor_start: bool,
    pub edge_gap: EdgeGap,
    /// Optional live, feathered backdrop at the screen edge.
    pub edge_blur: bool,
    pub blur_strength: u8,
    pub blur_direction: BlurDirection,
    pub bar_search: BarSearch,
    pub level_popup: bool,
    pub island_positions: BTreeMap<Island, f32>,
    pub islands_placement: Option<BarPlacement>,
    pub classic_placement: Option<BarPlacement>,
    pub combine_meters: bool,
    /// Explicit ordering after a drag, independent of which apps are pinned.
    pub app_order: Vec<String>,
    pub show_desktop: bool,
    /// Whether the quick RustShell controls island is drawn. Its position stays saved.
    pub show_rustshell: bool,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    fn placement(&self) -> BarPlacement {
        BarPlacement { edge: self.edge, free_position: self.free_position, order: self.order.clone(), island_positions: self.island_positions.clone() }
    }

    /// The enabled widgets stay shared; their positions and ordering do not.
    pub fn switch_classic(&mut self, classic: bool) {
        if self.classic == classic { return; }
        let current = self.placement();
        if self.classic { self.classic_placement = Some(current); }
        else { self.islands_placement = Some(current); }
        let target = if classic { &self.classic_placement } else { &self.islands_placement };
        let mut next = target.clone().unwrap_or_else(|| BarPlacement { edge: self.edge, order: self.order.clone(), ..Default::default() });
        next.order.retain(|i| self.order.contains(i));
        for i in &self.order {
            if !next.order.contains(i) { next.order.push(*i); }
        }
        self.classic = classic;
        self.edge = next.edge;
        self.free_position = next.free_position;
        self.order = next.order;
        self.island_positions = next.island_positions;
    }

    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub fn meters_joined(&self) -> bool {
        self.combine_meters && self.order.contains(&Island::Cpu) && self.order.contains(&Island::Memory)
    }

    pub fn set_combined(&mut self, on: bool) {
        self.combine_meters = on;
        if on {
            for i in [Island::Cpu, Island::Memory] {
                if !self.order.contains(&i) {
                    let at = self.order.iter().position(|k| matches!(k, Island::Cpu | Island::Memory)).unwrap_or(0);
                    self.order.insert(at, i);
                }
            }
        }
    }

    pub fn island_visible(&self, island: Island) -> bool {
        match island {
            Island::RustShell => self.show_rustshell,
            Island::Memory => !self.meters_joined(),
            _ => true,
        }
    }
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            auto_sleep: true,
            greeting: false,
            sleep_seconds: 30,
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            win_e: true,
            task_manager_key: true,
            media_keys: false,
            clips_key: false,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: true,
            updates: false,
            auto_update: false,
        }
    }
}
impl Look {
    pub fn palette(&self, dark: bool, accent: crate::color::Color) -> crate::color::Palette {
        match self.design {
            Design::Material => crate::color::Palette::material(dark, accent),
            Design::Liquid => crate::color::Palette::new(dark, accent, self.tint),
        }
    }
}

impl Default for Look {
    fn default() -> Self {
        Self {
            design: Design::Material,
            theme: Theme::Auto,
            glass: Glass::Live,
            material_blur: MaterialBlur::Off,
            mica_closed: 0,
            mica_open: 0,
            mica_files: 0,
            mica_tasks: 0,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            classic: false,
            combine_meters: false,
            free_position: false,
            anchor_start: false,
            edge_gap: EdgeGap::Normal,
            edge_blur: false,
            blur_strength: 55,
            blur_direction: BlurDirection::Edge,
            bar_search: BarSearch::Off,
            level_popup: true,
            island_positions: BTreeMap::new(),
            islands_placement: None,
            classic_placement: None,
            app_order: vec![],
            edge: Edge::Bottom,
            order: vec![Memory, Cpu, RustShell, Status, Pill, Apps, Desktop],
            show_desktop: true,
            show_rustshell: true,
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: false, seconds: 6, agents: Agents::Off, shots: false, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: false }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: false, codex: false, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        // Older versions ignored free placement in Classic, so those saved positions
        // belong to Islands even when Classic happened to be active on upgrade.
        if c.bar.classic && c.bar.classic_placement.is_none() && c.bar.islands_placement.is_none() {
            c.bar.islands_placement = Some(c.bar.placement());
            c.bar.free_position = false;
            c.bar.island_positions.clear();
        }
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        let desktop = self.bar.show_desktop;
        self.bar.order.retain(|i| (*i != Island::Desktop || desktop) && seen.insert(*i));
        self.bar.island_positions.retain(|_, v| v.is_finite());
        for v in self.bar.island_positions.values_mut() { *v = v.clamp(0.0, 1.0); }
        for p in [&mut self.bar.islands_placement, &mut self.bar.classic_placement].into_iter().flatten() {
            p.island_positions.retain(|_, v| v.is_finite());
            for v in p.island_positions.values_mut() { *v = v.clamp(0.0, 1.0); }
            let mut seen = std::collections::HashSet::new();
            p.order.retain(|i| seen.insert(*i));
        }
        if !matches!(self.general.sleep_seconds, 10 | 30 | 120) { self.general.sleep_seconds = 30; }
        for (must, at) in [(Island::RustShell, usize::MAX), (Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        if desktop && !seen.contains(&Island::Desktop) {
            self.bar.order.push(Island::Desktop);
        }
        self.bar.blur_strength = self.bar.blur_strength.min(100);
        self.look.mica_closed = self.look.mica_closed.min(100);
        self.look.mica_open = self.look.mica_open.min(100);
        self.look.mica_files = self.look.mica_files.min(100);
        self.look.mica_tasks = self.look.mica_tasks.min(100);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn free_position_roundtrips_and_sanitises_centres() {
        let mut cfg = Config::default();
        assert!(!cfg.bar.free_position);
        let order = cfg.bar.order.clone();
        cfg.bar.free_position = true;
        cfg.bar.island_positions.insert(Island::Cpu, 0.075);
        cfg.bar.island_positions.insert(Island::Status, 1.6);
        cfg.bar.island_positions.insert(Island::Memory, f32::NAN);
        cfg.repair();
        let saved = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        assert_eq!(saved.bar.island_positions, cfg.bar.island_positions);
        assert_eq!(saved.bar.island_positions[&Island::Status], 1.0);
        assert!(!saved.bar.island_positions.contains_key(&Island::Memory));
        assert_eq!(saved.bar.order, order);
        assert!(saved.bar.free_position);
    }
    #[test]
    fn blur_settings_are_independent_bounded_and_backwards_compatible() {
        let old = Config::parse("[bar]\nedge_blur = true");
        assert_eq!((old.bar.blur_strength, old.look.mica_closed, old.look.mica_open), (55, 0, 0));
        let cfg = Config::parse("[bar]\nblur_strength = 155\nblur_direction = 'inward'\n[look]\nmica_closed = 25\nmica_open = 87\nmica_tasks = 122\nmica_files = 50");
        let saved = Config::parse(&toml::to_string(&cfg).unwrap());
        assert_eq!((saved.bar.blur_direction, saved.bar.blur_strength), (BlurDirection::Inward, 100));
        assert_eq!((saved.look.mica_closed, saved.look.mica_open, saved.look.mica_files, saved.look.mica_tasks), (25, 87, 50, 100));
    }

    #[test]
    fn design_round_trip_preserves_glass_settings() {
        let mut cfg = Config::parse("[look]\nglass = 'wallpaper'\ntint = 0.47");
        assert_eq!(cfg.look.design, Design::Material);
        cfg.look.design = Design::Liquid;
        let restored = Config::parse(&toml::to_string(&cfg).unwrap());
        assert_eq!(restored.look, cfg.look);
        assert_eq!(restored.look.glass, Glass::Wallpaper);
        assert_eq!(restored.look.tint, 0.47);
    }
    use super::*;
    #[test]
    fn rustshell_island_visibility_migrates_and_keeps_its_position() {
        let mut cfg = Config::parse("[bar]\norder = ['cpu', 'rust-shell', 'status', 'pill', 'apps']");
        assert!(cfg.bar.show_rustshell);
        assert!(cfg.bar.island_visible(Island::RustShell));
        let before = cfg.bar.order.clone();
        cfg.bar.show_rustshell = false;
        cfg.repair();
        let hidden = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        assert!(!hidden.bar.island_visible(Island::RustShell));
        assert!(hidden.bar.island_visible(Island::Apps));
        assert_eq!(hidden.bar.order, before);
        cfg.bar.show_rustshell = true;
        assert!(cfg.bar.island_visible(Island::RustShell));
        assert_eq!(cfg.bar.order, before);
    }

    #[test]
    fn combined_meter_keeps_the_original_slots() {
        let mut cfg = Config::default();
        let order = cfg.bar.order.clone();
        cfg.bar.set_combined(true);
        assert!(cfg.bar.island_visible(Island::Cpu));
        assert!(!cfg.bar.island_visible(Island::Memory));
        let mut read = Config::parse(&toml::to_string(&cfg).unwrap());
        assert!(read.bar.meters_joined());
        read.bar.set_combined(false);
        assert_eq!(read.bar.order, order);
        assert!(read.bar.island_visible(Island::Memory));
        read.bar.order.retain(|i| !matches!(i, Island::Cpu | Island::Memory));
        read.bar.set_combined(true);
        assert!(read.bar.meters_joined());
    }
    #[test]
    fn classic_taskbar_is_opt_in_and_preserves_island_preferences() {
        let mut cfg = Config::parse("[bar]\nmagnify = true\nfloating_panels = false");
        assert!(!cfg.bar.classic);
        let before = cfg.bar.clone();
        cfg.bar.switch_classic(true);
        let mut saved = Config::parse(&toml::to_string(&cfg).unwrap());
        assert!(saved.bar.classic);
        saved.bar.switch_classic(false);
        assert_eq!(saved.bar.placement(), before.placement());
        assert_eq!(saved.bar.floating_panels, before.floating_panels);
        assert_eq!(saved.bar.magnify, before.magnify);
    }
    #[test]
    fn each_style_restores_its_own_positions_across_restart() {
        let mut c = Config::default();
        c.bar.free_position = true;
        c.bar.edge = Edge::Top;
        c.bar.island_positions.insert(Island::Apps, 0.25);
        c.bar.order.rotate_left(2);
        let islands = c.bar.placement();
        c.bar.switch_classic(true);
        assert!(!c.bar.free_position);
        c.bar.free_position = true;
        c.bar.edge = Edge::Bottom;
        c.bar.island_positions.insert(Island::Apps, 0.65);
        c.bar.order.rotate_right(1);
        let classic = c.bar.placement();
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(c.bar.placement(), classic);
        c.bar.switch_classic(false);
        assert_eq!(c.bar.placement(), islands);
        c.bar.switch_classic(true);
        assert_eq!(c.bar.placement(), classic);
        c.bar.switch_classic(false);
        c.bar.free_position = false;
        c.bar.switch_classic(true);
        assert!(c.bar.free_position);
    }
    #[test]
    fn legacy_classic_does_not_consume_the_saved_island_positions() {
        let mut c = Config::parse("[bar]\nclassic = true\nfree_position = true\n[bar.island_positions]\napps = 0.25");
        assert!(c.bar.classic && !c.bar.free_position);
        c.bar.switch_classic(false);
        assert!(c.bar.free_position);
        assert_eq!(c.bar.island_positions[&Island::Apps], 0.25);
    }
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn desktop_island_migrates_once_and_remembers_position_and_visibility() {
        let mut c = Config::parse("[bar]\norder = ['status', 'apps']");
        assert_eq!(c.bar.order.last(), Some(&Island::Desktop));
        c.bar.order.rotate_right(1);
        assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).bar.order, c.bar.order);
        c.bar.show_desktop = false;
        c.repair();
        assert!(!Config::parse(&toml::to_string(&c).unwrap()).bar.order.contains(&Island::Desktop));
    }
    #[test]
    fn tool_shortcuts_upgrade_and_save_independently() {
        let mut c = Config::parse("[general]\nwin_key = false\nalt_tab = false");
        assert!(c.general.win_e && c.general.task_manager_key);
        for enabled in [false, true] {
            c.general.win_e = enabled;
            c.general.task_manager_key = !enabled;
            let g = Config::parse(&toml::to_string_pretty(&c).unwrap()).general;
            assert_eq!((g.win_e, g.task_manager_key), (enabled, !enabled));
            assert!(!g.win_key && !g.alt_tab);
        }
    }

    #[test]
    fn preview_defaults_and_persistence() {
        let c = Config::parse("[general]\nsleep_seconds = 0");
        assert!(c.general.auto_sleep && !c.general.updates && !c.general.auto_update && !c.feeds.clipboard);
        assert_eq!(c.general.sleep_seconds, 30);
        let c = Config::parse("[general]\nauto_sleep = false\nsleep_seconds = 120");
        let read = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(!read.general.auto_sleep);
        assert!(!read.general.greeting);
        let glass = Config::parse("[look]\nglass = 'clear'");
        assert_eq!(glass.look.glass, Glass::Clear);
        assert!(Config::parse("[general]\ngreeting = true").general.greeting);
        assert_eq!(read.general.sleep_seconds, 120);
    }
    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
