//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::agents::Maker;
use crate::color::Color;
use crate::feeds::Town;
use crate::stash::Stash;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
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

choice!(
    /// Where on the screen the bar is. At the left and the right it stands upright.
    Edge { Bottom, Top, Left, Right }
);
choice!(BlurDirection { Edge, Inward });
choice!(BarSearch { Off, Icon, Short, Long });
choice!(EdgeGap { Normal, Small, Large });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// An app with several windows: a click goes to the next one, shows all to choose from, or each has its own icon.
    Several { Next, Show, Apart }
);
choice!(
    /// Which apps show their windows while somebody points at them.
    Previews { Always, Several, Never }
);
choice!(
    /// What is under the icon of an open app. Without marks there is still one when the app wants attention.
    Marks { Dots, Lines, None }
);
choice!(
    /// What the wheel does over an app of the bar: nothing, go through its windows, or change how loud it is.
    Wheel { Nothing, Windows, Volume }
);
choice!(
    /// Where on the bar an island is: in the row in the middle of the screen, or in one of those at its ends.
    Zone { Middle, Left, Right }
);
choice!(
    /// Ready-made places for the islands: all in the middle, or Start and the apps on the left and the clock on the right.
    Layout { Middle, Windows }
);
choice!(
    /// Whether the bar lies on one strip of glass from side to side: never, while a window fills the screen, or always.
    Backing { Off, Filled, Always }
);
choice!(
    /// Where Alt+Tab opens.
    SwitcherAt { Middle, Bar }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which screens tell about something new: all with a bar, the main one, or the one that is worked on.
    TellOn { All, Main, Used }
);
choice!(
    /// The corner of the screen where notifications have a card of their own, if any.
    Corner { Off, TopLeft, TopRight, BottomLeft, BottomRight }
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
    /// How much of the AI limits the bar shows: only rings, one inside the other or side by side, or also numbers, with symbols or names.
    Detail { Rings, Apart, Numbers, Marks, Names }
);
choice!(
    /// Which news of the agents in a program the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Showing { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Design { Material, Liquid });
choice!(MaterialBlur { Off, Light, Medium });
choice!(Glass { Live, Clear, Wallpaper, Solid });
choice!(
    /// What the island of the graphics card tells.
    GpuShows { Load, Memory, Temperature }
);
choice!(
    /// How much the meters say: all, a ring with one number, or only the number.
    Meters { Full, Compact, Number }
);
choice!(
    /// What the pill shows while nothing is going on. `Weather` is the date until there is a forecast. `Nothing`: the pill is not on
    /// the bar until there is something to say.
    AtRest { Greeting, Date, Weather, Words, Dot, Nothing }
);
choice!(
    /// How the virtual desktops look on their island.
    Desks { Dots, Numbers }
);
choice!(
    /// What the wheel does over the bar: change the volume, over the pill and the status, or go to another virtual desktop.
    Scrolling { Volume, Desktops }
);
choice!(
    /// When the status island names the language of the keyboard. `Auto`: when there is something to choose from.
    Shows { Auto, Always, Never }
);
choice!(
    /// What the status island shows, unless it is hidden. The microphone and the camera only while they are in use.
    Symbol { Clock, Weather, Network, Sound, Battery, Microphone, Camera }
);
choice!(
    /// When the battery has its percentage next to it.
    Percentage { Always, Low, Never }
);
choice!(
    /// The date on the bar: `Thu 14`, the short one of Windows, or that one with the day of the week in front.
    DateShows { Day, Windows, Full, Off }
);
choice!(
    /// The thin line around the glass.
    Border { Normal, Clear, Off }
);
choice!(Theme { Dark, Light, Auto });
choice!(
    /// Whether things move: as Windows is told to, in any case, or not at all.
    Animations { Windows, On, Off }
);
choice!(MotionStyle { Springy, Calm });
choice!(
    /// Whether to go easy on the battery: while Windows does, in any case, or never.
    Saving { Windows, Always, Never }
);
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(
    /// The day a week begins with. `Auto`: the one Windows has for the region.
    Week { Auto, Monday, Saturday, Sunday }
);
choice!(
    /// The calendars a day can be shown in. `Off` is only for the second one.
    Calendar { Off, Gregorian, Persian, Islamic, Hebrew, Chinese, Vietnamese, Korean }
);
impl Calendar {
    /// Those whose months can be the ones on show.
    pub const MAIN: [Self; 4] = [Self::Gregorian, Self::Persian, Self::Islamic, Self::Hebrew];
}
choice!(Units { Celsius, Fahrenheit });
choice!(
    /// How Start shows all apps: as tiles, or as a list under letters.
    AppsAs { Grid, List }
);
choice!(
    /// Where Start opens: out of the pill, in the middle of the screen, or at its button.
    StartAt { Pill, Middle, Button }
);
choice!(
    /// What the Start button looks like. `Picture`: the one chosen for it under `icons`.
    StartButton { Smooth, Squares, Picture, Hidden }
);
choice!(StartSize { Small, Normal, Large });
choice!(Engine { Google, DuckDuckGo, Bing, Brave, Qwant, Startpage, Ecosia, Kagi, Own });

impl Engine {
    /// Those with an address of their own.
    pub const KNOWN: [(Engine, &str, &str); 8] = [
        (Engine::Google, "Google", "https://www.google.com/search?q=%s"),
        (Engine::DuckDuckGo, "DuckDuckGo", "https://duckduckgo.com/?q=%s"),
        (Engine::Bing, "Bing", "https://www.bing.com/search?q=%s"),
        (Engine::Brave, "Brave", "https://search.brave.com/search?q=%s"),
        (Engine::Qwant, "Qwant", "https://www.qwant.com/?q=%s"),
        (Engine::Startpage, "Startpage", "https://www.startpage.com/do/search?q=%s"),
        (Engine::Ecosia, "Ecosia", "https://www.ecosia.org/search?q=%s"),
        (Engine::Kagi, "Kagi", "https://kagi.com/search?q=%s"),
    ];
}

/// The site of an address to search with, which has `%s` where the words go.
pub fn site(address: &str) -> Option<&str> {
    let rest = address.strip_prefix("https://").or_else(|| address.strip_prefix("http://"))?;
    let (host, path) = rest.split_at(rest.find(['/', '?', '#'])?);
    let plain = |s: &str| !s.contains(|c: char| c.is_whitespace() || c.is_control());
    (!host.is_empty() && !host.contains(['%', '@']) && path.contains("%s") && plain(rest)).then(|| host.strip_prefix("www.").unwrap_or(host))
}

impl SearchCfg {
    /// What searches the web, and its address for `q`. Without a usable address of one's own it is the first of the known ones.
    pub fn web(&self, q: &str) -> (&str, String) {
        let known = Engine::KNOWN.iter().find(|k| k.0 == self.engine).map(|k| (k.1, k.2));
        let own = || site(&self.own).map(|name| (name, self.own.as_str()));
        let (name, address) = known.or_else(own).unwrap_or((Engine::KNOWN[0].1, Engine::KNOWN[0].2));
        (name, address.replace("%s", &crate::search::encode(q)))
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
    Gpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    Desktops,
    #[serde(alias = "desktop")]
    ShowDesktop,
}

impl Island {
    #[allow(non_upper_case_globals)]
    pub const Desktop: Island = Island::ShowDesktop;
    pub const ALL: &'static [Island] = &[
        Island::RustShell,
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Gpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::Desktops,
        Island::ShowDesktop,
    ];
    /// Those that measure the computer.
    pub fn meter(self) -> bool {
        matches!(self, Island::Memory | Island::Cpu | Island::Gpu | Island::Disk | Island::Network)
    }
    /// Essential islands take priority when fitting the bar, even though users may hide them.
    pub fn fixed(self) -> bool {
        matches!(self, Island::RustShell | Island::Pill | Island::Apps | Island::Status)
    }
}

/// A tile of quick settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tile {
    Network,
    Bluetooth,
    Sound,
    Power,
    Vpn,
    Quiet,
    Focus,
    Theme,
    Screenshot,
    ColourPicker,
    NightLight,
    DarkMode,
    Airplane,
    Hotspot,
    BatterySaver,
    Microphones,
    Cast,
    Project,
    Accessibility,
}

impl Tile {
    pub const ALL: &'static [Tile] = &[
        Tile::Network,
        Tile::Bluetooth,
        Tile::Sound,
        Tile::Power,
        Tile::Vpn,
        Tile::Quiet,
        Tile::Focus,
        Tile::Theme,
        Tile::Screenshot,
        Tile::ColourPicker,
        Tile::NightLight,
        Tile::DarkMode,
        Tile::Airplane,
        Tile::Hotspot,
        Tile::BatterySaver,
        Tile::Microphones,
        Tile::Cast,
        Tile::Project,
        Tile::Accessibility,
    ];
    /// The wide ones come first, and also say how things stand.
    pub fn wide(self) -> bool {
        matches!(self, Tile::Network | Tile::Bluetooth | Tile::Sound | Tile::Power | Tile::Vpn)
    }
}

/// A list without the names that this version does not know. They come from a newer one, or are typos.
fn known<'a, D: Deserializer<'a>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<toml::Value>::deserialize(d)?.into_iter().filter_map(|v| v.try_into().ok()).collect())
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub switcher: Switcher,
    pub quick: QuickCfg,
    pub status: Status,
    pub pill: PillCfg,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub tools: Tools,
}

/// Something of Windows another program can stand in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    TaskManager,
    Files,
    Settings,
}
/// Those programs. Empty is the one of Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tools {
    pub task_manager: String,
    pub file_manager: String,
    /// Gets the address of the page, such as `ms-settings:display`.
    pub settings: String,
}
impl Tools {
    pub fn slot(&mut self, t: Tool) -> &mut String {
        match t {
            Tool::TaskManager => &mut self.task_manager,
            Tool::Files => &mut self.file_manager,
            Tool::Settings => &mut self.settings,
        }
    }
    /// The path of the program that was chosen. "Copy as path" puts quotes around it.
    pub fn chosen(&self, t: Tool) -> Option<&str> {
        let p = match t {
            Tool::TaskManager => &self.task_manager,
            Tool::Files => &self.file_manager,
            Tool::Settings => &self.settings,
        };
        Some(p.trim().trim_matches('"').trim()).filter(|p| !p.is_empty())
    }
}
impl Tool {
    /// Whose work it is to open this, and the words the program gets for it.
    pub fn of(target: &str, folder: bool) -> Option<(Tool, String)> {
        let low = target.to_lowercase();
        if low.starts_with("ms-settings:") {
            return Some((Tool::Settings, target.to_owned()));
        }
        match low.rsplit('\\').next() {
            Some("taskmgr.exe") => Some((Tool::TaskManager, String::new())),
            Some("explorer.exe") => Some((Tool::Files, String::new())),
            // After a single backslash the quote would belong to the path, as in "D:\".
            _ if folder => Some((Tool::Files, format!("\"{target}{}\"", if target.ends_with('\\') { "\\" } else { "" }))),
            _ => None,
        }
    }
}

