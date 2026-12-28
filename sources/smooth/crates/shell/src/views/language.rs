//! A small keyboard-layout chooser that grows from the status island.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;

const WIDTH: f32 = 340.0;
const PAD: f32 = 16.0;
const ROW: f32 = 44.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    (WIDTH.min(ctx.w - 24.0), (PAD * 2.0 + 40.0 + st.input_layouts.len().max(1) as f32 * ROW + 44.0).min(392.0).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(30.0);
    ui.icon_button(head.cut_right(30.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(tr("Keyboard layout"), head, 15.0, 600, ui.c.text);
    a.cut_top(10.0);
    let mut foot = a.cut_bottom(36.0);
    a.cut_bottom(8.0);
    ui.icon_button(foot.cut_right(34.0), g::SETTINGS, tr("Settings"), Act::Url("ms-settings:typing".into()));
    ui.text("Win + Space", foot, 12.0, 400, ui.c.dim);
    if ui.st.input_layouts.is_empty() {
        ui.center(tr("Not available"), a, 13.0, 400, ui.c.dim);
    } else {
        ui.out.body = Some((a, ui.st.input_layouts.len() as f32 * ROW));
    }
}

pub fn body(ui: &mut Ui) {
    let mut a = ui.p.area();
    let c = ui.c;
    for l in &ui.st.input_layouts {
        let r = a.cut_top(ROW).inset(0.0, 2.0);
        let on = l.hkl == ui.st.layout_hkl;
        ui.p.fill(r, 12.0, if on { c.accent.alpha(0.22) } else { c.card });
        let mut line = r.inset(12.0, 0.0);
        let chip = line.cut_left(42.0).center(34.0, 23.0);
        ui.p.fill(chip, 7.0, c.accent.alpha(0.18));
        ui.center(&l.code, chip, 11.5, 600, c.text);
        line.cut_left(8.0);
        if on { ui.p.icon(g::CHECK, line.cut_right(22.0), 13.0, c.accent); }
        ui.text(&l.name, line, 13.0, if on { 600 } else { 400 }, c.text);
        ui.spot(r, &l.name, 12.0, Act::InputLayout(l.hkl)).role = Role::Radio(on);
    }
}
