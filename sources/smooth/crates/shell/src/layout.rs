//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;
pub const CLASSIC_H: f32 = 50.0;
pub fn edge_gap(st: &State) -> f32 {
    use smooth_core::config::EdgeGap;
    match st.cfg.bar.edge_gap {
        EdgeGap::Small => 3.0,
        EdgeGap::Normal => MARGIN,
        EdgeGap::Large => 16.0,
    }
}
pub fn strip(st: &State) -> f32 { if st.cfg.bar.classic { CLASSIC_H } else { STRIP + edge_gap(st) - MARGIN } }
pub fn classic_rect(st: &State, ctx: Ctx) -> Rect {
    rect(0.0, if st.cfg.bar.edge == Edge::Bottom { ctx.h - CLASSIC_H } else { 0.0 }, ctx.w, CLASSIC_H)
}

/// Decorative backdrop only: does not participate in work-area reservation or hit testing.
pub fn edge_blur_rect(st: &State, ctx: Ctx) -> Rect {
    let h = (strip(st) + 52.0).min(ctx.h).max(0.0);
    rect(0.0, if st.cfg.bar.edge == Edge::Bottom { ctx.h - h } else { 0.0 }, ctx.w, h)
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let classic = st.cfg.bar.classic;
    let requested = grown;
    let grown = if classic || st.cfg.bar.free_position { None } else { grown };
    let gap = if classic { 2.0 } else if st.pal.material { 4.0 } else { GAP };
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().filter(|i| st.cfg.bar.island_visible(**i)).map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // Hide only the idle greeting. Notifications and expanded panels still need this slot.
    if !st.cfg.general.greeting && st.pill() == crate::state::Pill::Idle && !matches!(requested, Some((Island::Pill, _))) {
        items.retain(|i| i.kind != Island::Pill);
    }
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + gap).sum();
        let (least, room) = (10.0 + bar::SLOT + bar::search_width(st, *ctx), ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let out = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| (i.kind != Island::Desktop, far(i))).map(|i| i.kind);
        // On very narrow screens, keep Start/apps and status usable first.
        let out = out.or_else(|| if classic && room < least { [Island::RustShell, Island::Pill].into_iter().find(|k| items.iter().any(|i| i.kind == *k)) } else { None });
        let Some(out) = out else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    if classic {
        // Widgets stay at the left, the Start/apps group is centred as space allows,
        // and notification area/clock/desktop are anchored at the right edge.
        let group = |i| match i { Island::Apps => 1, Island::Tray => 2, Island::Status => 3, Island::Desktop => 4, _ => 0 };
        items.sort_by_key(|i| group(i.kind));
        let mut left = MARGIN;
        let mut right = ctx.w - MARGIN;
        let mut result = Vec::new();
        let y = classic_rect(st, *ctx).cy();
        let place = |i: &Item<Island>, x| {
            let h = if i.kind == Island::Pill { bar::pill_height(st) } else { bar::PILL_H };
            let top = if h > CLASSIC_H { if st.cfg.bar.edge == Edge::Bottom { ctx.h - h } else { 0.0 } } else { y - h / 2.0 };
            (i.kind, rect(x, top, i.w, h))
        };
        for i in items.iter().filter(|i| group(i.kind) == 0) {
            result.push(place(i, left)); left += i.w + gap;
        }
        for i in items.iter().rev().filter(|i| group(i.kind) >= 2) {
            right -= i.w; result.push(place(i, right)); right -= gap;
        }
        if let Some(i) = items.iter().find(|i| i.kind == Island::Apps) {
            let x = ((ctx.w - i.w) / 2.0).clamp(left, (right - i.w).max(left));
            result.push(place(i, x));
        }
        result.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        if st.cfg.bar.free_position { free_places(st, *ctx, &mut result, None); }
        return result;
    }
    let mut placed = row(&items, ctx.w, gap);
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, gap, MARGIN);
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - edge_gap(st) - bar::PILL_H / 2.0 } else { edge_gap(st) + bar::PILL_H / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::PILL_H } else { bar::height(st) };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::height(st),
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    let mut places: Vec<_> = placed.into_iter().map(place).collect();
    if st.cfg.bar.free_position { free_places(st, *ctx, &mut places, None); }
    places
}