/// Up to 0.6 there were four sizes, and they had names.
fn percent<'a, D: serde::Deserializer<'a>>(d: D) -> Result<f32, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Size {
        Number(f32),
        Name(String),
    }
    Ok(match Size::deserialize(d)? {
        Size::Number(n) => n,
        Size::Name(n) if n == "small" => 88.0,
        Size::Name(n) if n == "large" => 114.0,
        Size::Name(n) if n == "larger" => 130.0,
        Size::Name(_) => 100.0,
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub auto_sleep: bool,
    pub greeting: bool,
    pub sleep_seconds: u64,
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    /// Of everything Smooth shows, in per cent.
    #[serde(deserialize_with = "percent")]
    pub size: f32,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub win_e: bool,
    pub task_manager_key: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Win+S opens our search, not that of Windows.
    pub search_key: bool,
    pub clock: Clock,
    pub week: Week,
    /// What months, days and years are counted by.
    pub calendar: Calendar,
    /// Another one, whose days stand below those of the month.
    pub second_calendar: Calendar,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    /// Automatic installation is an explicit opt-in on this PC.
    pub auto_update: bool,
}

/// Alt+Tab, unless it is left to Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Switcher {
    pub place: SwitcherAt,
    /// Pointing at a window does not choose it.
    pub by_click: bool,
    /// Leave out the windows on other screens.
    pub this_screen: bool,
    /// Alt and the key above Tab goes through the windows of the app in front.
    pub same_app: bool,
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
    /// How dark the shadows are, in per cent. At 0 there are none.
    pub shadows: f32,
    /// How round the corners of islands and panels are, in per cent. At 0 they are square.
    pub corners: f32,
    pub border: Border,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub animations: Animations,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub saving: Saving,
    pub album_colour: bool,
}

/// Positions are remembered separately for the island and continuous taskbar styles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarPlacement {
    pub edge: Edge,
    pub free_position: bool,
    pub order: Vec<Island>,
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    pub island_positions: BTreeMap<Island, f32>,
}
impl Default for BarPlacement {
    fn default() -> Self {
        Self { edge: Edge::Bottom, free_position: false, order: vec![], left: vec![], right: vec![], island_positions: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    /// A continuous, edge-to-edge taskbar; island order remains saved independently.
    pub classic: bool,
    pub edge: Edge,
    /// The islands in the middle, and those at the two ends of the screen, each from left to right. None is there twice.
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
    /// Include the graphics card in the joined CPU and memory island.
    pub gpu_in_group: bool,
    /// Explicit ordering after a drag, independent of which apps are pinned.
    pub app_order: Vec<String>,
    pub show_desktop: bool,
    /// Whether the quick RustShell controls island is drawn. Its position stays saved.
    pub show_rustshell: bool,
    /// Explicitly hidden essential islands retain their saved position and tray pins.
    pub hidden_islands: Vec<Island>,
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    /// Neither islands nor apps can be dragged to another place.
    pub locked: bool,
    pub all_screens: bool,
    /// What is different on single screens, by a name that stays the same when the computer starts again.
    pub screens: BTreeMap<String, OnScreen>,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// The edge lights up under the pointer that calls the bar.
    pub edge_glow: bool,
    /// A thin line stays at the edge while the bar is hidden.
    pub line: bool,
    /// It comes out while a program wants the user.
    pub on_alert: bool,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// How far the bar is from the edge of the screen, in units of the interface.
    pub distance: f32,
    pub backing: Backing,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    /// How many times its size an icon has under the pointer.
    pub growth: f32,
    /// Icons hop on a click, while an app starts and when it wants attention.
    pub hop: bool,
    /// Icons that are full squares, such as those of many games, get round corners.
    pub round_icons: bool,
    /// Behind the apps.
    pub recycle_bin: bool,
    pub middle_click_closes: bool,
    pub several: Several,
    pub wheel: Wheel,
    pub marks: Marks,
    /// So many apps that were used lately stay at the end.
    pub recent: u8,
    /// Their titles next to the icons, when each window has its own.
    pub titles: bool,
    pub labels: bool,
    /// The menu of an app has what the app offers there: recent folders, things to do.
    pub jumps: bool,
    /// The numbers and small pictures programs put on their icons, such as unread messages.
    pub badges: bool,
    pub previews: Previews,
    /// Show a window whole while pointing at its preview.
    pub peek: bool,
    pub meters: Meters,
    pub disk: DiskShows,
    /// Which drive the disk island is about, by its letter. Empty is the first one, `all` all of them together.
    pub drive: String,
    /// The id of the network adapter to measure. Empty is the one that leads to the internet.
    pub adapter: String,
    /// Speeds as those who sell connections tell them, in bits.
    pub bits: bool,
    pub desktops: Desks,
    pub scrolling: Scrolling,
    pub gpu: GpuShows,
    /// The name of the graphics card to measure. Empty is the busiest one.
    pub card: String,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    /// Apps whose windows are shown even if they ask to be left out.
    pub always_show: Vec<String>,
    pub icons: BTreeMap<String, String>,
    /// The profiles of browsers among the pins and `hidden_apps`, for when they have no window to ask.
    pub profiles: BTreeMap<String, Profile>,
    /// Start follows the bar until its first edit.
    pub start_button: StartButton,
    pub start_pins: Option<crate::start::StartPins>,
    /// Persistent notification icon identities, in the order they were pinned: `guid:…`, or what `tray_key` says.
    pub tray_pins: Vec<String>,
    /// The others the way somebody has put them. New ones come last.
    pub tray_order: Vec<String>,
    /// Apps that are brought back by their icon in the notification area while they have no window. Starting them again would
    /// give a second one.
    pub by_tray: Vec<String>,
    /// Those that nobody wants to see.
    pub tray_hidden: Vec<String>,
    /// An arrow next to the pinned ones opens the others, instead of the quick settings.
    pub tray_arrow: bool,
}

/// Where a screen differs from the others. What is not said here follows the settings for all of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnScreen {
    /// There is no bar on it.
    pub off: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide: Option<Hide>,
    /// Islands that are left out there.
    pub without: Vec<Island>,
    /// Independently saved free positions for the island layout on this monitor.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub islands_positions: BTreeMap<Island, f32>,
    /// The same for the continuous taskbar layout.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub classic_positions: BTreeMap<Island, f32>,
}

impl Bar {
    fn placement(&self) -> BarPlacement {
        BarPlacement { edge: self.edge, free_position: self.free_position, order: self.order.clone(), left: self.left.clone(), right: self.right.clone(), island_positions: self.island_positions.clone() }
    }

    /// The enabled widgets stay shared; their positions and ordering do not.
    pub fn switch_classic(&mut self, classic: bool) {
        if self.classic == classic { return; }
        let current = self.placement();
        if self.classic { self.classic_placement = Some(current); }
        else { self.islands_placement = Some(current); }
        let target = if classic { &self.classic_placement } else { &self.islands_placement };
        let mut next = target.clone().unwrap_or_else(|| BarPlacement { edge: self.edge, order: self.order.clone(), left: self.left.clone(), right: self.right.clone(), ..Default::default() });
        let enabled: Vec<_> = self.islands().collect();
        for row in [&mut next.left, &mut next.right, &mut next.order] { row.retain(|i| enabled.contains(i)); }
        for i in enabled {
            if !next.left.contains(&i) && !next.right.contains(&i) && !next.order.contains(&i) { next.order.push(i); }
        }
        self.classic = classic;
        self.edge = next.edge;
        self.free_position = next.free_position;
        self.order = next.order;
        self.left = next.left;
        self.right = next.right;
        self.island_positions = next.island_positions;
    }

