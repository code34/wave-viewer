//! Front-panel banks. Indices above 78 map to the renderer's uniform slots.
use eframe::egui::*;

pub struct Pixels {
    pub bank: [usize; 2],
    pub values: [f32; 128],
    pub epoch: u32,
    pub write: bool,
    pub at: [i32; 2],
    step: u32,
}
pub const BANKS: [&[(&str, &[usize])]; 2] = [
    &[
        ("LEVEL", &[56, 57, 94]),
        ("CELL", &[90, 91]),
        ("OFFSET", &[92, 93]),
        ("RED", &[81, 82, 83]),
        ("GREEN", &[84, 85, 86]),
        ("BLUE", &[87, 88, 89]),
        ("GATE", &[95, 127]),
        ("WRITE", &[96, 97, 98]),
        ("INK", &[99, 100, 101]),
    ],
    &[
        ("STATE", &[58, 59]),
        ("NORTH", &[104, 105, 106]),
        ("CENTER", &[107, 108, 109]),
        ("SOUTH", &[110, 111, 112]),
        ("SPACING", &[113, 114, 115]),
        ("RULE", &[116, 117, 126]),
        ("BIRTH", &[118]),
        ("SURVIVE", &[119]),
        ("CLOCK", &[58, 59]),
    ],
];
pub fn spec(id: usize) -> (&'static str, f32, f32, f32) {
    match id {
        81..=89 => (
            ["R in", "G in", "B in"][(id - 81) % 3],
            -4.,
            4.,
            if (id - 81) % 4 == 0 { 1. } else { 0. },
        ),
        90 | 91 => (if id == 90 { "Width" } else { "Height" }, 1., 128., 2.),
        92 | 93 => (if id == 92 { "X px" } else { "Y px" }, -2048., 2048., 0.),
        94 => ("Levels", 0., 256., 0.),
        95 => ("Threshold", -2., 2., 0.5),
        96 | 97 => (if id == 96 { "X px" } else { "Y px" }, 0., 8192., 0.),
        98 => ("Radius", 0., 128., 0.),
        99..=101 => (
            ["Red", "Green", "Blue"][id - 99],
            -4.,
            4.,
            [1., 0.3, 0.][id - 99],
        ),
        104..=112 => (
            ["NW", "N", "NE", "W", "C", "E", "SW", "S", "SE"][id - 104],
            -4.,
            4.,
            if id % 2 == 1 { 0.25 } else { 0. },
        ),
        113 | 114 => (if id == 113 { "X px" } else { "Y px" }, 1., 128., 1.),
        115 => ("Edge", 0., 2., 1.),
        116 => ("Rule", 0., 1., 0.),
        117 => ("Live", 0., 1., 0.5),
        118 => ("Birth mask", 0., 511., 8.),
        119 => ("Survive mask", 0., 511., 12.),
        126 => ("Limit", 0., 1., 0.),
        127 => ("Gate", 0., 1., 0.),
        _ => ("", 0., 1., 0.),
    }
}
pub fn display(id: usize, v: f32) -> String {
    match id {
        115 => ["Clamp", "Wrap", "Zero"][v.round() as usize].into(),
        116 => if v >= 0.5 { "Cells" } else { "Kernel" }.into(),
        126 | 127 => if v >= 0.5 { "ON" } else { "OFF" }.into(),
        94 if v < 1.5 => "OFF".into(),
        118 | 119 => format!("{:09b}", v.round() as u16),
        90..=94 | 96..=98 | 113 | 114 => format!("{v:.0}"),
        _ => format!("{v:.2}"),
    }
}
impl Default for Pixels {
    fn default() -> Self {
        Self {
            bank: [0; 2],
            values: std::array::from_fn(|id| spec(id).3),
            epoch: 0,
            write: false,
            at: [0; 2],
            step: 0,
        }
    }
}
impl Pixels {
    pub fn upload(&self, u: &mut [f32; 128], p: &[f32; 60], modulation: [f32; 2]) {
        u[79..].copy_from_slice(&self.values[79..]);
        for i in [
            90, 91, 92, 93, 94, 96, 97, 98, 113, 114, 115, 116, 118, 119, 126, 127,
        ] {
            u[i] = u[i].round();
        }
        u[79] = p[56] + modulation[0];
        u[80] = p[57];
        u[96] = self.at[0] as f32;
        u[97] = self.at[1] as f32;
        if !self.write {
            u[98] = -1.;
        }
        u[102] = p[58] + modulation[1];
        u[103] = p[59];
        u[120] = self.epoch as f32;
        u[122] = self.step as f32;
    }
    pub fn controls(&mut self, ui: &mut Ui, b: Rect, slot: usize, col: Color32, bg: Color32) {
        let page = self.bank[slot];
        let banks = BANKS[slot];
        let y = b.bottom() - 31.;
        let area = Rect::from_center_size(pos2(b.center().x, y), vec2(b.width() - 10., 20.));
        let button = |id: usize, x: f32, w: f32, title: &str| {
            let r = Rect::from_min_size(pos2(x, area.top()), vec2(w, 20.));
            let res = ui.interact(r, ui.id().with(("bank", slot, id)), Sense::click());
            ui.painter()
                .rect_filled(r, 2., if res.hovered() { col } else { bg });
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                title,
                FontId::monospace(10.),
                if res.hovered() { bg } else { col },
            );
            res
        };
        let x = area.left();
        let w = area.width();
        if button(0, x, 19., "◀").clicked() {
            self.bank[slot] = (page + banks.len() - 1) % banks.len();
        }
        if button(1, area.right() - 19., 19., "▶").clicked() {
            self.bank[slot] = (page + 1) % banks.len();
        }
        let extra = match (slot, page) {
            (0, 7 | 8) => {
                if self.write {
                    "ARM"
                } else {
                    "OFF"
                }
            }
            (1, 8) => {
                if self.values[121] > 0. {
                    "RUN"
                } else {
                    "HOLD"
                }
            }
            (1, 0) => "RST",
            _ => "",
        };
        let ew = if extra.is_empty() { 0. } else { 34. };
        let title = if page == 8 && slot == 1 {
            "CLOCK"
        } else {
            banks[page].0
        };
        let response = button(2, x + 21., w - 42. - ew, title)
            .on_hover_text("Select knob bank · arrows cycle banks");
        response.context_menu(|ui| {
            for (k, (label, _)) in banks.iter().enumerate() {
                if ui.selectable_label(k == page, *label).clicked() {
                    self.bank[slot] = k;
                    ui.close_menu()
                }
            }
        });
        if response.clicked() {
            self.bank[slot] = (page + 1) % banks.len();
        }
        if ew > 0. && button(3, area.right() - 53., 32., extra).clicked() {
            match (slot, page) {
                (0, _) => self.write = !self.write,
                (1, 0) => self.epoch += 1,
                _ => self.values[121] = 1. - self.values[121],
            }
        }
        if slot == 1 && page == 8 {
            let r = Rect::from_center_size(b.center_bottom() - vec2(0., 10.), vec2(54., 16.));
            if ui
                .interact(r, ui.id().with("single step"), Sense::click())
                .clicked()
            {
                self.values[121] = 1.;
                self.step += 1;
            }
        }
    }
}