/// Apply saved fractional centres to the fitted row. The drag itself is only a preview;
/// the final solution is saved once by the input handler at mouse release.
pub fn free_places(st: &State, ctx: Ctx, places: &mut [(Island, Rect)], held: Option<(Island, f32)>) -> bool {
    let gap = if st.cfg.bar.classic { 2.0 } else if st.pal.material { 4.0 } else { GAP };
    let mut targets: Vec<_> = places.iter().map(|(i, r)| {
        let centre = held.filter(|h| h.0 == *i).map(|h| h.1).or_else(|| st.cfg.bar.island_positions.get(i).map(|x| *x * ctx.w)).unwrap_or(r.cx());
        Placed { kind: *i, x: centre - r.w * 0.5, w: r.w }
    }).collect();
    if !smooth_core::layout::free_row(&mut targets, ctx.w, gap, MARGIN, held.map(|h| h.0)) { return false; }
    let old = places.to_vec();
    for (out, target) in places.iter_mut().zip(targets) {
        let Some((i, r)) = old.iter().find(|p| p.0 == target.kind) else { continue };
        *out = (*i, rect(target.x, r.y, r.w, r.h));
    }
    true
}

/// Expand a free-positioned island temporarily without rewriting the saved placement.
/// Prefer to keep every island; when there is no space open a separate panel instead.
pub fn expand_free(st: &State, ctx: Ctx, places: &mut Vec<(Island, Rect)>, owner: Island, size: (f32, f32)) -> bool {
    let Some(at) = places.iter().position(|p| p.0 == owner) else { return false };
    let mut next = places.clone();
    let r = next[at].1;
    let height = size.1.min(ctx.h - 2.0 * MARGIN);
    next[at].1 = rect(r.cx() - size.0 * 0.5, if st.cfg.bar.edge == Edge::Bottom { r.bottom() - height } else { r.y }, size.0, height);
    if !free_places(st, ctx, &mut next, Some((owner, r.cx()))) { return false; }
    *places = next;
    true
}
/// In free placement Start still morphs from its own island, even on a crowded screen.
pub fn expand_free_start(st: &State, ctx: Ctx, places: &mut Vec<(Island, Rect)>, size: (f32, f32)) -> bool {
    let size = (size.0.min(ctx.w - 2.0 * MARGIN), size.1.min(ctx.h - 2.0 * MARGIN));
    if expand_free(st, ctx, places, Island::Apps, size) { return true; }
    let Some((_, original)) = places.iter().find(|p| p.0 == Island::Apps).copied() else { return false; };
    let gap = if st.pal.material { 4.0 } else { GAP };
    let mut row: Vec<_> = places.iter().map(|(i, r)| Placed { kind: *i, x: r.x, w: r.w }).collect();
    row.sort_by(|a, b| a.x.total_cmp(&b.x));
    let grown = grow(&row, Island::Apps, size.0, 0.5, ctx.w, gap, MARGIN);
    let next = grown.into_iter().filter_map(|p| {
        let (_, r) = places.iter().find(|(i, _)| *i == p.kind)?;
        let h = if p.kind == Island::Apps { size.1 } else { r.h };
        let y = if p.kind == Island::Apps && st.cfg.bar.edge == Edge::Bottom { original.bottom() - h } else { r.y };
        Some((p.kind, rect(p.x, y, p.w, h)))
    }).collect();
    *places = next;
    true
}
/// Keep every visible neighbour of Start. Use the spare space on each side
/// independently, so a wide clock or player cannot push the other end off screen.
/// On a narrow display leave the dock intact and put Start on a separate row.
pub fn spread_start(st: &State, ctx: Ctx, places: &mut [(Island, Rect)], size: (f32, f32)) -> bool {
    let Some(at) = places.iter().position(|p| p.0 == Island::Apps) else { return false };
    let gap = if st.pal.material { 4.0 } else { GAP };
    let space = |side: &[(Island, Rect)]| MARGIN + side.iter().map(|p| p.1.w + gap).sum::<f32>();
    let left = space(&places[..at]);
    let right = space(&places[at + 1..]);
    // Never squeeze the search results or let an asymmetric dock shove Start off centre.
    let width = size.0;
    let center = (ctx.w - width) / 2.0;
    if left + width + right > ctx.w {
        // If the full-width panel cannot fit between the neighbours, keep their original
        // sizes and spread the collapsed dock, then open a separate centred popover.
        let total = places.iter().map(|p| p.1.w).sum::<f32>();
        let slots = places.len().saturating_sub(1);
        let spare = ctx.w - MARGIN * 2.0 - total;
        if slots > 0 && spare >= gap * slots as f32 {
            let pitch = spare / slots as f32;
            let mut x = MARGIN;
            for (_, r) in places {
                r.x = x;
                x += r.w + pitch;
            }
        }
        return false;
    }
    let x = center.clamp(left, ctx.w - width - right);
    let (before, tail) = places.split_at_mut(at);
    let (start, after) = tail.split_first_mut().unwrap();
    let r = &mut start.1;
    if st.cfg.bar.edge == Edge::Bottom { r.y = r.bottom() - size.1; }
    r.x = x;
    r.w = width;
    r.h = size.1;
    let left_gap = gap + (x - left) / before.len().max(1) as f32;
    let right_gap = gap + (ctx.w - x - width - right) / after.len().max(1) as f32;
    let mut edge = MARGIN;
    for (_, r) in before {
        r.x = edge;
        edge = r.right() + left_gap;
    }
    let mut edge = ctx.w - MARGIN;
    for (_, r) in after.iter_mut().rev() {
        r.x = edge - r.w;
        edge = r.x - right_gap;
    }
    true
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify && !st.cfg.bar.classic { 16.0 } else { 10.0 };
    let inset = if st.cfg.bar.classic { CLASSIC_H.max(bar::pill_height(st)) + gap } else { edge_gap(st) + bar::pill_height(st) + gap };
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// Floating Start and search are centred on the owning monitor, independent of the icon position.
/// The explicit button-anchored mode remains available when floating panels are disabled.
pub fn start_popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32), separate: bool) -> Rect {
    // A custom Classic layout follows its own Start button, like a left/right
    // aligned Windows taskbar. Centred Classic and floating Islands stay centred.
    let centered = separate || if st.cfg.bar.classic { !st.cfg.bar.free_position } else { st.cfg.bar.floating_panels };
    let anchor = if centered { rect(ctx.w * 0.5, 0.0, 0.0, 0.0) } else { from };
    popover(st, ctx, anchor, size)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::PILL_H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn edge_blur_follows_monitor_edge_without_changing_reserved_strip() {
        for (w, h) in [(1920.0, 1080.0), (1080.0, 1920.0), (80.0, 45.0)] {
            let (ctx, mut st) = screen(w, h);
            for classic in [false, true] {
                st.cfg.bar.classic = classic;
                for edge in [Edge::Top, Edge::Bottom] {
                    st.cfg.bar.edge = edge;
                    let before = strip(&st);
                    st.cfg.bar.edge_blur = true;
                    let r = edge_blur_rect(&st, ctx);
                    assert_eq!(r.w, w);
                    assert!(r.h <= h);
                    assert_eq!(strip(&st), before);
                    assert_eq!(if edge == Edge::Top { r.y } else { r.bottom() }, if edge == Edge::Top { 0.0 } else { h });
                }
            }
        }
    }
    #[test]
    fn classic_taskbar_is_edge_to_edge_and_keeps_apps_and_tray_separate() {
        let sh = shared();
        for width in [1920.0, 1366.0, 800.0, 540.0] {
            for edge in [Edge::Top, Edge::Bottom] {
                let (mut ctx, mut st) = screen(width, 1080.0);
                st.cfg.bar.classic = true;
                st.cfg.bar.edge = edge;
                st.cfg.bar.order = Island::ALL.to_vec();
                st.cfg.general.greeting = true;
                let r = classic_rect(&st, ctx);
                assert_eq!((r.x, r.w, r.h), (0.0, width, CLASSIC_H));
                assert_eq!(strip(&st), CLASSIC_H);
                let before = st.cfg.bar.order.clone();
                let parts = islands(&st, &sh, &mut ctx, None);
                assert!(parts.iter().any(|p| p.0 == Island::Apps));
                assert!(parts.iter().any(|p| p.0 == Island::Status));
                assert!(parts.windows(2).all(|p| p[0].1.right() <= p[1].1.x + 0.1), "{parts:?}");
                assert!(parts.iter().all(|p| p.1.x >= r.x && p.1.right() <= r.right() && p.1.y >= r.y && p.1.bottom() <= r.bottom()), "{parts:?}");
                assert_eq!(parts, islands(&st, &sh, &mut ctx, Some((Island::Pill, (456.0, 700.0)))));
                assert_eq!(st.cfg.bar.order, before);
            }
        }
    }

    #[test]
    fn classic_free_placement_moves_groups_without_changing_full_width_background() {
        let sh = shared();
        for w in [1080.0, 1920.0] {
            let (mut ctx, mut st) = screen(w, 1080.0);
            st.cfg.bar.order = vec![Island::Cpu, Island::Apps, Island::Status];
            st.cfg.bar.switch_classic(true);
            st.cfg.bar.free_position = true;
            st.cfg.bar.island_positions.insert(Island::Apps, 0.28);
            let normal = islands(&st, &sh, &mut ctx, None);
            let app = normal.iter().find(|p| p.0 == Island::Apps).unwrap().1;
            assert!((app.cx() - w * 0.28).abs() < 1.0);
            let mut dragged = normal.clone();
            assert!(free_places(&st, ctx, &mut dragged, Some((Island::Apps, w * 0.68))));
            let app = dragged.iter().find(|p| p.0 == Island::Apps).unwrap().1;
            assert!((app.cx() - w * 0.68).abs() < 1.0);
            assert!(dragged.windows(2).all(|p| p[0].1.right() <= p[1].1.x + 0.1));
            assert_eq!(classic_rect(&st, ctx).w, w);
        }
    }

    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn idle_greeting_releases_space_without_hiding_alerts() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let row = islands(&st, &sh, &mut ctx, None);
        assert!(row.iter().all(|i| i.0 != Island::Pill));
        assert!(row.windows(2).all(|p| (p[1].1.x - p[0].1.right() - if st.pal.material { 4.0 } else { GAP }).abs() <= 1.0));
        let shown = |st: &State, grown| islands(st, &sh, &mut ctx.clone(), grown).iter().any(|i| i.0 == Island::Pill);
        assert!(shown(&st, Some((Island::Pill, (456.0, 700.0)))));
        st.cfg.general.greeting = true;
        assert!(shown(&st, None));
        st.cfg.general.greeting = false;
        st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(5));
        assert!(shown(&st, None));
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, mut st) = screen(w, h);
                st.cfg.general.greeting = true;
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn free_positions_scale_and_gaps_survive_temporary_status_expansion() {
        let sh = shared();
        for width in [1920.0, 1366.0, 1080.0] {
            let (mut ctx, mut st) = screen(width, 1080.0);
            st.cfg.bar.free_position = true;
            st.cfg.bar.order = vec![Island::Cpu, Island::Apps, Island::Status];
            st.cfg.bar.island_positions = [(Island::Cpu, 0.07), (Island::Apps, 0.50), (Island::Status, 0.86)].into_iter().collect();
            let normal = islands(&st, &sh, &mut ctx, None);
            assert!(normal.windows(2).all(|p| p[0].1.right() <= p[1].1.x));
            assert!(normal.iter().all(|p| p.1.x >= MARGIN - 0.01 && p.1.right() <= width - MARGIN + 0.01));
            let mut expanded = normal.clone();
            assert!(expand_free(&st, ctx, &mut expanded, Island::Status, (396.0, 540.0)));
            assert_eq!(expanded.len(), normal.len());
            assert_eq!(expanded.iter().find(|p| p.0 == Island::Status).unwrap().1.h, 540.0);
            assert!(expanded.windows(2).all(|p| p[0].1.right() <= p[1].1.x));
            assert_eq!(normal, islands(&st, &sh, &mut ctx, None));
        }
    }
    #[test]
    fn free_start_grows_even_when_a_narrow_monitor_has_no_room_for_every_neighbour() {
        let (ctx, mut st) = screen(1080.0, 1920.0);
        st.cfg.bar.free_position = true;
        let mut places = vec![(Island::Pill, rect(40.0, 1870.0, 280.0, 40.0)), (Island::Apps, rect(330.0, 1870.0, 310.0, 40.0)), (Island::Status, rect(650.0, 1870.0, 270.0, 40.0))];
        let saved = st.cfg.bar.island_positions.clone();
        assert!(expand_free_start(&st, ctx, &mut places, (800.0, 500.0)));
        let r = places.iter().find(|p| p.0 == Island::Apps).unwrap().1;
        assert_eq!((r.w, r.h, r.bottom()), (800.0, 500.0, 1910.0));
        assert!(places.windows(2).all(|p| p[0].1.right() <= p[1].1.x));
        assert_eq!(st.cfg.bar.island_positions, saved);
    }
    #[test]
    fn expanding_start_is_centred_and_spreads_both_sides() {
        for design in [smooth_core::config::Design::Liquid, smooth_core::config::Design::Material] {
            for edge in [Edge::Top, Edge::Bottom] {
                let (ctx, mut st) = screen(1920.0, 1080.0);
                st.cfg.look.design = design;
                st.cfg.bar.edge = edge;
                let y = if edge == Edge::Bottom { 1030.0 } else { 8.0 };
                let mut places = vec![(Island::Cpu, rect(260.0, y, 150.0, 40.0)), (Island::Pill, rect(420.0, y, 300.0, 40.0)), (Island::Apps, rect(730.0, y, 320.0, 40.0)), (Island::Desktop, rect(1060.0, y, 40.0, 40.0)), (Island::Status, rect(1110.0, y, 310.0, 40.0))];
                let widths = places.iter().map(|p| p.1.w).collect::<Vec<_>>();
                assert!(spread_start(&st, ctx, &mut places, (692.0, 620.0)));
                assert_eq!(places[2].1.cx(), ctx.w / 2.0);
                assert_eq!(places[2].1.w, 692.0);
                assert_eq!(places[0].1.x, MARGIN);
                assert_eq!(places.last().unwrap().1.right(), ctx.w - MARGIN);
                assert!(places.windows(2).all(|p| p[0].1.right() <= p[1].1.x));
                assert!(places.iter().enumerate().all(|(i, p)| i == 2 || p.1.w == widths[i]));
                assert!(places.iter().all(|p| p.1.x >= MARGIN && p.1.right() <= ctx.w - MARGIN && p.1.y >= 0.0 && p.1.bottom() <= ctx.h));
            }
        }
    }
    #[test]
    fn asymmetric_start_can_grow_without_a_detached_popup() {
        let (ctx, st) = screen(1920.0, 1080.0);
        let mut places = vec![(Island::Pill, rect(20.0, 1030.0, 550.0, 40.0)), (Island::Cpu, rect(580.0, 1030.0, 180.0, 40.0)), (Island::Apps, rect(770.0, 1030.0, 220.0, 40.0)), (Island::Status, rect(1000.0, 1030.0, 280.0, 40.0))];
        assert!(spread_start(&st, ctx, &mut places, (800.0, 500.0)));
        assert_eq!(places[2].1.w, 800.0);
        assert!(places.windows(2).all(|p| p[0].1.right() <= p[1].1.x));
        assert!(places.iter().all(|p| p.1.x >= MARGIN && p.1.right() <= ctx.w - MARGIN));
    }
    #[test]
    fn wide_or_asymmetric_dock_keeps_all_islands_and_centres_a_separate_start() {
        let (ctx, st) = screen(1080.0, 1920.0);
        let mut places = vec![(Island::Pill, rect(40.0, 1870.0, 280.0, 40.0)), (Island::Apps, rect(330.0, 1870.0, 310.0, 40.0)), (Island::Status, rect(650.0, 1870.0, 270.0, 40.0))];
        let original = places.clone();
        assert!(!spread_start(&st, ctx, &mut places, (640.0, 700.0)));
        assert!(places.iter().zip(original.iter()).all(|(a,b)| a.0 == b.0 && a.1.w == b.1.w && a.1.h == b.1.h));
        assert!(places.windows(2).all(|p| p[0].1.right() <= p[1].1.x));
        assert_eq!(places[0].1.x, MARGIN);
        assert!((places[2].1.right() - (ctx.w - MARGIN)).abs() < 0.01);
        let r = popover(&st, ctx, rect(ctx.w * 0.5, 0.0, 0.0, 0.0), (640.0, 700.0));
        assert_eq!(r.cx(), ctx.w * 0.5);
        assert!(r.bottom() < places[0].1.y);
    }
    #[test]
    fn floating_start_and_search_are_centered_on_each_display() {
        for (w, h) in [(1920.0, 1080.0), (1080.0, 1920.0)] {
            let (ctx, mut st) = screen(w, h);
            for edge in [Edge::Top, Edge::Bottom] {
                st.cfg.bar.edge = edge;
                for (classic, floating) in [(false, true), (true, false)] {
                    st.cfg.bar.classic = classic;
                    st.cfg.bar.floating_panels = floating;
                    for button_x in [80.0, w * 0.4, w - 80.0] {
                        for size in [(640.0, 610.0), (800.0, 475.0)] {
                            let r = start_popover(&st, ctx, rect(button_x, 0.0, 32.0, 32.0), size, false);
                            assert_eq!(r.cx(), w * 0.5);
                            assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= 0.0 && r.bottom() <= h);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn custom_classic_start_follows_its_button_on_both_displays() {
        for (w, h) in [(1920.0, 1080.0), (1080.0, 1920.0)] {
            let (ctx, mut st) = screen(w, h);
            st.cfg.bar.classic = true;
            st.cfg.bar.free_position = true;
            for edge in [Edge::Top, Edge::Bottom] {
                st.cfg.bar.edge = edge;
                for floating in [false, true] {
                    st.cfg.bar.floating_panels = floating;
                    for size in [(640.0, 610.0), (800.0, 475.0)] {
                        let left = start_popover(&st, ctx, rect(20.0, 0.0, 32.0, 32.0), size, false);
                        let right = start_popover(&st, ctx, rect(w - 52.0, 0.0, 32.0, 32.0), size, false);
                        assert_eq!(left.x, MARGIN);
                        assert_eq!(right.right(), w - MARGIN);
                        assert!(left.cx() < w * 0.5 && right.cx() > w * 0.5);
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        st.cfg.general.greeting = true;
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