    pub const ALL_DRIVES: &'static str = "all";
    /// The drives the disk island is about. One that is not there may come back; until then it is the first.
    pub fn drives<'a, T>(&self, all: &'a [T], letter: impl Fn(&T) -> char) -> &'a [T] {
        let one = |d: &T| self.drive.len() == 1 && self.drive.starts_with(letter(d));
        match all.iter().find(|d| one(d)) {
            Some(d) => std::slice::from_ref(d),
            None if self.drive == Self::ALL_DRIVES => all,
            None => &all[..all.len().min(1)],
        }
    }
    /// Which of the screens have a bar, by their place in the list; the main one comes first in it. There is always a
    /// bar, for without any nobody could get to the settings, and which screens are connected changes.
    pub fn bars(&self, all: &[&str]) -> Vec<usize> {
        let on = |k: &str| self.all_screens && self.screens.get(k).is_none_or(|s| !s.off);
        let v: Vec<usize> = (0..all.len()).filter(|n| on(all[*n])).collect();
        if v.is_empty() {
            (0..all.len().min(1)).collect()
        } else {
            v
        }
    }
    /// Give a screen a bar or take it away. The last one stays.
    pub fn toggle_screen(&mut self, screen: &str, all: &[&str]) {
        let on = self.bars(all);
        // One that only stood in for the others has a bar of its own from here on.
        for n in &on {
            self.on_screen(all[*n], |s| s.off = false);
        }
        let has = on.iter().any(|n| all[*n] == screen);
        self.on_screen(screen, |s| s.off = has && on.len() > 1);
    }
    /// Change what is different on one screen. Nothing is kept of a screen that is like all the others.
    pub fn on_screen(&mut self, screen: &str, f: impl FnOnce(&mut OnScreen)) {
        let mut s = self.screens.remove(screen).unwrap_or_default();
        f(&mut s);
        if s != OnScreen::default() {
            self.screens.insert(screen.to_owned(), s);
        }
    }
    /// The position map of an active layout on one monitor. Older global settings
    /// remain the fallback until a monitor receives explicit positions of its own.
    pub fn positions_on(&self, screen: &str) -> &BTreeMap<Island, f32> {
        self.screens.get(screen)
            .map(|s| if self.classic { &s.classic_positions } else { &s.islands_positions })
            .filter(|p| !p.is_empty())
            .unwrap_or(&self.island_positions)
    }
    /// Save only this monitor's active layout. An empty map restores the global fallback.
    pub fn save_positions_on(&mut self, screen: &str, mut positions: BTreeMap<Island, f32>) {
        positions.retain(|_, v| v.is_finite());
        for v in positions.values_mut() { *v = v.clamp(0.0, 1.0); }
        if screen.is_empty() {
            self.island_positions = positions;
        } else {
            let classic = self.classic;
            self.on_screen(screen, |s| {
                if classic { s.classic_positions = positions; }
                else { s.islands_positions = positions; }
            });
        }
    }
    pub fn hide_on(&self, screen: &str) -> Hide {
        self.screens.get(screen).and_then(|s| s.hide).unwrap_or(self.hide)
    }
    /// Whether an island that is on the bar is on that of this screen too.
    pub fn is_on(&self, i: Island, screen: &str) -> bool {
        self.screens.get(screen).is_none_or(|s| !s.without.contains(&i))
    }
    /// The rows of the bar, in the order in which they are on the screen.
    pub const ZONES: [Zone; 3] = [Zone::Left, Zone::Middle, Zone::Right];
    pub fn row(&self, z: Zone) -> &Vec<Island> {
        match z {
            Zone::Left => &self.left,
            Zone::Middle => &self.order,
            Zone::Right => &self.right,
        }
    }
    fn row_mut(&mut self, z: Zone) -> &mut Vec<Island> {
        match z {
            Zone::Left => &mut self.left,
            Zone::Middle => &mut self.order,
            Zone::Right => &mut self.right,
        }
    }
    /// Every island that is switched on, from left to right.
    pub fn islands(&self) -> impl Iterator<Item = Island> + '_ {
        Self::ZONES.into_iter().flat_map(|z| self.row(z).iter().copied())
    }
    /// Which row an island is in, if it is on the bar at all.
    pub fn zone(&self, i: Island) -> Option<Zone> {
        Self::ZONES.into_iter().find(|z| self.row(*z).contains(&i))
    }
    /// Show an island in that row, or take it off the bar. A new one joins on the side of the middle, so that
    /// whatever is in the corner stays there. Only the button for the desktop belongs into the corner itself.
    pub fn put(&mut self, i: Island, to: Option<Zone>) {
        if i == Island::ShowDesktop { self.show_desktop = to.is_some(); }
        if i == Island::RustShell {
            self.show_rustshell = to.is_some();
            // Hide the quick-control island without discarding the user's position.
            if to.is_none() { return; }
        }
        if i.fixed() && i != Island::RustShell || i == Island::Tray || i == Island::Cpu && self.meters_joined() {
            self.hidden_islands.retain(|x| *x != i);
            if to.is_none() {
                self.hidden_islands.push(i);
                return;
            }
        }
        if i == Island::Cpu && to.is_some() { self.hidden_islands.retain(|x| *x != i); }
        if self.zone(i) == to {
            return;
        }
        for z in Self::ZONES {
            self.row_mut(z).retain(|x| *x != i);
        }
        let Some(z) = to else { return };
        let row = self.row_mut(z);
        row.insert(if z == Zone::Right && i != Island::ShowDesktop { 0 } else { row.len() }, i);
    }
    /// Move an island into a row, behind another one there, or to its beginning.
    pub fn move_to(&mut self, i: Island, to: Zone, after: Option<Island>) {
        for z in Self::ZONES {
            self.row_mut(z).retain(|x| *x != i);
        }
        let row = self.row_mut(to);
        let at = after.and_then(|a| row.iter().position(|x| *x == a)).map_or(0, |n| n + 1);
        row.insert(at, i);
    }
    /// Which of the ready-made layouts this is, in whatever order the islands are.
    pub fn layout(&self) -> Option<Layout> {
        if self.left.is_empty() && self.right.iter().all(|i| *i == Island::ShowDesktop) {
            return Some(Layout::Middle);
        }
        let at = [Island::Apps, Island::Pill, Island::Status].map(|i| self.zone(i));
        (at == [Some(Zone::Left), Some(Zone::Middle), Some(Zone::Right)]).then_some(Layout::Windows)
    }
    /// Put the islands that are there into the places of a ready-made layout. Nothing changes if it is this one already.
    pub fn arrange(&mut self, to: Layout) {
        if self.layout() == Some(to) {
            return;
        }
        use Island::*;
        let is = |i: &Island| self.zone(*i).is_some();
        let widgets = || self.islands().filter(|i| !i.fixed() && !matches!(i, Tray | ShowDesktop));
        let status = [Tray, Status].into_iter().filter(is);
        (self.left, self.order, self.right) = match to {
            Layout::Middle => {
                // As at the beginning: the limits come after the apps, all the others before the clock.
                let row = widgets().filter(|i| *i != Ai).chain([RustShell]).chain(status).chain([Pill, Apps]).chain(widgets().filter(|i| *i == Ai));
                (vec![], row.collect(), [ShowDesktop].into_iter().filter(is).collect())
            }
            Layout::Windows => (vec![Apps], vec![RustShell, Pill], widgets().chain(status).chain([ShowDesktop].into_iter().filter(is)).collect()),
        };
    }
    /// The islands of the beginning in their places. What was pinned to the bar stays pinned.
    pub fn reset_layout(&mut self) {
        let new = Bar::default();
        (self.left, self.order, self.right) = (new.left, new.order, new.right);
        self.show_desktop = new.show_desktop;
        self.hidden_islands.clear();
        self.place_tray();
        for s in self.screens.values_mut() {
            s.without.clear();
        }
    }
    /// Whether there is something for the island of the tray.
    pub fn has_tray(&self) -> bool {
        self.tray_arrow || !self.tray_pins.is_empty()
    }
    /// What is pinned needs an island. It starts next to the clock, wherever that is.
    pub fn place_tray(&mut self) {
        if self.zone(Island::Tray).is_none() && self.has_tray() {
            let row = self.row_mut(self.zone(Island::Status).unwrap_or_default());
            let at = row.iter().position(|i| *i == Island::Status).unwrap_or(0);
            row.insert(at, Island::Tray);
        }
    }
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.drop_tray(key, &TrayDrop::Pin(None));
        }
    }
    pub fn toggle_tray_hidden(&mut self, key: &str) {
        if self.tray_hidden.iter().any(|k| k == key) {
            self.tray_hidden.retain(|k| k != key);
        } else {
            self.tray_pins.retain(|k| k != key);
            self.tray_hidden.push(key.to_owned());
        }
    }
    /// What letting go of a dragged tray icon does to the pins. The order in the panels is up to `tray_order`.
    pub fn drop_tray(&mut self, key: &str, to: &TrayDrop) {
        match to {
            TrayDrop::Keep | TrayDrop::Among(_) => return,
            TrayDrop::Pin(Some(before)) if before == key => return,
            _ => self.tray_pins.retain(|k| k != key),
        }
        if let TrayDrop::Pin(before) = to {
            let at = before.as_ref().and_then(|b| self.tray_pins.iter().position(|k| k == b)).unwrap_or(self.tray_pins.len());
            self.tray_pins.insert(at, key.to_owned());
            self.tray_hidden.retain(|k| k != key);
            self.place_tray();
        }
    }
    fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        // Who puts an island at one end by hand need not take it out of the middle.
        for z in [Zone::Left, Zone::Right, Zone::Middle] {
            self.row_mut(z).retain(|i| seen.insert(*i));
        }
        for (must, at) in [(Island::Pill, self.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX), (Island::RustShell, usize::MAX)] {
            if !seen.contains(&must) {
                self.order.insert(at.min(self.order.len()), must);
            }
        }
        let mut hidden = std::collections::HashSet::new();
        let combined = self.meters_joined();
        self.hidden_islands.retain(|i| (i.fixed() && *i != Island::RustShell || *i == Island::Tray || *i == Island::Cpu && combined) && hidden.insert(*i));
        for s in self.screens.values_mut() {
            let mut hidden = std::collections::HashSet::new();
            s.without.retain(|i| hidden.insert(*i));
            for p in [&mut s.islands_positions, &mut s.classic_positions] {
                p.retain(|_, v| v.is_finite());
                for v in p.values_mut() { *v = v.clamp(0.0, 1.0); }
            }
        }
        self.screens.retain(|_, s| *s != OnScreen::default());
        let (pins, hidden, start) = (&self.pins, &self.hidden_apps, &self.start_pins);
        self.profiles.retain(|id, _| pins.iter().flatten().chain(hidden).any(|p| p == id) || start.as_ref().is_some_and(|s| s.contains(id)));
        for keys in [&mut self.tray_pins, &mut self.tray_order, &mut self.tray_hidden] {
            let mut seen = std::collections::HashSet::new();
            *keys = keys.iter().map(|k| lasting(k)).filter(|k| seen.insert(k.clone())).collect();
        }
        self.tray_hidden.retain(|k| !self.tray_pins.contains(k));
        self.distance = if self.distance.is_finite() { self.distance.clamp(0.0, Bar::DISTANCE_MAX).round() } else { 8.0 };
        self.growth = if self.growth.is_finite() { self.growth.clamp(Bar::GROWTH_MIN, Bar::GROWTH_MAX) } else { 1.4 };
        self.recent = self.recent.min(Bar::RECENT_MAX);
        self.icon_size = if self.icon_size.is_finite() { self.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
    }
}

/// How a tray icon without a GUID is remembered: by its owner, such as `app:chat`, and the number it has there. Some programs take
/// the handle of a window or an address in memory for that number, and have another one after every start. Nobody counts that
/// far, so a large number is left out.
pub fn tray_key(owner: &str, number: u32) -> String {
    if number > 0xFFFF {
        format!("{owner}:any")
    } else {
        format!("{owner}:{number}")
    }
}
/// The same for one that was written down with such a number.
fn lasting(key: &str) -> String {
    let named = !key.starts_with("guid:");
    key.rsplit_once(':').filter(|_| named).and_then(|(owner, n)| Some(tray_key(owner, n.parse().ok()?))).unwrap_or_else(|| key.into())
}

/// Where a tray icon on the pointer would go.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TrayDrop {
    /// Letting go changes nothing.
    #[default]
    Keep,
    /// Onto the bar, before that pin or last.
    Pin(Option<String>),
    /// Off the bar.
    Out,
    /// In a panel, to the place of that one.
    Among(String),
}

/// A browser as one of its profiles, in the words of the windows of that profile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// The browser.
    pub app: String,
    pub name: String,
    /// The file of its icon, if it has one.
    pub icon: String,
    /// The command line that opens a window of this profile.
    pub command: String,
}

impl Profile {
    /// The program that opens it, and what to tell it.
    pub fn start(&self) -> (String, String) {
        crate::removal::split(&self.command, |p| Path::new(p).is_file())
    }
}

impl Bar {
    pub fn meters_joined(&self) -> bool {
        self.combine_meters && self.zone(Island::Cpu).is_some() && self.zone(Island::Memory).is_some()
    }

    pub fn gpu_joined(&self) -> bool { self.meters_joined() && self.gpu_in_group }

    pub fn set_combined(&mut self, on: bool) {
        let hidden = self.hidden_islands.contains(&Island::Cpu);
        self.combine_meters = on;
        if !on && hidden { self.hidden_islands.retain(|i| *i != Island::Cpu); self.put(Island::Cpu, None); }
        if on {
            for i in [Island::Cpu, Island::Memory] {
                if self.zone(i).is_none() {
                    let at = self.order.iter().position(|k| matches!(k, Island::Cpu | Island::Memory)).unwrap_or(0);
                    self.order.insert(at, i);
                }
            }
        }
    }

    pub fn island_visible(&self, island: Island) -> bool {
        if self.hidden_islands.contains(&island) { return false; }
        match island {
            Island::RustShell => self.show_rustshell,
            Island::ShowDesktop => self.show_desktop,
            Island::Memory => !self.meters_joined(),
            Island::Gpu => !self.gpu_joined(),
            _ => true,
        }
    }
    pub const DISTANCE_MAX: f32 = 24.0;
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const GROWTH_MIN: f32 = 1.1;
    pub const GROWTH_MAX: f32 = 1.8;
    pub const RECENT_MAX: u8 = 5;

    /// Whether panels open beside the bar and leave the islands where they are. Next to an upright one they always do: most
    /// are so high that hardly an island would keep its place.
    pub fn floats(&self) -> bool {
        self.floating_panels || self.edge.upright()
    }
    /// How far an icon really grows: big ones have less room before they lie on their neighbours.
    pub fn grows(&self) -> f32 {
        self.growth.min(47.0 / self.icon_size)
    }
}

/// What the island with the clock shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub seconds: bool,
    pub date: DateShows,
    /// The date goes below the time.
    pub two_lines: bool,
    /// A click on the clock opens the calendar, and not all that the pill has.
    pub calendar: bool,
    pub hidden: Vec<Symbol>,
    pub battery_percent: Percentage,
    /// A ring for the battery of each Bluetooth device that is connected.
    pub devices: bool,
    pub keyboard: Shows,
    /// The pill names the new language when it changes.
    pub keyboard_pill: bool,
}
impl Status {
    /// With so much left a battery is low.
    pub const LOW: u8 = 20;
    pub fn shows(&self, s: Symbol) -> bool {
        !self.hidden.contains(&s)
    }
    pub fn show(&mut self, s: Symbol, on: bool) {
        self.hidden.retain(|x| *x != s);
        if !on {
            self.hidden.push(s);
        }
    }
    /// Is the language of the keyboard worth a place, with these layouts to choose from? One that writes in two ways is
    /// enough.
    pub fn names_keyboard(&self, layouts: &[isize]) -> bool {
        match self.keyboard {
            Shows::Auto => layouts.len() > 1 || layouts.iter().any(|l| crate::keyboard::writes_two_ways(*l)),
            Shows::Always => true,
            Shows::Never => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PillCfg {
    pub at_rest: AtRest,
    /// For `AtRest::Words`. Empty: the greeting.
    pub words: String,
    /// Show the brightness, and not the bubble of Windows.
    pub brightness: bool,
    /// Caps Lock, Num Lock and another sound output show for a moment.
    pub changes: bool,
    pub music: bool,
    /// Players whose music it leaves out, by the names Windows has for them.
    pub quiet: Vec<String>,
    /// Keys for the music while it is pointed at.
    pub keys: bool,
    /// A line that shows how far the song is.
    pub progress: bool,
    /// A click on the music opens the player alone, not all of Home.
    pub player: bool,
    /// The words of the song, line by line. They come from the internet.
    pub lyrics: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickCfg {
    /// Those that are shown, in their order.
    #[serde(deserialize_with = "known")]
    pub tiles: Vec<Tile>,
    /// Write on the sliders how far they are.
    pub percent: bool,
    /// The brightness slider sets every screen, and not only the one it is on.
    pub all_screens: bool,
    /// Play the sound of Windows when the volume slider is let go.
    pub chime: bool,
    /// What can be pulled out, while there is something.
    pub drives: bool,
}

impl QuickCfg {
    pub fn toggle(&mut self, t: Tile) {
        if self.tiles.contains(&t) {
            self.tiles.retain(|x| *x != t);
        } else {
            self.tiles.push(t);
        }
    }
    /// Change places with the one before or after it. Wide ones and small ones stand apart.
    pub fn step(&mut self, t: Tile, back: bool) {
        let alike: Vec<usize> = (0..self.tiles.len()).filter(|i| self.tiles[*i].wide() == t.wide()).collect();
        let Some(n) = alike.iter().position(|i| self.tiles[*i] == t) else { return };
        if let Some(to) = if back { n.checked_sub(1) } else { Some(n + 1) }.and_then(|m| alike.get(m)) {
            self.tiles.swap(alike[n], *to);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    /// The pill shows a new song for a moment, whatever else it has to say.
    pub new_songs: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
    /// The break that starts by itself afterwards; 0 for none.
    pub break_minutes: i64,
    /// Minutes on the two buttons for a timer.
    pub timers: [i64; 2],
    /// So many minutes before an event the pill tells; 0 for never.
    pub remind_minutes: i64,
    /// Ring when a timer ends, instead of a short sound.
    pub ring: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
    /// How clean the air is, too.
    pub air: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    /// The address of a search of one's own, with `%s` in it.
    pub own: String,
    pub files: bool,
    /// Ask the program Everything for them while it is running.
    pub everything: bool,
    /// The Windows key and the button open the Start menu of Windows.
    pub windows_start: bool,
    pub start_at: StartAt,
    pub start_size: StartSize,
    pub pinned: bool,
    pub recent: bool,
    /// Buttons for the user's own folders at the bottom of Start.
    pub places: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    pub apps_as: AppsAs,
    /// The list has the folders of the Start menu of Windows.
    pub folders: bool,
    /// App ids that are not among them; the search still finds those.
    pub hidden: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    /// Quiet while others can see the screen.
    pub quiet_shared: bool,
    /// New ones show by themselves.
    pub in_pill: bool,
    /// On a card there instead of in the pill.
    pub card: Corner,
    /// Keep the banners of Windows off the screen meanwhile.
    pub only_ours: bool,
    /// Tell about a window that flashes, too.
    pub flashing: bool,
    /// Where, while the bar is on every screen.
    pub screen: TellOn,
    pub codes: bool,
    /// Also over a video or a game.
    pub over_full: bool,
    pub seconds: u32,
    /// Those of T3 Code.
    pub agents: Agents,
    /// The sessions of GitHub Copilot, and those of OpenCode.
    pub copilot: Agents,
    pub opencode: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// So do files that were downloaded.
    pub downloads: bool,
    pub muted: Vec<String>,
    /// Apps whose flashing means nothing. Their notifications still count.
    pub no_flash: Vec<String>,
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
    /// Leave out what looks like a key, a token or a private key.
    pub skip_secrets: bool,
    /// Days after which it is forgotten, except for what is kept; 0 for never.
    pub forget_days: u32,
    /// How many texts and files are remembered; pictures are fewer, see `Stash::pictures`.
    pub remember: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Ask Claude Code itself, which starts it for a moment. The same for Codex.
    pub ask_claude: bool,
    pub ask_codex: bool,
    /// Read what Orca writes down.
    pub orca: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    /// The session and the week next to each other, whatever `number` says.
    pub both: bool,
    pub count: Count,
    pub detail: Detail,
    /// In the panel one card for each service, with its accounts in short lines.
    pub grouped: bool,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Showing>,
}

impl General {
    pub const SIZE_MIN: f32 = 70.0;
    pub const SIZE_MAX: f32 = 150.0;
    /// The size for a place on the slider. It moves in steps, so that a whole number is easy to hit.
    pub fn size_at(v: f32) -> f32 {
        ((Self::SIZE_MIN + (Self::SIZE_MAX - Self::SIZE_MIN) * v) / 5.0).round() * 5.0
    }
}
impl Default for General {
    fn default() -> Self {
        Self {
            auto_sleep: true,
            greeting: false,
            sleep_seconds: 30,
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: 100.0,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            win_e: true,
            task_manager_key: true,
            media_keys: false,
            clips_key: false,
            clock: Clock::Auto,
            welcomed: true,
            updates: false,
            auto_update: false,
            search_key: true,
            week: Week::Auto,
            calendar: Calendar::Gregorian,
            second_calendar: Calendar::Off,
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
            shadows: 100.0,
            corners: 100.0,
            border: Border::Normal,
            accent: String::new(),
            font: String::new(),
            animations: Animations::Windows,
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            saving: Saving::Windows,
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
            gpu_in_group: true,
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
            order: vec![Memory, Cpu, RustShell, Status, Pill, Apps, ShowDesktop],
            show_desktop: true,
            show_rustshell: true,
            hidden_islands: vec![],
            left: vec![],
            right: vec![],
            locked: false,
            all_screens: true,
            screens: BTreeMap::new(),
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            edge_glow: true,
            line: false,
            on_alert: false,
            reserve_space: true,
            distance: 8.0,
            backing: Backing::Off,
            icon_size: 26.0,
            magnify: true,
            growth: 1.4,
            hop: true,
            round_icons: false,
            recycle_bin: false,
            middle_click_closes: false,
            several: Several::Next,
            wheel: Wheel::Nothing,
            marks: Marks::Dots,
            recent: 0,
            titles: false,
            labels: true,
            jumps: true,
            badges: true,
            previews: Previews::Always,
            peek: false,
            meters: Meters::Full,
            disk: DiskShows::Free,
            drive: String::new(),
            adapter: String::new(),
            bits: false,
            desktops: Desks::Dots,
            scrolling: Scrolling::Volume,
            gpu: GpuShows::Load,
            card: String::new(),
            pins: None,
            hidden_apps: vec![],
            always_show: vec![],
            icons: BTreeMap::new(),
            start_button: StartButton::Smooth,
            profiles: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            tray_order: vec![],
            by_tray: vec![],
            tray_hidden: vec![],
            tray_arrow: false,
        }
    }
}
impl Default for QuickCfg {
    fn default() -> Self {
        use Tile::*;
        Self {
            tiles: vec![Network, Bluetooth, Sound, Power, Quiet, Focus, Theme, Screenshot, ColourPicker, NightLight, Cast, Accessibility],
            percent: false,
            all_screens: false,
            chime: false,
            drives: true,
        }
    }
}
impl Default for Status {
    fn default() -> Self {
        Self {
            seconds: false,
            date: DateShows::Day,
            two_lines: false,
            calendar: true,
            hidden: vec![],
            battery_percent: Percentage::Always,
            devices: false,
            keyboard: Shows::Auto,
            keyboard_pill: true,
        }
    }
}
impl Default for PillCfg {
    fn default() -> Self {
        Self { at_rest: AtRest::Nothing, words: String::new(), brightness: true, changes: false, music: true, quiet: vec![], keys: true, progress: false, player: false, lyrics: false }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self {
            media: true,
            new_songs: false,
            timer: true,
            stash: true,
            todo: true,
            notifications: true,
            calendar: true,
            focus_minutes: 25,
            break_minutes: 0,
            timers: [5, 15],
            remind_minutes: 0,
            ring: false,
        }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius, air: false }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self {
            engine: Engine::Google,
            own: String::new(),
            files: true,
            everything: false,
            windows_start: false,
            start_at: StartAt::Pill,
            start_size: StartSize::Normal,
            pinned: true,
            recent: true,
            places: false,
            all_apps: true,
            apps_as: AppsAs::Grid,
            folders: false,
            hidden: vec![],
        }
    }
}
impl Alerts {
    pub fn of(&self, by: Maker) -> Agents {
        match by {
            Maker::T3 => self.agents,
            Maker::Copilot => self.copilot,
            Maker::OpenCode => self.opencode,
        }
    }
    pub fn any_agents(&self) -> bool {
        Maker::ALL.iter().any(|m| self.of(*m) != Agents::Off)
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self {
            do_not_disturb: false,
            quiet_shared: true,
            in_pill: true,
            card: Corner::Off,
            only_ours: false,
            flashing: false,
            screen: TellOn::All,
            codes: false,
            over_full: false,
            seconds: 6,
            agents: Agents::Off,
            copilot: Agents::Off,
            opencode: Agents::Off,
            shots: false,
            downloads: false,
            muted: vec![],
            no_flash: vec![],
        }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: false, skip_secrets: true, forget_days: 0, remember: Stash::OTHERS }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            t3: false,
            claude: false,
            codex: false,
            ask_claude: false,
            ask_codex: false,
            orca: false,
            sources: vec![],
            number: Number::Fullest,
            both: false,
            count: Count::Left,
            detail: Detail::Rings,
            grouped: false,
            warn: true,
            accounts: BTreeMap::new(),
        }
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
            // Drop the keys that do not parse, keep the rest. A list only loses the entries that do not.
            let one = |k: &str, v: &toml::Value| toml::Value::Table(toml::Table::from_iter([(k.to_string(), v.clone())]));
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let fits = |v: &toml::Value| one(key, v).try_into::<T>().is_ok();
                let mut val = val.clone();
                if !fits(&val) {
                    match &mut val {
                        toml::Value::Array(a) => a.retain(|x| fits(&toml::Value::Array(vec![x.clone()]))),
                        toml::Value::Table(t) => t.retain(|k, x| fits(&one(k, x))),
                        _ => continue,
                    }
                    // With nothing left it says nothing.
                    if val.as_array().is_some_and(|a| a.is_empty()) || !fits(&val) {
                        continue;
                    }
                }
                good.insert(key.clone(), val);
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            switcher: section(&t, "switcher"),
            quick: section(&t, "quick"),
            status: section(&t, "status"),
            pill: section(&t, "pill"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            tools: section(&t, "tools"),
        };
        // RustShell 0.4.1 stored the idle pill's greeting as a general toggle.
        // Follow an explicit modern option, otherwise migrate the old toggle.
        if t.get("pill").and_then(|p| p.get("at_rest")).is_none() {
            c.pill.at_rest = if c.general.greeting { AtRest::Greeting } else { AtRest::Nothing };
        } else {
            c.general.greeting = c.pill.at_rest == AtRest::Greeting;
        }
        // The old edge-gap selection described the same distance in three steps.
        if t.get("bar").is_some_and(|b| b.get("distance").is_none() && b.get("edge_gap").is_some()) {
            c.bar.distance = match c.bar.edge_gap { EdgeGap::Small => 3.0, EdgeGap::Normal => 8.0, EdgeGap::Large => 16.0 };
        }
        // Older versions ignored free placement in Classic, so those saved positions
        // belong to Islands even when Classic happened to be active on upgrade.
        if c.bar.classic && c.bar.classic_placement.is_none() && c.bar.islands_placement.is_none() {
            c.bar.islands_placement = Some(c.bar.placement());
            c.bar.free_position = false;
            c.bar.island_positions.clear();
        }
        // Upstream's pre-zone ShowDesktop was implicitly in the corner. RustShell's
        // legacy "desktop" key instead had explicitly draggable placement.
        if t.get("bar").is_some_and(|b| b.get("right").is_none() &&
            b.get("order").and_then(|o| o.as_array()).and_then(|o| o.last()).and_then(|o| o.as_str()) == Some("show-desktop")) {
            if c.bar.show_desktop { c.bar.put(Island::ShowDesktop, Some(Zone::Right)); }
        }
        // Up to 0.6 a week began on Monday or on Sunday, whatever Windows said.
        if let Some(monday) = t.get("general").filter(|g| g.get("week").is_none()).and_then(|g| g.get("week_starts_monday")?.as_bool()) {
            c.general.week = if monday { Week::Monday } else { Week::Sunday };
        }
        c.repair();
        c
    }
    /// Without ours, those of Windows are all there is.
    pub fn hides_banners(&self) -> bool {
        self.alerts.in_pill && self.alerts.only_ours
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if self.general.language != crate::i18n::AUTO && crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        if !Calendar::MAIN.contains(&self.general.calendar) {
            self.general.calendar = Calendar::Gregorian;
        }
        let size = &mut self.general.size;
        *size = if size.is_finite() { size.clamp(General::SIZE_MIN, General::SIZE_MAX).round() } else { 100.0 };
        self.bar.repair();
        let mut seen = std::collections::HashSet::new();
        // Preserve free-placed RustShell positions without duplicating an upstream row.
        self.bar.island_positions.retain(|_, v| v.is_finite());
        for v in self.bar.island_positions.values_mut() { *v = v.clamp(0.0, 1.0); }
        for p in [&mut self.bar.islands_placement, &mut self.bar.classic_placement].into_iter().flatten() {
            p.island_positions.retain(|_, v| v.is_finite());
            for v in p.island_positions.values_mut() { *v = v.clamp(0.0, 1.0); }
            let mut placed = std::collections::HashSet::new();
            for row in [&mut p.left, &mut p.right, &mut p.order] { row.retain(|i| placed.insert(*i)); }
        }
        if !matches!(self.general.sleep_seconds, 10 | 30 | 120) { self.general.sleep_seconds = 30; }
        if self.bar.zone(Island::RustShell).is_none() {
            self.bar.order.push(Island::RustShell);
        }
        if self.bar.show_desktop && self.bar.zone(Island::ShowDesktop).is_none() {
            self.bar.order.push(Island::ShowDesktop);
        } else if !self.bar.show_desktop {
            for z in Bar::ZONES { self.bar.row_mut(z).retain(|i| *i != Island::ShowDesktop); }
        }
        self.quick.tiles.retain(|t| seen.insert(*t));
        if let Some(pins) = &mut self.bar.start_pins {
            pins.repair();
        }
        self.bar.blur_strength = self.bar.blur_strength.min(100);
        self.look.mica_closed = self.look.mica_closed.min(100);
        self.look.mica_open = self.look.mica_open.min(100);
        self.look.mica_files = self.look.mica_files.min(100);
        self.look.mica_tasks = self.look.mica_tasks.min(100);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        for part in [&mut self.look.shadows, &mut self.look.corners] {
            *part = if part.is_finite() { part.clamp(0.0, 100.0).round() } else { 100.0 };
        }
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.home.break_minutes = self.home.break_minutes.clamp(0, 60);
        self.home.remind_minutes = self.home.remind_minutes.clamp(0, 24 * 60);
        self.home.timers = self.home.timers.map(|m| m.clamp(1, 180));
        self.feeds.remember = self.feeds.remember.clamp(10, 1000);
    }
    /// Settings safe to move between computers. Keep preferences, but never
    /// export a user's private links, application identities or hardware IDs.
    /// Explicit opt-ins to background access remain local to each computer.
    pub fn portable(&self) -> Config {
        let mut c = self.clone();
        c.copy_local_fields_from(&Config::default());
        c.repair();
        c
    }
    /// Load portable preferences without overwriting local data or opt-ins,
    /// even if a manually edited file contains values for those fields.
    pub fn apply_portable(&mut self, incoming: Config) {
        let mut c = incoming.portable();
        c.copy_local_fields_from(self);
        c.repair();
        *self = c;
    }
    fn copy_local_fields_from(&mut self, local: &Config) {
        self.general.name = local.general.name.clone();
        self.general.welcomed = local.general.welcomed;
        self.general.updates = local.general.updates;
        self.general.auto_update = local.general.auto_update;
        self.look.font = local.look.font.clone();

        self.bar.app_order = local.bar.app_order.clone();
        self.bar.screens = local.bar.screens.clone();
        self.bar.drive = local.bar.drive.clone();
        self.bar.adapter = local.bar.adapter.clone();
        self.bar.card = local.bar.card.clone();
        self.bar.pins = local.bar.pins.clone();
        self.bar.hidden_apps = local.bar.hidden_apps.clone();
        self.bar.always_show = local.bar.always_show.clone();
        self.bar.icons = local.bar.icons.clone();
        self.bar.profiles = local.bar.profiles.clone();
        self.bar.start_pins = local.bar.start_pins.clone();
        self.bar.tray_pins = local.bar.tray_pins.clone();
        self.bar.tray_order = local.bar.tray_order.clone();
        self.bar.by_tray = local.bar.by_tray.clone();
        self.bar.tray_hidden = local.bar.tray_hidden.clone();

        self.pill.words = local.pill.words.clone();
        self.pill.quiet = local.pill.quiet.clone();
        self.pill.lyrics = local.pill.lyrics;
        self.weather.town = local.weather.town.clone();
        self.search.own = local.search.own.clone();
        self.search.hidden = local.search.hidden.clone();
        self.alerts.muted = local.alerts.muted.clone();
        self.alerts.no_flash = local.alerts.no_flash.clone();
        self.alerts.agents = local.alerts.agents;
        self.alerts.copilot = local.alerts.copilot;
        self.alerts.opencode = local.alerts.opencode;
        self.alerts.codes = local.alerts.codes;
        self.alerts.shots = local.alerts.shots;
        self.alerts.downloads = local.alerts.downloads;
        self.games.exes = local.games.exes.clone();
        self.games.step_aside = local.games.step_aside;

        self.feeds.github = local.feeds.github.clone();
        self.feeds.calendars = local.feeds.calendars.clone();
        self.feeds.clipboard = local.feeds.clipboard;
        self.feeds.skip_secrets = local.feeds.skip_secrets;

        self.ai.sources = local.ai.sources.clone();
        self.ai.accounts = local.ai.accounts.clone();
        self.ai.t3 = local.ai.t3;
        self.ai.claude = local.ai.claude;
        self.ai.codex = local.ai.codex;
        self.ai.ask_claude = local.ai.ask_claude;
        self.ai.ask_codex = local.ai.ask_codex;
        self.ai.orca = local.ai.orca;
        self.tools = local.tools.clone();
    }
    /// The settings after somebody else changed the file. `None` while it is not whole: an editor may be halfway through, and a slip
    /// must not throw away what is in use.
    pub fn changed(text: &str) -> Option<Config> {
        let t = text.trim_start_matches('\u{feff}');
        (!t.trim().is_empty() && t.parse::<toml::Table>().is_ok()).then(|| Config::parse(t))
    }
    /// Settings from a file that the user picked. `None` if there are none in it, so that a wrong file does not reset everything.
    pub fn given(text: &str) -> Option<Config> {
        let t: toml::Table = text.trim_start_matches('\u{feff}').parse().ok()?;
        let ours = toml::Table::try_from(Config::default()).ok()?;
        t.iter().any(|(k, v)| v.is_table() && ours.contains_key(k)).then(|| Config::parse(text.trim_start_matches('\u{feff}')))
    }
    /// The same with one thing changed, written like `status.date="full"`.
    pub fn with(&self, change: &str) -> Option<Config> {
        let mut t = toml::Table::try_from(self).ok()?;
        let new = change.parse::<toml::Table>().ok()?;
        for (section, keys) in new {
            t.get_mut(&section)?.as_table_mut()?.extend(keys.try_into::<toml::Table>().ok()?);
        }
        Some(Config::parse(&t.to_string()))
    }
    /// The same with these keys as they are at first. They are written like `bar.hide`.
    pub fn reset(&self, keys: &[&str]) -> Config {
        let (Ok(mut t), Ok(first)) = (toml::Table::try_from(self), toml::Table::try_from(Config::default())) else { return self.clone() };
        for (section, key) in keys.iter().filter_map(|k| k.split_once('.')) {
            let Some(part) = t.get_mut(section).and_then(|s| s.as_table_mut()) else { continue };
            match first.get(section).and_then(|s| s.get(key)) {
                Some(v) => part.insert(key.into(), v.clone()),
                None => part.remove(key),
            };
        }
        let mut c = Config::parse(&t.to_string());
        if keys.contains(&"bar.order") {
            // What is pinned stays, and has to be somewhere.
            c.bar.place_tray();
        }
        c
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    /// What the settings file says.
    pub fn text(&self) -> std::io::Result<String> {
        toml::to_string_pretty(self).map_err(std::io::Error::other)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        crate::store::write_atomic(path, self.text()?.as_bytes())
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
    fn every_island_can_be_disabled_and_restored() {
        let mut cfg = Config::default();
        cfg.bar.toggle_tray_pin("app:mail:1");
        for &i in Island::ALL { cfg.bar.put(i, Some(Zone::Middle)); }
        for &i in Island::ALL { cfg.bar.put(i, None); }
        let mut cfg = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        assert!(cfg.bar.islands().all(|i| !cfg.bar.island_visible(i)));
        assert_eq!(cfg.bar.tray_pins, ["app:mail:1"]);
        for classic in [true, false] {
            cfg.bar.switch_classic(classic);
            assert!(cfg.bar.islands().all(|i| !cfg.bar.island_visible(i)));
        }
        cfg.bar.place_tray();
        assert!(!cfg.bar.island_visible(Island::Tray));
        for &i in Island::ALL {
            cfg.bar.put(i, Some(Zone::Right));
            assert_eq!(cfg.bar.zone(i), Some(Zone::Right));
            assert!(cfg.bar.island_visible(i));
        }
    }
    #[test]
    fn rustshell_island_visibility_migrates_and_keeps_its_position() {
        let mut cfg = Config::parse("[bar]\norder = ['cpu', 'rust-shell', 'status', 'pill', 'apps']");
        assert!(cfg.bar.show_rustshell);
        assert!(cfg.bar.island_visible(Island::RustShell));
        let before = cfg.bar.order.clone();
        cfg.bar.put(Island::RustShell, None);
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
    fn joined_gpu_is_optional_and_group_off_keeps_every_member_hidden() {
        let mut c = Config::default();
        c.bar.put(Island::Gpu, Some(Zone::Right));
        c.bar.set_combined(true);
        assert!(c.bar.gpu_joined());
        assert!(!c.bar.island_visible(Island::Gpu));
        c.bar.put(Island::Cpu, None);
        let mut c = Config::parse(&toml::to_string(&c).unwrap());
        assert!(c.bar.gpu_joined());
        assert!([Island::Cpu, Island::Memory, Island::Gpu].iter().all(|i| !c.bar.island_visible(*i)));
        c.bar.put(Island::Cpu, Some(Zone::Left));
        assert!(c.bar.island_visible(Island::Cpu));
        c.bar.gpu_in_group = false;
        assert!(c.bar.island_visible(Island::Gpu));
        assert_eq!(c.bar.zone(Island::Gpu), Some(Zone::Right));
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
    fn portable_profiles_exclude_local_data_and_keep_safe_preferences() {
        let mut source = Config::default();
        source.general.name = "PRIVATE-NAME".into();
        source.general.auto_update = true;
        source.look.font = "PRIVATE-FONT".into();
        source.look.design = Design::Liquid;
        source.look.mica_open = 44;
        source.bar.edge = Edge::Right;
        source.bar.edge_blur = true;
        source.bar.free_position = true;
        source.bar.put(Island::Gpu, Some(Zone::Right));
        source.bar.island_positions.insert(Island::Gpu, 0.6);
        source.bar.save_positions_on("PRIVATE-SCREEN", BTreeMap::from([(Island::Gpu, 0.7)]));
        source.bar.pins = Some(vec!["PRIVATE-APP".into()]);
        source.bar.icons.insert("PRIVATE-APP".into(), "C:\\Private\\personal.ico".into());
        source.pill.words = "PRIVATE-WORDS".into();
        source.pill.lyrics = true;
        source.weather.town = Some(Town { name: "PRIVATE-TOWN".into(), region: "ZZ".into(), lat: 1.0, lon: 2.0 });
        source.search.own = "https://example.invalid/?key=PRIVATE-SEARCH&q=%s".into();
        source.feeds.github = "PRIVATE-GITHUB".into();
        source.feeds.calendars = vec!["https://example.invalid/PRIVATE-CALENDAR".into()];
        source.feeds.clipboard = true;
        source.alerts.agents = Agents::All;
        source.alerts.codes = true;
        source.ai.sources = vec!["C:\\Private\\PRIVATE-AI.json".into()];
        source.ai.ask_codex = true;
        source.ai.both = true;
        source.tools.file_manager = "C:\\Private\\PRIVATE-EXE.exe".into();
        let exported = source.portable();
        let raw = toml::to_string_pretty(&exported).unwrap();
        assert!(!raw.contains("PRIVATE-") && !raw.contains("Private") && !raw.contains("example.invalid"));
        assert!(!exported.general.auto_update && !exported.pill.lyrics && !exported.ai.ask_codex && !exported.feeds.clipboard);
        assert!(exported.bar.screens.is_empty() && exported.bar.pins.is_none());
        assert_eq!(exported.alerts.agents, Agents::Off);
        assert!(!exported.alerts.codes);
        assert_eq!((exported.look.design, exported.look.mica_open, exported.bar.edge), (Design::Liquid, 44, Edge::Right));
        assert_eq!(exported.bar.zone(Island::Gpu), Some(Zone::Right));
        assert_eq!(exported.bar.island_positions[&Island::Gpu], 0.6);
        assert!(exported.bar.edge_blur && exported.bar.free_position && exported.ai.both);
        assert_eq!(Config::parse(&raw), exported);

        let mut local = Config::default();
        local.general.name = "LOCAL-NAME".into();
        local.general.auto_update = true;
        local.feeds.calendars = vec!["LOCAL-CALENDAR".into()];
        local.ai.sources = vec!["LOCAL-AI".into()];
        local.pill.lyrics = false;
        local.bar.pins = Some(vec!["LOCAL-APP".into()]);
        local.bar.save_positions_on("LOCAL-SCREEN", BTreeMap::from([(Island::Apps, 0.3)]));
        local.tools.file_manager = "LOCAL-FILE-MANAGER".into();
        // An untrusted profile may include local fields; none should overwrite ours.
        local.apply_portable(source);
        assert_eq!(local.general.name, "LOCAL-NAME");
        assert!(local.general.auto_update && !local.pill.lyrics && !local.ai.ask_codex);
        assert_eq!(local.alerts.agents, Agents::Off);
        assert!(!local.alerts.codes);
        assert_eq!(local.feeds.calendars, vec!["LOCAL-CALENDAR"]);
        assert_eq!(local.ai.sources, vec!["LOCAL-AI"]);
        assert_eq!(local.bar.pins, Some(vec!["LOCAL-APP".into()]));
        assert_eq!(local.bar.positions_on("LOCAL-SCREEN")[&Island::Apps], 0.3);
        assert_eq!(local.tools.file_manager, "LOCAL-FILE-MANAGER");
        assert_eq!(local.look.design, Design::Liquid);
        assert_eq!(local.bar.edge, Edge::Right);
        assert_eq!(local.bar.zone(Island::Gpu), Some(Zone::Right));
    }
    #[test]
    fn each_screen_and_style_remembers_positions_independently() {
        let mut c = Config::default();
        c.bar.island_positions.insert(Island::Apps, 0.4);
        assert_eq!(c.bar.positions_on("main")[&Island::Apps], 0.4);
        c.bar.save_positions_on("main", BTreeMap::from([(Island::Apps, 0.2)]));
        c.bar.save_positions_on("second", BTreeMap::from([(Island::Apps, 0.7)]));
        c.bar.switch_classic(true);
        assert!(c.bar.positions_on("main").is_empty());
        c.bar.save_positions_on("main", BTreeMap::from([(Island::Apps, 0.8)]));
        c.bar.save_positions_on("second", BTreeMap::from([(Island::Apps, 0.1)]));
        let mut c = Config::parse(&toml::to_string(&c).unwrap());
        assert_eq!(c.bar.positions_on("main")[&Island::Apps], 0.8);
        assert_eq!(c.bar.positions_on("second")[&Island::Apps], 0.1);
        c.bar.switch_classic(false);
        assert_eq!(c.bar.positions_on("main")[&Island::Apps], 0.2);
        assert_eq!(c.bar.positions_on("second")[&Island::Apps], 0.7);
        c.bar.save_positions_on("main", BTreeMap::new());
        assert_eq!(c.bar.positions_on("main")[&Island::Apps], 0.4);
        assert_eq!(c.bar.positions_on("second")[&Island::Apps], 0.7);
        c.bar.save_positions_on("new", BTreeMap::from([(Island::Cpu, 7.0), (Island::Memory, f32::NAN)]));
        assert_eq!(c.bar.positions_on("new"), &BTreeMap::from([(Island::Cpu, 1.0)]));
    }
    #[test]
    fn classic_and_islands_keep_new_rows_and_vertical_edges_independently() {
        let mut c = Config::default();
        c.bar.edge = Edge::Left;
        c.bar.put(Island::Cpu, Some(Zone::Left));
        c.bar.put(Island::Status, Some(Zone::Right));
        let islands = c.bar.placement();
        c.bar.switch_classic(true);
        c.bar.edge = Edge::Right;
        c.bar.put(Island::Cpu, Some(Zone::Right));
        let classic = c.bar.placement();
        let mut read = Config::parse(&toml::to_string(&c).unwrap());
        read.bar.switch_classic(false);
        assert_eq!(read.bar.placement(), islands);
        read.bar.switch_classic(true);
        assert_eq!(read.bar.placement(), classic);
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
    fn a_reset_touches_only_what_it_names() {
        let mut c = Config::default();
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.tray_pins = vec!["vpn".into()];
        (c.bar.hide, c.bar.icon_size, c.look.tint) = (Hide::Always, 30.0, 0.9);
        let new = c.reset(&["bar.hide", "look.tint"]);
        assert_eq!(new, Config { look: Look { tint: Look::default().tint, ..c.look.clone() }, bar: Bar { hide: Bar::default().hide, ..c.bar.clone() }, ..c.clone() });
        assert_eq!(c.reset(&["bar.pins", "bar.none", "none.at_all"]).bar.pins, None);
        assert_eq!((c.bar.zone(Island::Tray), c.reset(&["bar.order"]).bar.zone(Island::Tray)), (None, Some(Zone::Middle)));
    }
    #[test]
    fn timers_of_ones_own_stay_sensible() {
        let c = Config::parse("[home]\nbreak_minutes = 999\ntimers = [0, 45]\n");
        assert_eq!((c.home.break_minutes, c.home.timers, c.home.focus_minutes), (60, [1, 45], 25));
    }
    #[test]
    fn tiles_from_another_version_do_not_take_the_others_along() {
        use Tile::*;
        let c = Config::parse("[quick]\ntiles = [\"sound\", \"teleport\", \"night-light\", 7, \"sound\"]");
        assert_eq!(c.quick.tiles, [Sound, NightLight]);
        assert_eq!(Config::parse("[quick]\ntiles = []").quick.tiles, []);
        assert_eq!(Config::parse("[quick]\ntiles = 3").quick, QuickCfg::default());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn a_tile_changes_places_only_with_its_like() {
        use Tile::*;
        let mut q = QuickCfg { tiles: vec![Network, Quiet, Sound, Focus], ..Default::default() };
        q.step(Sound, true);
        assert_eq!(q.tiles, [Sound, Quiet, Network, Focus]);
        q.step(Quiet, false);
        assert_eq!(q.tiles, [Sound, Focus, Network, Quiet]);
        // The first and the last have nobody there, and one that is not shown has no place.
        for (t, back) in [(Sound, true), (Network, false), (Quiet, false), (Cast, true)] {
            q.step(t, back);
            assert_eq!(q.tiles, [Sound, Focus, Network, Quiet]);
        }
        q.toggle(Focus);
        q.toggle(Cast);
        assert_eq!(q.tiles, [Sound, Network, Quiet, Cast]);
    }
    #[test]
    fn a_drive_that_is_gone_can_come_back() {
        let shown = |bar: &str, all: &'static str| {
            let bar = Config::parse(&format!("[bar]\ndrive = '{bar}'")).bar;
            bar.drives(&all.chars().collect::<Vec<_>>(), |d| *d).iter().collect::<String>()
        };
        assert_eq!([shown("", "ACD"), shown("D", "ACD"), shown("all", "ACD")], ["A", "D", "ACD"]);
        assert_eq!([shown("X", "ACD"), shown("Data", "CD"), shown("D", ""), shown("", "")], ["A", "C", "", ""]);
    }
    #[test]
    fn a_program_stands_in_for_one_of_windows() {
        let all = [Tool::TaskManager, Tool::Files, Tool::Settings];
        assert!(all.iter().all(|t| Config::default().tools.chosen(*t).is_none()));
        let mut c = Config::parse("[tools]\ntask_manager = ' \"C:\\Tools\\Tasks.exe\" '\nfile_manager = '\"\"'\nsettings = 5");
        assert_eq!(all.map(|t| c.tools.chosen(t)), [Some(r"C:\Tools\Tasks.exe"), None, None]);
        *c.tools.slot(Tool::Settings) = r"D:\Set.exe".into();
        assert_eq!(c.tools.chosen(Tool::Settings), Some(r"D:\Set.exe"));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn knows_what_a_program_can_stand_in_for() {
        let of = |t, folder| Tool::of(t, folder).unzip();
        assert_eq!(of("ms-settings:display", false), (Some(Tool::Settings), Some("ms-settings:display".into())));
        assert_eq!(of(r"C:\Windows\System32\Taskmgr.exe", false), (Some(Tool::TaskManager), Some(String::new())));
        assert_eq!(of(r"C:\Windows\explorer.exe", false), (Some(Tool::Files), Some(String::new())));
        assert_eq!(of(r"C:\My things", true).1.as_deref(), Some(r#""C:\My things""#));
        assert_eq!(of(r"D:\", true).1.as_deref(), Some(r#""D:\\""#));
        for other in ["https://example.org/explorer.exe?", "ms-settings-connectabledevices:devicediscovery", r"C:\a.txt", "ms-gamebar:"] {
            assert_eq!(Tool::of(other, false), None, "{other}");
        }
    }
    #[test]
    fn one_thing_is_changed_and_the_rest_stays() {
        let c = Config::default().with("status.date = \"full\"").unwrap();
        assert_eq!(c.status, Status { date: DateShows::Full, ..Default::default() });
        assert_eq!((c.bar, c.general), Default::default());
        assert!(Config::default().with("nothing.date = 1").is_none() && Config::default().with("full").is_none());
    }
    #[test]
    fn symbols_stay_until_they_are_hidden() {
        let mut c = Config::parse("[status]\nseconds = true");
        assert!(Symbol::ALL.iter().all(|s| c.status.shows(*s)));
        c.status.show(Symbol::Sound, false);
        c.status.show(Symbol::Clock, false);
        c.status.show(Symbol::Clock, true);
        let c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((c.status.hidden, c.status.seconds), (vec![Symbol::Sound], true));
        assert_eq!(Config::parse("[status]\nhidden = [\"toaster\"]\nseconds = true").status, Status { seconds: true, ..Default::default() });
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
    fn a_file_that_is_not_whole_changes_nothing() {
        for t in ["", " \n", "[bar", "[bar]\nhide = "] {
            assert_eq!(Config::changed(t), None, "{t:?}");
        }
        assert_eq!(Config::changed("\u{feff}[bar]\nhide = \"always\"").unwrap().bar.hide, Hide::Always);
        let c = Config::default();
        assert_eq!(Config::changed(&toml::to_string_pretty(&c).unwrap()), Some(c));
    }

    #[test]
    fn a_week_begins_as_before() {
        let week = |t: &str| Config::parse(t).general.week;
        assert_eq!([week(""), week("[general]\nweek_starts_monday = true"), week("[general]\nweek_starts_monday = false")], [Week::Auto, Week::Monday, Week::Sunday]);
        assert_eq!(week("[general]\nweek_starts_monday = true\nweek = \"saturday\""), Week::Saturday, "what was chosen since counts");
    }
    #[test]
    fn not_every_calendar_can_be_the_main_one() {
        let of = |main: &str| Config::parse(&format!("[general]\ncalendar = \"{main}\"\nsecond_calendar = \"chinese\"")).general;
        let read = ["persian", "chinese", "off", "maya"].map(|c| (of(c).calendar, of(c).second_calendar));
        assert_eq!(read, [Calendar::Persian, Calendar::Gregorian, Calendar::Gregorian, Calendar::Gregorian].map(|c| (c, Calendar::Chinese)));
    }
    #[test]
    fn a_file_of_another_program_holds_no_settings() {
        for t in ["", "[package]\nname = \"smooth\"", "bar = 3", "[bar"] {
            assert_eq!(Config::given(t), None, "{t:?}");
        }
        assert_eq!(Config::given("[bar]\nhide = \"always\"").unwrap().bar.hide, Hide::Always);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.always_show.push("chat".into());
        c.bar.profiles.insert("a".into(), Profile { name: "Work".into(), command: "\"C:\\b.exe\" --profile=2".into(), ..Default::default() });
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(c.bar.order.contains(&Island::ShowDesktop));
        c.bar.put(Island::ShowDesktop, Some(Zone::Right));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.pins = Some(vec![]);
        assert!(Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.profiles.is_empty(), "nobody needs it any more");
    }

    #[test]
    fn the_pill_is_hidden_unless_told_otherwise() {
        assert_eq!(Config::parse("[pill]\nat_rest = \"fireworks\"").pill.at_rest, AtRest::Nothing);
        assert_eq!(Config::parse("[general]\ngreeting = true").pill.at_rest, AtRest::Greeting);
        assert!(Config::parse("[bar]\nshow_desktop = true").status.calendar);
        assert!(!Config::parse("[status]\ncalendar = false").status.calendar);
        assert_eq!(Config::parse("[general]\ngreeting = true\n[pill]\nat_rest = \"dot\"").pill.at_rest, AtRest::Dot);
        assert_eq!(Config::parse("[bar]\nedge_gap = \"small\"").bar.distance, 3.0);
        assert_eq!(Config::parse("[bar]\nedge_gap = \"large\"").bar.distance, 16.0);
        assert_eq!(Config::parse("[bar]\nedge_gap = \"large\"\ndistance = 11").bar.distance, 11.0);
        let mut c = Config::default();
        (c.pill.at_rest, c.pill.words) = (AtRest::Words, "Back at two".into());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn tray_icons_stay_where_they_are_dropped() {
        let mut b = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]").bar;
        let before = |k: &str| TrayDrop::Pin(Some(k.into()));
        b.drop_tray("a", &TrayDrop::Pin(None));
        assert!(b.tray_pins == ["a"] && b.zone(Island::Tray).is_some());
        b.drop_tray("b", &before("a"));
        b.drop_tray("c", &before("a"));
        b.drop_tray("a", &before("b"));
        assert_eq!(b.tray_pins, ["a", "b", "c"], "a pin moves");
        for nothing in [TrayDrop::Keep, before("c"), TrayDrop::Among("a".into())] {
            b.drop_tray("c", &nothing);
        }
        b.drop_tray("x", &TrayDrop::Out);
        assert_eq!(b.tray_pins, ["a", "b", "c"]);
        b.drop_tray("a", &TrayDrop::Out);
        assert_eq!(b.tray_pins, ["b", "c"]);
    }
    #[test]
    fn a_tray_icon_is_pinned_or_hidden() {
        let mut b = Config::default().bar;
        b.toggle_tray_pin("a");
        b.toggle_tray_pin("b");
        b.toggle_tray_hidden("a");
        assert!(b.tray_pins == ["b"] && b.tray_hidden == ["a"]);
        b.toggle_tray_pin("a");
        assert!(b.tray_pins == ["b", "a"] && b.tray_hidden.is_empty(), "whoever pins it wants to see it");
    }
    #[test]
    fn a_tray_icon_is_known_again_after_a_restart() {
        assert_eq!(tray_key("app:chat", 1), "app:chat:1");
        assert_eq!(tray_key("app:chat", 0xFFFF), "app:chat:65535");
        assert_eq!(tray_key("app:synth", 0x000A_04D2), tray_key("app:synth", 0x0021_0B3C), "the handle of a window");
        // What earlier versions have written down, with a number for every start.
        let c = Config::parse(
            r#"[bar]
            tray_pins = ["app:synth:656594", "app:chat:1", "guid:00000000000000000000000000656594", "app:synth:2165564"]
            tray_order = ["app:chat:2", "class:Some:Window:7340038"]
            tray_hidden = ["app:synth:99999", "app:chat:2", "app:old:88888"]"#,
        );
        assert_eq!(c.bar.tray_pins, ["app:synth:any", "app:chat:1", "guid:00000000000000000000000000656594"]);
        assert_eq!(c.bar.tray_order, ["app:chat:2", "class:Some:Window:any"]);
        assert_eq!(c.bar.tray_hidden, ["app:chat:2", "app:old:any"], "what is pinned is not hidden");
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
    fn an_island_is_in_one_row_only() {
        use Island::*;
        let mut c = Config::parse("[bar]\nleft = ['disk', 'disk', 'tray']\nright = ['tray', 'status']\norder = ['disk', 'pill', 'status', 'apps', 'cpu']\nshow_desktop = false").bar;
        assert_eq!((&c.left[..], &c.order[..], &c.right[..]), (&[Disk, Tray][..], &[Pill, Apps, Cpu, RustShell][..], &[Status][..]));
        assert_eq!(c.islands().collect::<Vec<_>>(), [Disk, Tray, Pill, Apps, Cpu, RustShell, Status]);
        c.put(Github, Some(Zone::Right));
        c.put(ShowDesktop, Some(Zone::Right));
        c.put(Memory, Some(Zone::Right));
        assert_eq!(c.right, [Memory, Github, Status, ShowDesktop], "the corner keeps what is in it");
        c.put(Disk, Some(Zone::Middle));
        c.put(Disk, Some(Zone::Middle));
        c.put(Cpu, None);
        assert_eq!((&c.left[..], &c.order[..], c.zone(Cpu)), (&[Tray][..], &[Pill, Apps, RustShell, Disk][..], None));
        c.move_to(Pill, Zone::Left, None);
        c.move_to(Apps, Zone::Left, Some(Tray));
        assert_eq!((&c.left[..], &c.order[..]), (&[Pill, Tray, Apps][..], &[RustShell, Disk][..]));
        // What the bar cannot do without comes back into the middle.
        c.left.clear();
        c.repair();
        assert_eq!(c.order, [RustShell, Pill, Disk, Apps]);
        let all = Config { bar: c, ..Default::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&all).unwrap()), all);
    }
    #[test]
    fn the_button_for_the_desktop_keeps_its_corner() {
        use Island::*;
        let old = Config::parse("[bar]\norder = ['status', 'pill', 'apps', 'show-desktop']").bar;
        assert_eq!((&old.order[..], &old.right[..]), (&[Status, Pill, Apps, RustShell][..], &[ShowDesktop][..]));
        // Elsewhere it was one of the row, and so it is wherever somebody has put it since.
        let old = Config::parse("[bar]\norder = ['show-desktop', 'status', 'pill', 'apps']").bar;
        assert_eq!((old.order[0], old.right.len()), (ShowDesktop, 0));
        assert_eq!(Config::parse("[bar]\nright = []\norder = ['status', 'pill', 'apps', 'show-desktop']").bar.order[3], ShowDesktop);
    }
    #[test]
    fn a_ready_made_layout_moves_what_is_there() {
        use Island::*;
        let mut b = Bar::default();
        b.order = vec![Disk, Memory, Cpu, RustShell, Status, Pill, Apps, Ai];
        b.right = vec![ShowDesktop];
        assert_eq!(b.layout(), Some(Layout::Middle));
        b.put(Github, Some(Zone::Middle));
        b.toggle_tray_pin("app:chat:1");
        b.arrange(Layout::Windows);
        assert_eq!((&b.left[..], &b.order[..], &b.right[..]), (&[Apps][..], &[RustShell, Pill][..], &[Disk, Memory, Cpu, Ai, Github, Tray, Status, ShowDesktop][..]));
        // Choosing it again leaves alone what was moved since.
        b.right.swap(0, 1);
        b.arrange(Layout::Windows);
        assert_eq!((b.layout(), b.right[0]), (Some(Layout::Windows), Memory));
        b.arrange(Layout::Middle);
        assert_eq!((&b.left[..], &b.order[..], &b.right[..]), (&[][..], &[Memory, Disk, Cpu, Github, RustShell, Tray, Status, Pill, Apps, Ai][..], &[ShowDesktop][..]));
        b.put(Status, Some(Zone::Right));
        assert_eq!(b.layout(), None);
        b.reset_layout();
        assert_eq!((&b.left[..], &b.order[..], &b.right[..]), (&[][..], &[Memory, Cpu, RustShell, Tray, Status, Pill, Apps, ShowDesktop][..], &[][..]));
    }
    #[test]
    fn a_bar_on_some_screens() {
        let all = ["main", "left", "strip"];
        let mut b = Config::parse("[bar]\nmagnify = false").bar;
        assert_eq!(b.bars(&all), [0, 1, 2], "as before there was a choice");
        b.toggle_screen("strip", &all);
        assert_eq!((b.bars(&all), b.bars(&["main", "strip", "new"])), (vec![0, 1], vec![0, 2]));
        b.toggle_screen("main", &all);
        b.toggle_screen("left", &all);
        assert_eq!(b.bars(&all), [1], "the last one stays");
        // The only one with a bar is unplugged, so the main one stands in, until another is chosen beside it.
        assert_eq!(b.bars(&["main", "strip"]), [0]);
        b.toggle_screen("strip", &["main", "strip"]);
        assert_eq!((b.bars(&["main", "strip"]), b.screens.len()), (vec![0, 1], 0));
        b.all_screens = false;
        assert_eq!(b.bars(&all), [0]);
        assert!(b.bars(&[]).is_empty());
    }
    #[test]
    fn a_screen_differs_only_where_it_was_told_to() {
        let mut c = Config::parse("[bar]\nhide = 'covered'");
        c.bar.on_screen("tv", |s| s.hide = Some(Hide::Always));
        c.bar.on_screen("desk", |s| s.without = vec![Island::Disk, Island::Pill]);
        c.repair();
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        c.bar.hide = Hide::Never;
        assert_eq!((c.bar.hide_on("tv"), c.bar.hide_on("desk"), c.bar.hide_on("new")), (Hide::Always, Hide::Never, Hide::Never));
        assert_eq!((c.bar.is_on(Island::Disk, "desk"), c.bar.is_on(Island::Pill, "desk"), c.bar.is_on(Island::Disk, "tv")), (false, false, true));
        c.bar.on_screen("tv", |s| s.hide = None);
        assert!(!c.bar.screens.contains_key("tv"));
        c.bar.reset_layout();
        c.repair();
        assert!(c.bar.screens.is_empty());
        // One value of a newer version does not lose the others.
        assert!(Config::parse("[bar]\nedge = 'top'\n[bar.screens.tv]\nhide = 'later'").bar.edge == Edge::Top);
    }
    #[test]
    fn a_size_with_a_name_is_understood() {
        for (raw, is) in
            [("'small'", 88.0), ("'normal'", 100.0), ("'large'", 114.0), ("'larger'", 130.0), ("'huge'", 100.0), ("85", 85.0), ("92.4", 92.0), ("7", 70.0), ("900", 150.0), ("true", 100.0)]
        {
            assert_eq!(Config::parse(&format!("[general]\nsize = {raw}")).general.size, is, "size = {raw}");
        }
        assert_eq!([0.0, 0.374, 0.38, 1.0].map(General::size_at), [70.0, 100.0, 100.0, 150.0]);
    }
    #[test]
    fn the_distance_stays_sane() {
        for (raw, is) in [("20", 20.0), ("-4.0", 0.0), ("90.0", 24.0), ("7.6", 8.0), ("nan", 8.0), ("'lots'", 8.0)] {
            assert_eq!(Config::parse(&format!("[bar]\ndistance = {raw}")).bar.distance, is, "distance = {raw}");
        }
    }
    #[test]
    fn the_tray_starts_next_to_the_clock() {
        use Island::*;
        let mut b = Config::parse("[bar]\nright = ['cpu', 'status', 'show-desktop']").bar;
        b.toggle_tray_pin("app:chat:1");
        assert_eq!(b.right, [Cpu, Tray, Status, ShowDesktop]);
        b.put(Tray, Some(Zone::Left));
        b.toggle_tray_pin("app:mail:1");
        assert_eq!(b.zone(Tray), Some(Zone::Left), "moved away later, it stays there");
    }
    #[test]
    fn the_language_of_the_keyboard_is_named_when_there_is_a_choice() {
        let status = |s: &str| Config::parse(s).status;
        let (pl, en, zh) = (0x0415_0415, 0x0409_0409, 0x0804_0804);
        let auto = status("");
        assert_eq!([auto.names_keyboard(&[pl]), auto.names_keyboard(&[pl, en]), auto.names_keyboard(&[zh])], [false, true, true]);
        assert!(status("[status]\nkeyboard = \"always\"").names_keyboard(&[pl]));
        let never = status("[status]\nkeyboard = \"never\"\nkeyboard_pill = 7");
        assert!(!never.names_keyboard(&[pl, en]) && never.keyboard_pill);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", 100.0));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn one_unknown_entry_does_not_cost_the_list() {
        // An island of a newer version, after going back to this one.
        let c = Config::parse("[bar]\norder = [\"tray\", \"status\", \"from-tomorrow\", \"apps\", \"pill\"]\npins = [\"a\", 7, \"b\"]\n");
        assert_eq!(c.bar.order, [Island::Tray, Island::Status, Island::Apps, Island::Pill, Island::RustShell, Island::ShowDesktop]);
        assert_eq!(c.bar.pins, Some(vec!["a".into(), "b".into()]));
        let c = Config::parse("[ai.accounts]\nclaude = \"hidden\"\ncodex = \"somewhere\"\n");
        assert_eq!(c.ai.accounts, BTreeMap::from([("claude".into(), Showing::Hidden)]));
        // Nothing in it makes sense, or it is only whole with all its parts.
        assert_eq!(Config::parse("[bar]\norder = [\"x\", 1]\n").bar.order, Bar::default().order);
        assert_eq!(Config::parse("[weather.town]\nname = \"Rome\"\nregion = \"\"\nlat = \"x\"\nlon = 1.0\n").weather.town, None);
    }
    #[test]
    fn no_program_is_asked_unless_somebody_wants_it() {
        let ai = |s: &str| Config::parse(s).ai;
        assert!(!ai("[ai]\ncodex = false\n").ask_claude && !ai("").ask_codex && !ai("").orca && ai("[ai]\nask_codex = true\n").ask_codex);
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
    fn the_web_is_searched_with_what_was_chosen() {
        assert_eq!(SearchCfg::default().web("a b"), ("Google", "https://www.google.com/search?q=a%20b".into()));
        let own = |address: &str| SearchCfg { engine: Engine::Own, own: address.into(), ..Default::default() };
        assert_eq!(own("https://www.find.example/s?q=%s&l=en").web("50%s"), ("find.example", "https://www.find.example/s?q=50%25s&l=en".into()));
        for wrong in ["", "find.example/?q=%s", "https://find.example/", "https://%s/", "javascript:alert('%s')", "file:///c:/%s", "https://find.example/? %s", "https://me@find.example/?%s"] {
            assert_eq!(own(wrong).web("x").0, "Google", "{wrong}");
        }
        assert!(Engine::KNOWN.iter().all(|k| site(k.2).is_some()));
        assert_eq!(Engine::KNOWN.len() + 1, Engine::ALL.len());
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        for (key, part) in [("shadows", (|l| l.shadows) as fn(&Look) -> f32), ("corners", |l| l.corners)] {
            let of = |v: &str| part(&Config::parse(&format!("[look]\n{key} = {v}")).look);
            assert_eq!(["0", "35.4", "-3", "1000.0", "nan", "\"dark\""].map(of), [0.0, 35.0, 0.0, 100.0, 100.0, 100.0]);
        }
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
