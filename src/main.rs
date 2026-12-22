#![windows_subsystem = "windows"]
mod audio;
mod patch;
mod pixels;
use audio::*;
use eframe::{
    egui::{Color32 as C, *},
    egui_glow,
};
use patch::Patch;
use std::{
    f32::consts::TAU,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use wave_viewer::Renderer;
const BG: C = C::from_rgb(15, 22, 29);
const PANEL: C = C::from_rgb(35, 51, 65);
const HEAD: C = C::from_rgb(51, 71, 86);
const CYAN: C = C::from_rgb(97, 221, 202);
const GOLD: C = C::from_rgb(255, 186, 83);
const DIM: C = C::from_rgb(143, 171, 190);
const DEFAULT: [f32; 60] = [
    0., 0., 11., 75., 0.38, 70., 5., 120., 0.2, 280., 0.4, 1., 0.8, 0.2, 256., 256., 1.2, 0.85,
    0.25, 0.8, 1.1, 8., 20000., 4., 1., 1., 1., 0., 0.06, 0.5, 5., 0.65, 0.5, 1.2, 4., 0.55, 1.,
    35., 0.1, 24., 1., 1., 0.75, 1.02, 1.5, 0., 1., 1., 0.06, 0.6, 1., 0.45, 0.55, 2., 1., 0., 1.,
    0., 0.5, 0.8,
];
const PARAM: [(&str, f32, f32); 60] = [
    ("Gain dB", -36., 24.),
    ("Offset s", -2., 2.),
    ("FFT", 8., 13.),
    ("Overlap %", 0., 95.),
    ("Threshold", 0.01, 1.8),
    ("Hold ms", 10., 500.),
    ("Attack ms", 1., 500.),
    ("Decay ms", 1., 800.),
    ("Sustain", 0., 1.),
    ("Release ms", 1., 2000.),
    ("Rate Hz", 0., 6.),
    ("Depth", 0., 2.),
    ("Audio A", -1., 2.),
    ("LFO B", -1., 2.),
    ("Grid X", 16., 512.),
    ("Grid Y", 16., 512.),
    ("Amount", 0., 3.),
    ("Inertia", 0., 0.99),
    ("Roughness", 0., 1.),
    ("Metallic", 0., 1.),
    ("Threshold", 0., 3.),
    ("Radius px", 0., 32.),
    ("Count", 0., 60000.),
    ("Life s", 0.1, 12.),
    ("Exposure", 0.05, 3.),
    ("Zoom", 0.3, 3.),
    ("Grain px", 1., 32.),
    ("Rate Hz", 0., 30.),
    ("Depth", 0., 0.25),
    ("Rate Hz", 0., 5.),
    ("Octaves", 1., 9.),
    ("Falloff", 0., 1.),
    ("Mix", 0., 1.),
    ("Angle", -3.14, 3.14),
    ("Twist", -14., 14.),
    ("Radius", 0.01, 2.),
    ("Gain", 0., 3.),
    ("Width", 1., 100.),
    ("Shift", 0., 0.5),
    ("Rows", 2., 128.),
    ("Mix", 0., 1.),
    ("Gamma", 0.1, 3.),
    ("Decay", 0., 0.99),
    ("Zoom", 0.8, 1.2),
    ("Factor", 0.2, 6.),
    ("Pan X", -0.5, 0.5),
    ("Hold s", 0.05, 8.),
    ("Mix", 0., 1.),
    ("Gap", 0., 0.4),
    ("Angle", -3.14, 3.14),
    ("Rate Hz", 0., 6.),
    ("Depth", 0., 1.),
    ("Amount", -0.9, 2.),
    ("Power", 0.2, 5.),
    ("Level", 0., 1.),
    ("Bias", 0., 1.),
    ("Gain", -4., 4.),
    ("Bias", -2., 2.),
    ("Coupling", 0., 1.),
    ("Memory", 0., 1.),
];
const RACK: [(&str, usize, usize, usize, usize); 29] = [
    ("WAV INPUT", 0, 0, 0, 2),
    ("FFT ANALYZER", 0, 1, 2, 4),
    ("TRANSIENT", 0, 2, 4, 6),
    ("ADSR", 1, 0, 6, 10),
    ("LFO", 1, 1, 10, 12),
    ("CV MIXER", 1, 2, 12, 14),
    ("SURFACE MESH", 2, 0, 14, 16),
    ("DISPLACEMENT", 2, 1, 16, 18),
    ("RASTERIZER", 3, 0, 18, 20),
    ("BLOOM", 4, 0, 20, 22),
    ("PARTICLES", 4, 1, 22, 24),
    ("VIDEO OUT", 5, 0, 24, 26),
    ("RANDOM", 2, 2, 26, 28),
    ("WAVE", 3, 1, 28, 30),
    ("FRACTAL", 5, 1, 30, 32),
    ("MORPH", 0, 3, 32, 34),
    ("VORTEX", 1, 3, 34, 36),
    ("FLARE", 2, 3, 36, 38),
    ("GLITCH", 3, 3, 38, 40),
    ("INVERT", 4, 3, 40, 42),
    ("FEEDBACK", 5, 3, 42, 44),
    ("ZOOM", 0, 4, 44, 46),
    ("FREEZE", 1, 4, 46, 48),
    ("BREAK", 2, 4, 48, 50),
    ("PULSE", 3, 4, 50, 52),
    ("DISTORT", 4, 4, 52, 54),
    ("BLACKOUT", 5, 4, 54, 56),
    ("PIXEL", 3, 2, 56, 58),
    ("INTERACTIONS", 4, 2, 58, 60),
];
const ROWS: [&str; 6] = [
    "DEFORM",
    "BLOOM",
    "PARTICLES",
    "FEEDBACK",
    "INVERT",
    "BLACKOUT",
];
#[derive(Clone, Copy)]
struct Palette {
    bg: C,
    panel: C,
    head: C,
    cyan: C,
    gold: C,
    dim: C,
    text: C,
    scope: C,
}
fn theme_path() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("WaveViewer")
            .join("theme.txt"),
    )
}
fn apply_theme(ctx: &Context, light: bool) -> Palette {
    let theme = if light { Theme::Light } else { Theme::Dark };
    let col = if light {
        Palette {
            bg: C::from_rgb(240, 245, 249),
            panel: C::from_rgb(222, 232, 240),
            head: C::from_rgb(191, 210, 223),
            cyan: C::from_rgb(0, 105, 104),
            gold: C::from_rgb(158, 76, 0),
            dim: C::from_rgb(55, 79, 98),
            text: C::from_rgb(14, 32, 49),
            scope: C::WHITE,
        }
    } else {
        Palette {
            bg: BG,
            panel: PANEL,
            head: HEAD,
            cyan: CYAN,
            gold: GOLD,
            dim: DIM,
            text: C::WHITE,
            scope: C::from_rgb(10, 17, 23),
        }
    };
    ctx.set_theme(theme);
    let mut style = Style::default();
    style.visuals = if light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    style.visuals.panel_fill = col.bg;
    style.visuals.window_fill = col.bg;
    style.visuals.widgets.inactive.bg_fill = col.head;
    style.visuals.widgets.inactive.weak_bg_fill = col.head;
    style.visuals.selection.bg_fill = if light {
        C::from_rgb(149, 218, 206)
    } else {
        C::from_rgb(28, 114, 118)
    };
    style.override_font_id = Some(FontId::monospace(12.));
    style.spacing.item_spacing = vec2(6., 4.);
    ctx.set_style_of(theme, style);
    col
}
fn paint_switch(ui: &Ui, b: Rect, on: &mut bool) {
    if !ui.rect_contains_pointer(b) {
        return;
    }
    ui.input(|k| {
        if k.pointer.secondary_down() || k.pointer.secondary_pressed() {
            *on = false
        } else if k.pointer.primary_down() || k.pointer.primary_pressed() {
            *on = true
        }
    })
}
fn seed() -> f32 {
    (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos()
        % 16000000) as f32
}
const CABLES: [C; 10] = [
    C::from_rgb(39, 225, 199),
    C::from_rgb(255, 173, 54),
    C::from_rgb(102, 170, 255),
    C::from_rgb(255, 101, 142),
    C::from_rgb(175, 133, 255),
    C::from_rgb(160, 226, 76),
    C::from_rgb(255, 221, 84),
    C::from_rgb(248, 102, 65),
    C::from_rgb(223, 130, 245),
    C::from_rgb(230, 239, 250),
];
fn wire_points(a: Pos2, b: Pos2) -> Vec<Pos2> {
    let delta = b - a;
    let reach = (delta.x.abs() * 0.43).clamp(23., 240.);
    let sag = if delta.length() < 60. {
        32.
    } else {
        (delta.length() * 0.13).clamp(16., 65.)
    };
    let c = a + vec2(reach, sag);
    let d = b + vec2(-reach, sag);
    let steps = (delta.length() / 9.).clamp(24., 150.) as usize;
    (0..=steps)
        .map(|k| {
            let t = k as f32 / steps as f32;
            let v = 1. - t;
            a + (c - a) * (3. * v * v * t) + (d - a) * (3. * v * t * t) + delta * (t * t * t)
        })
        .collect()
}
fn wire_distance(p: Pos2, points: &[Pos2]) -> f32 {
    points
        .windows(2)
        .map(|pair| {
            let v = pair[1] - pair[0];
            let t = ((p - pair[0]).dot(v) / v.length_sq().max(0.0001)).clamp(0., 1.);
            p.distance(pair[0] + v * t)
        })
        .fold(f32::INFINITY, f32::min)
}
struct App {
    pixels: pixels::Pixels,
    cv_fft: Analyzer,
    cv_samples: Vec<f32>,
    cv_hop: usize,
    env_start: f32,
    bipolar: bool,
    cable_colors: std::collections::HashMap<(usize, usize), usize>,
    moving: Option<((usize, usize), bool)>,
    palette: Option<((usize, usize), Pos2)>,
    visible: [bool; 29],
    patch: Patch,
    seed: f32,
    light: bool,
    colors: Palette,
    gpu: Option<Arc<Mutex<Renderer>>>,
    track: Track,
    player: Option<Player>,
    an: Analyzer,
    pos: f32,
    playing: bool,
    repeat: bool,
    prev: Instant,
    clock: f32,
    phase: f32,
    trigger: f32,
    env: f32,
    mixed: f32,
    last_fft: f32,
    peak: f32,
    p: [f32; 60],
    u: [f32; 128],
    seq: [[bool; 16]; 6],
    bpm: f32,
    bpm_state: &'static str,
    pads: [bool; 16],
    step: usize,
    detached: bool,
    pin: bool,
    message: String,
    fps: f32,
    history: [[f32; 96]; 8],
    fullscreen: bool,
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        let light = theme_path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .is_some_and(|s| s.trim() == "light");
        let colors = apply_theme(&cc.egui_ctx, light);
        let gpu = Arc::new(Mutex::new(unsafe { Renderer::new()? }));
        let mut a = Self::setup(Some(gpu), Player::new(), light, colors);
        if let Some(path) = std::env::args_os().skip(1).find(|a| a != "--monitor") {
            a.open(std::path::Path::new(&path))
        } else {
            a.cue(0., false)
        }
        Ok(a)
    }
    fn setup(
        gpu: Option<Arc<Mutex<Renderer>>>,
        player: Option<Player>,
        light: bool,
        colors: Palette,
    ) -> Self {
        Self {
            bipolar: false,
            patch: Patch::default(),
            pixels: pixels::Pixels::default(),
            cv_fft: Analyzer::default(),
            cv_samples: vec![0.; 256],
            cv_hop: 0,
            env_start: -100.,
            cable_colors: Default::default(),
            moving: None,
            palette: None,
            visible: std::array::from_fn(|i| !(15..=26).contains(&i)),
            seed: seed(),
            light,
            colors,
            gpu,
            track: Track::demo(),
            player,
            an: Analyzer::default(),
            pos: 0.,
            playing: false,
            repeat: true,
            prev: Instant::now(),
            clock: 0.,
            phase: 0.,
            trigger: -100.,
            env: 0.,
            mixed: 0.,
            last_fft: -10.,
            peak: 0.,
            p: DEFAULT,
            u: [0.; 128],
            seq: [[false; 16]; 6],
            bpm: 120.,
            bpm_state: "REF",
            pads: [false; 16],
            step: 0,
            detached: std::env::args_os().any(|a| a == "--monitor"),
            pin: false,
            message: String::new(),
            fps: 60.,
            history: [[0.; 96]; 8],
            fullscreen: false,
        }
    }
    fn open(&mut self, path: &std::path::Path) {
        match Track::load(path) {
            Ok(t) => {
                self.track = t;
                let detected = audio::tempo(&self.track);
                self.bpm = detected.unwrap_or(120.);
                self.bpm_state = if detected.is_some() { "AUTO" } else { "BPM ?" };
                self.cue(0., false)
            }
            Err(e) => self.message = e,
        }
    }
    fn cue(&mut self, pos: f32, play: bool) {
        self.message.clear();
        self.pos = pos;
        self.clock = pos;
        self.env_start = -100.;
        self.u[44] = 0.;
        self.trigger = -100.;
        self.last_fft = -10.;
        self.peak = 0.;
        self.mixed = 0.;
        self.playing = play;
        if let Some(p) = &mut self.player {
            if let Err(e) = p.cue(&self.track, pos, play) {
                self.message = e;
                self.playing = false
            }
        } else {
            self.message = "No audio device · silent preview".into()
        }
    }
    fn toggle(&mut self) {
        if self.pos >= self.track.duration() {
            self.cue(0., true);
            return;
        }
        self.playing = !self.playing;
        if let Some(p) = &self.player {
            if self.playing {
                p.sink.play()
            } else {
                p.sink.pause()
            }
        }
    }
    fn tick(&mut self) {
        let dt = self.prev.elapsed().as_secs_f32().min(0.1);
        self.prev = Instant::now();
        self.fps = 0.93 * self.fps + 0.07 / dt.max(0.001);
        if self.playing {
            self.pos = self
                .player
                .as_ref()
                .map(|p| {
                    if p.sink.empty() {
                        self.track.duration()
                    } else {
                        p.offset + p.sink.get_pos().as_secs_f32()
                    }
                })
                .unwrap_or(self.pos + dt);
            if self.pos >= self.track.duration() {
                if self.repeat {
                    self.cue(0., true)
                } else {
                    self.playing = false;
                    self.pos = self.track.duration()
                }
            }
        }
        let p = &self.p;
        // Keep the procedural monitor alive at rest for patch editing.
        self.clock += dt;
        let n = 1usize << (p[2].round() as usize);
        let hop = n as f32 * (1. - p[3] * 0.01) / self.track.rate as f32;
        // A control is a spatially constant signal. A texture returning to
        // a control jack is probed at its centre on the previous frame.
        let mut signal = self
            .gpu
            .as_ref()
            .and_then(|gpu| gpu.lock().ok().map(|r| r.levels))
            .unwrap_or([0.; 29]);
        let mut mix = 0f32;
        let mut grain = p[26];
        let mut modulation = [0.; 2];
        for id in self.patch.order() {
            let sources = || {
                self.patch
                    .edges
                    .iter()
                    .filter(|&&(_, d)| d == id)
                    .map(|&(s, _)| s)
            };
            let source = sources().next();
            let input = source.map_or(0., |s| signal[s]);
            match id {
                0 => {
                    if !self.playing || (self.pos - self.last_fft).abs() >= hop {
                        self.an.run(
                            &self.track,
                            (self.pos + p[1]).max(0.),
                            n,
                            10f32.powf(p[0] / 20.),
                        );
                        self.last_fft = self.pos;
                    }
                    signal[0] =
                        self.an.bands.iter().map(|v| v * v).sum::<f32>().sqrt() * (1. + input);
                }
                1 => {
                    signal[1] = if source == Some(0) {
                        let [lo, mid, hi] = self.an.bands;
                        let energy = (lo * lo + mid * mid + hi * hi).sqrt();
                        (lo + 0.35 * mid + 0.15 * hi) * input / energy.max(1e-8)
                    } else {
                        let len = (n / 32).clamp(8, 256);
                        self.cv_samples.rotate_left(1);
                        self.cv_samples[255] = input;
                        self.cv_hop += 1;
                        if self.cv_hop >= (len as f32 * (1. - p[3] / 100.)) as usize
                            || self.cv_hop == 1 && self.u[17] == 0.
                        {
                            self.cv_hop = 0;
                            self.cv_fft.control_fft(&self.cv_samples[256 - len..])
                        } else {
                            self.u[17]
                        }
                    };
                }
                2 => {
                    let energy = input.abs();
                    if energy > p[4]
                        && energy > self.peak * 1.12
                        && self.clock - self.trigger > p[5] * 0.001
                    {
                        self.trigger = self.clock
                    }
                    self.peak = energy;
                    signal[2] = if source.is_some() && self.clock - self.trigger < p[5] * 0.001 {
                        1.
                    } else {
                        0.
                    };
                }
                3 => {
                    if input > 0.1 && self.u[44] <= 0.1 {
                        self.env_start = self.clock
                    }
                    self.u[44] = input;
                    let age = (self.clock - self.env_start) * 1000.;
                    let gate = p[5].max(p[6] + p[7]);
                    self.env = if source.is_none() {
                        0.
                    } else if age < p[6] {
                        age / p[6]
                    } else if age < p[6] + p[7] {
                        1. - (1. - p[8]) * (age - p[6]) / p[7]
                    } else {
                        p[8] * (1. - (age - gate).max(0.) / p[9]).max(0.)
                    };
                    signal[3] = self.env;
                }
                4 => {
                    self.phase = (self.phase + dt * p[10] * TAU * (1. + input)) % TAU;
                    signal[4] = self.phase.sin() * p[11];
                }
                5 => {
                    signal[5] = sources()
                        .map(|s| signal[s] * if s == 4 { p[13] } else { p[12] })
                        .sum()
                }
                7 => mix = sources().filter(|&s| s < 6).map(|s| signal[s]).sum(),
                27 | 28 => {
                    if sources().any(|s| s >= 6) {
                        modulation[id - 27] = sources().filter(|&s| s < 6).map(|s| signal[s]).sum();
                    }
                }
                12 => grain = (p[26] * (1. + input)).clamp(1., 256.),
                _ => {}
            }
        }
        let lfo = signal[4];
        self.mixed += (mix - self.mixed) * (1. - p[17].powf(dt * 60.));
        self.step = ((self.pos * self.bpm / 15.) as usize) % 16;
        let u = &mut self.u;
        u[..15].copy_from_slice(&[
            self.clock,
            self.an.bands[0],
            self.an.bands[1],
            self.an.bands[2],
            self.env,
            lfo,
            self.mixed,
            p[14],
            p[16],
            p[18],
            p[19],
            p[20],
            p[21],
            p[22],
            p[23],
        ]);
        u[51..79].copy_from_slice(&p[28..56]);
        self.pixels.upload(u, p, modulation);
        for (row, (index, boost)) in [
            (8, 1.0),
            (12, 12.),
            (13, 30000.),
            (65, 0.2),
            (63, 0.5),
            (77, 0.5),
        ]
        .into_iter()
        .enumerate()
        {
            if self.playing && self.seq[row][self.step] {
                u[index] += boost;
            }
        }
        for (i, (idx, v)) in [
            (51, 0.12),
            (53, 8.),
            (55, 1.),
            (57, 9.),
            (59, 2.),
            (13, 60000.),
            (61, 0.42),
            (12, 30.),
            (63, 1.),
            (65, 0.97),
            (67, 2.4),
            (69, 6.),
            (71, 0.2),
            (74, 0.95),
            (75, 1.8),
            (77, 1.),
        ]
        .into_iter()
        .enumerate()
        {
            if self.pads[i] {
                u[idx] = v;
            }
        }
        u[65] = u[65].min(0.99);
        u[63] = u[63].min(1.);
        u[77] = u[77].min(1.);
        u[38] = p[24];
        u[39] = p[25];
        u[40] = p[15];
        u[47] = self.seed;
        u[16..22].copy_from_slice(&signal[..6]);
        u[43] = self.bipolar as u8 as f32;
        u[48] = grain;
        u[49] = p[27];
        u[50] = (!self.patch.path().is_empty()) as u8 as f32;
        for (line, v) in self.history.iter_mut().zip([
            signal[0],
            signal[1],
            if self.clock - self.trigger < 0.045 {
                1.
            } else {
                0.
            },
            self.env,
            lfo,
            signal[5],
            self.an.bands[2],
            self.mixed * p[16],
        ]) {
            line.rotate_left(1);
            line[95] = v;
        }
    }
    fn monitor(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.colored_label(self.colors.cyan, "● MONITOR");
            if ui
                .button(if self.detached { "Dock" } else { "Detach" })
                .clicked()
            {
                self.detached = !self.detached;
                self.fullscreen = false
            }
            if self.detached {
                ui.checkbox(&mut self.pin, "Pin");
                if ui.button("Full").clicked() {
                    self.fullscreen = !self.fullscreen
                }
            }
            let sz = ui.available_size();
            if sz.x > 136. {
                ui.colored_label(self.colors.dim, format!("{:.0} fps  /  GL", self.fps));
            }
        });
        let rect = ui.available_rect_before_wrap();
        let Some(gpu) = self.gpu.clone() else { return };
        let path = self.patch.path();
        let probes = self.patch.probes();
        if self.pixels.write && path.contains(&27) {
            let pick = ui
                .interact(rect, ui.id().with("write address"), Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::Crosshair);
            if pick.clicked() || pick.dragged() {
                if let Some(pos) = pick.interact_pointer_pos() {
                    let v = (pos - rect.min) * ui.ctx().pixels_per_point();
                    self.pixels.at = [v.x.max(0.) as i32, v.y.max(0.) as i32];
                }
            }
        }
        let u = self.u;
        if rect.width() > 1. && rect.height() > 1. {
            ui.painter().add(PaintCallback {
                rect,
                callback: Arc::new(egui_glow::CallbackFn::new(move |_, _| {
                    if let Ok(mut r) = gpu.lock() {
                        unsafe { r.draw(u, &path, &probes) }
                    }
                })),
            });
        }
    }
    fn close_module(&mut self, id: usize) {
        self.visible[id] = false;
        self.patch.remove(id);
        self.message.clear();
    }
    fn add_module(&mut self, id: usize) {
        self.visible[id] = true;
        self.message.clear();
        if (id == 11 || id == 12)
            && self.visible[11]
            && self.visible[12]
            && self.patch.path().is_empty()
        {
            self.patch.edges.retain(|&(_, d)| d != 11);
            self.patch.edges.push((12, 11));
        }
    }
    fn rack(&mut self, ui: &mut Ui) {
        let w = ui.available_width().max(930.);
        let core = !self.visible[15..=26].iter().any(|&v| v);
        let rows = if core { 3. } else { 5. };
        let h = (ui.available_height() - 25.).clamp(142. * rows, 195. * rows);
        let (r, _) = ui.allocate_exact_size(vec2(w, h + 24.), Sense::hover());
        let painter = ui.painter().clone();
        let dx = w / 6.;
        let dy = h / rows;
        let origin = r.min + vec2(0., 22.);
        for (i, s) in [
            "SOURCE", "CONTROL", "GEOMETRY", "RENDER", "OPTICS", "OUTPUT",
        ]
        .iter()
        .enumerate()
        {
            painter.text(
                r.min + vec2(i as f32 * dx + 5., 3.),
                Align2::LEFT_TOP,
                format!("0{}  {}", i + 1, s),
                FontId::monospace(11.),
                self.colors.dim,
            );
        }
        let card = |i: usize| {
            let (_, x, y, _, _) = RACK[i];
            Rect::from_min_size(
                origin + vec2(dx * x as f32 + 5., dy * y as f32 + 2.),
                vec2(dx - 14., dy - 10.),
            )
        };
        let port = |i: usize, out: bool| {
            let b = card(i);
            pos2(if out { b.right() } else { b.left() }, b.bottom() - 10.)
        };
        let pointer = ui.input(|s| s.pointer.interact_pos());
        let target =
            |old: (usize, usize), out: bool, id: usize| if out { (id, old.1) } else { (old.0, id) };
        // A short section of cable is also grabbable so branches sharing a jack can be selected.
        let mut grip = None;
        if let Some(pos) = pointer.filter(|&p| ui.clip_rect().contains(p) && self.palette.is_none())
        {
            let mut best = f32::INFINITY;
            for &(src, dst) in &self.patch.edges {
                let a = port(src, true);
                let b = port(dst, false);
                if pos.distance(a).min(pos.distance(b)) > 26. {
                    continue;
                }
                let dist = wire_distance(pos, &wire_points(a, b));
                let out = pos.distance(a) < pos.distance(b);
                let d = pos.distance(if out { a } else { b });
                if (d <= 8. || dist < 4.5) && dist + d * 0.1 <= best {
                    best = dist + d * 0.1;
                    grip = Some(((src, dst), out));
                }
            }
        }
        if self.moving.is_none()
            && self.patch.selected.is_none()
            && ui.input(|s| s.pointer.primary_pressed())
        {
            self.moving = grip;
        }
        if ui.input(|k| k.key_pressed(Key::Escape) || !k.focused || k.pointer.secondary_pressed()) {
            self.moving = None;
            self.patch.selected = None;
        }
        let mut just_moved = false;
        if let Some((old, out)) = self.moving {
            if ui.input(|s| s.pointer.primary_released() || !s.pointer.primary_down()) {
                self.moving = None;
                if !ui.input(|s| s.pointer.primary_clicked()) {
                    just_moved = true;
                    self.message.clear();
                    if let Some(pos) = pointer.filter(|p| ui.clip_rect().contains(*p)) {
                        let dest = (0..RACK.len()).filter(|&id| self.visible[id]).find(|&id| {
                            Rect::from_center_size(
                                port(id, out) + vec2(if out { -11. } else { 11. }, 0.),
                                vec2(36., 24.),
                            )
                            .contains(pos)
                        });
                        if let Some(id) = dest {
                            let new = target(old, out, id);
                            if let Some(next) = self.patch.rerouted(old, new) {
                                self.patch = next;
                                if let Some(color) = self.cable_colors.remove(&old) {
                                    self.cable_colors.insert(new, color);
                                }
                            } else if new != old {
                                self.message =
                                    "Cannot reconnect here · original cable retained".into()
                            }
                        }
                    }
                }
            }
        }
        if self.moving.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if grip.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        let path = self.patch.path();
        for (i, &(title, _, _, first, end)) in RACK.iter().enumerate() {
            let b = card(i);
            if core && (15..=26).contains(&i) {
                continue;
            }
            if !self.visible[i] {
                let add = Rect::from_center_size(b.center(), vec2(b.width() - 20., 28.));
                let hit = ui
                    .interact(add, ui.id().with(("add", i)), Sense::click())
                    .on_hover_text("Restore module with previous knob values");
                painter.text(
                    add.center(),
                    Align2::CENTER_CENTER,
                    format!("+ {title}"),
                    FontId::monospace(11.),
                    if hit.hovered() {
                        self.colors.cyan
                    } else {
                        self.colors.dim
                    },
                );
                if hit.clicked() {
                    self.add_module(i);
                }
                continue;
            }
            let cross = Rect::from_min_size(b.right_top() - vec2(21., 0.), vec2(21., 21.));
            let close = ui
                .interact(cross, ui.id().with(("close", i)), Sense::click())
                .on_hover_text("Close module · restore from Modules");
            if close.clicked() {
                self.close_module(i);
                continue;
            }
            painter.rect_filled(b, 4., self.colors.panel);
            painter.rect_filled(
                Rect::from_min_size(b.min, vec2(b.width(), 21.)),
                3.,
                self.colors.head,
            );
            painter.text(
                b.min + vec2(7., 10.),
                Align2::LEFT_CENTER,
                title,
                FontId::monospace(12.),
                self.colors.text,
            );

            painter.text(
                cross.center(),
                Align2::CENTER_CENTER,
                "×",
                FontId::monospace(16.),
                if close.hovered() {
                    self.colors.gold
                } else {
                    self.colors.text
                },
            );
            if i == 11 {
                let range = Rect::from_center_size(
                    b.center_top() + vec2(b.width() * 0.5 - 49., 10.),
                    vec2(54., 19.),
                );
                let res = ui
                    .interact(range, ui.id().with("voltage range"), Sense::click())
                    .on_hover_text("Output range · click to switch between 0…1 and −1…+1");
                if res.clicked() {
                    self.bipolar = !self.bipolar;
                }
                painter.text(
                    range.center(),
                    Align2::CENTER_CENTER,
                    if self.bipolar { "±1" } else { "0…1" },
                    FontId::monospace(11.),
                    self.colors.cyan,
                );
            }
            if (6..=10).contains(&i) || i >= 13 {
                let title_rect = Rect::from_min_size(b.min, vec2(b.width() - 21., 21.));
                let button = ui
                    .interact(title_rect, ui.id().with(("insert", i)), Sense::click())
                    .on_hover_text("Click to insert before VIDEO OUT or bypass this stage");
                let mut switched = button.clicked();
                if i >= 27 && !(i == 28 && self.pixels.bank[1] == 8) {
                    let face =
                        Rect::from_center_size(b.center_bottom() - vec2(0., 10.), vec2(58., 17.));
                    let power = ui
                        .interact(face, ui.id().with(("power", i)), Sense::click())
                        .on_hover_text("Switch this module in or out of the signal path");
                    painter.rect_filled(
                        face,
                        3.,
                        if power.hovered() {
                            self.colors.head
                        } else {
                            self.colors.bg
                        },
                    );
                    painter.circle_filled(
                        face.left_center() + vec2(7., 0.),
                        3.,
                        if path.contains(&i) {
                            self.colors.cyan
                        } else {
                            self.colors.dim
                        },
                    );
                    switched |= power.clicked();
                }
                if switched {
                    self.message.clear();
                    self.visible[11] = true;
                    self.visible[12] = true;
                    self.patch.insert_or_remove(i);
                    if i >= 27 {
                        self.pixels.epoch += 1;
                    }
                    if !path.contains(&i) && !self.patch.path().contains(&i) {
                        self.message = "Cannot insert here · feedback loop".into()
                    }
                }
                painter.text(
                    title_rect.right_center() - vec2(6., 0.),
                    Align2::RIGHT_CENTER,
                    if path.contains(&i) {
                        "ON"
                    } else if i >= 27 {
                        "OFF"
                    } else {
                        "+"
                    },
                    FontId::monospace(11.),
                    if path.contains(&i) {
                        self.colors.cyan
                    } else {
                        self.colors.gold
                    },
                );
            }
            let mut knobs = [0usize; 4];
            let bank = if i >= 27 {
                pixels::BANKS[i - 27][self.pixels.bank[i - 27]].1
            } else {
                for (dst, id) in knobs.iter_mut().zip(first..end) {
                    *dst = id;
                }
                &knobs[..end - first]
            };
            for (column, &j) in bank.iter().enumerate() {
                let (name, lo, hi, default) = if j < 60 {
                    let (n, l, h) = PARAM[j];
                    (n, l, h, DEFAULT[j])
                } else {
                    pixels::spec(j)
                };
                let cw = (b.width() - 6.) / bank.len() as f32;
                let center = b.min
                    + vec2(
                        3. + cw * (column as f32 + 0.5),
                        if i >= 27 {
                            55. + (b.height() - 132.) * 0.45
                        } else {
                            55.
                        },
                    );
                let area = Rect::from_center_size(center, vec2(cw - 1., 63.));
                let res=ui.interact(area,ui.id().with(("knob",i,j)),Sense::click_and_drag()).on_hover_text(format!("{name} · Drag vertically · Shift for fine adjustment · Double-click resets"));
                if matches!(j, 96 | 97) && !res.dragged() {
                    self.pixels.values[j] = self.pixels.at[j - 96] as f32;
                }
                let v = if j < 60 {
                    &mut self.p[j]
                } else {
                    &mut self.pixels.values[j]
                };
                let prev = *v;
                if res.double_clicked() {
                    *v = default
                } else if res.dragged() {
                    let speed = if ui.input(|k| k.modifiers.shift) {
                        0.0001
                    } else {
                        0.006
                    };
                    let delta = res.drag_delta();
                    *v = (*v + (delta.x - delta.y) * speed * (hi - lo)).clamp(lo, hi);
                } else if res.clicked() && matches!(j, 115 | 116 | 126 | 127) {
                    *v = (v.round() + 1.) % (hi + 1.);
                }
                let value = *v;
                if j == 116 && prev.round() != value.round() {
                    self.pixels.epoch += 1;
                }
                if matches!(j, 96 | 97) {
                    self.pixels.at[j - 96] = value.round() as i32;
                }
                let frac = (value - lo) / (hi - lo);
                let radius = (cw * 0.39).min(16.);
                let accent = if res.hovered() || res.dragged() {
                    self.colors.gold
                } else {
                    self.colors.cyan
                };
                painter.circle_filled(center, radius, self.colors.bg);
                let point = |x: f32, r: f32| {
                    let a = 2.35 + 4.72 * x;
                    center + vec2(a.cos(), a.sin()) * r
                };
                for k in 0..24 {
                    let x = k as f32 / 24.;
                    painter.line_segment(
                        [point(x, radius), point(x + 1. / 24., radius)],
                        Stroke::new(1.8_f32, if x < frac { accent } else { self.colors.head }),
                    );
                }
                painter.line_segment(
                    [point(frac, 3.), point(frac, radius - 2.)],
                    Stroke::new(2.0_f32, accent),
                );
                let label = if i == 3 { &name[..1] } else { name };
                painter.text(
                    center - vec2(0., 24.),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::monospace((cw / label.len() as f32 * 1.5).clamp(8., 11.)),
                    self.colors.dim,
                );
                let val = if j >= 79 {
                    pixels::display(j, value)
                } else if j == 2 {
                    format!("{}", 1usize << value.round() as usize)
                } else if hi > 10. {
                    format!("{value:.0}")
                } else {
                    format!("{value:.2}")
                };
                painter.text(
                    center + vec2(0., 24.),
                    Align2::CENTER_CENTER,
                    val,
                    FontId::monospace(10.),
                    self.colors.text,
                );
            }
            if i >= 27 {
                self.pixels
                    .controls(ui, b, i - 27, self.colors.cyan, self.colors.bg);
            }
            for out in [false, true] {
                if out && i == 11 {
                    continue;
                }
                let a = port(i, out);
                let hit = ui
                    .interact(
                        Rect::from_center_size(
                            a + vec2(if out { -13. } else { 13. }, 0.),
                            vec2(34., 19.),
                        ),
                        ui.id().with(("socket", i, out)),
                        Sense::click_and_drag(),
                    )
                    .on_hover_text(if out {
                        "Drag a cable end to another OUT · Click OUT then IN to add a cable"
                    } else {
                        match i {
                            0 => "IN · analysis gain (playback unaffected)",
                            4 => "IN · frequency modulation",
                            12 => "IN · grain modulation",
                            11 => "IN · mono or RGB to display levels",
                            _ => "Drag a cable end to another IN · Right-click to unplug",
                        }
                    });
                if out
                    && self.moving.is_none()
                    && !just_moved
                    && hit.drag_started_by(PointerButton::Primary)
                {
                    self.patch.selected = Some(i);
                    self.message.clear();
                }
                if hit.secondary_clicked() {
                    self.message.clear();
                    self.patch
                        .edges
                        .retain(|&(s, d)| if out { s != i } else { d != i });
                    self.patch.selected = None;
                }
                if !just_moved
                    && self.moving.is_none()
                    && (hit.clicked()
                        || (!out
                            && hit.contains_pointer()
                            && ui.input(|k| k.pointer.primary_released())
                            && self.patch.selected.is_some()))
                {
                    self.message.clear();
                    if out {
                        self.patch.selected = if self.patch.selected == Some(i) {
                            None
                        } else {
                            Some(i)
                        }
                    } else if let Some(from) = self.patch.selected.take() {
                        let old = self.patch.has(from, i);
                        self.patch.toggle(from, i);
                        if !old && !self.patch.has(from, i) {
                            self.message =
                                "Direct feedback loop · choose another destination".into()
                        } else if !old
                            && from >= 6
                            && i >= 6
                            && i != 12
                            && !self.patch.path().contains(&i)
                        {
                            self.message =
                                format!("{} connected · route its OUT to VIDEO OUT", RACK[i].0)
                        }
                    }
                }
                if self.moving.is_some_and(|(old, end)| {
                    end == out && self.patch.rerouted(old, target(old, out, i)).is_some()
                }) || hit.hovered()
                    || out && self.patch.selected == Some(i)
                    || !out
                        && self
                            .patch
                            .selected
                            .is_some_and(|s| self.patch.accepts(s, i))
                {
                    painter.circle_filled(a, 7., self.colors.gold);
                }
                painter.circle_filled(a, 4., self.colors.bg);
                painter.circle_stroke(
                    a,
                    4.,
                    Stroke::new(
                        1.2_f32,
                        if out {
                            self.colors.gold
                        } else {
                            self.colors.cyan
                        },
                    ),
                );
                painter.text(
                    a + vec2(if out { -7. } else { 7. }, 0.),
                    if out {
                        Align2::RIGHT_CENTER
                    } else {
                        Align2::LEFT_CENTER
                    },
                    if out { "OUT" } else { "IN" },
                    FontId::monospace(9.),
                    self.colors.dim,
                );
            }
            if i < 8 && b.height() > 128. {
                let zone = Rect::from_min_max(b.min + vec2(8., 90.), b.max - vec2(8., 21.));
                painter.rect_filled(zone, 2., self.colors.bg);
                for j in 1..8 {
                    let x = zone.left() + zone.width() * j as f32 / 8.;
                    painter.line_segment(
                        [pos2(x, zone.top()), pos2(x, zone.bottom())],
                        Stroke::new(0.5_f32, self.colors.panel),
                    );
                }
                let points = (0..96)
                    .map(|j| {
                        pos2(
                            zone.left() + zone.width() * j as f32 / 95.,
                            zone.center().y
                                - self.history[i][j].clamp(-1.5, 1.5) * zone.height() * 0.32,
                        )
                    })
                    .collect();
                painter.add(Shape::line(
                    points,
                    Stroke::new(
                        1.3_f32,
                        if i == 2 {
                            self.colors.gold
                        } else {
                            self.colors.cyan
                        },
                    ),
                ));
            }
            let readout = match i {
                28 if self.pixels.bank[1] == 8 => "STEP".into(),
                0 => format!("{} Hz", self.track.rate),
                1 => format!("{:+.2}", self.u[17]),
                2 => {
                    if self.clock - self.trigger < 0.14 {
                        "TRIG".into()
                    } else {
                        "ARM".into()
                    }
                }
                3 => format!("{:.3}", self.env),
                4 => format!("{:+.2}", self.u[5]),
                5 => format!("{:+.2}", self.u[21]),
                11 => {
                    if path.is_empty() {
                        "NO SIGNAL".into()
                    } else {
                        "RGB8".into()
                    }
                }
                6 => "XY".into(),
                7 => format!("{:.2}", self.mixed * self.p[16]),
                8 => "GPU".into(),
                9 => "16 TAP".into(),
                10 => "3 LAYERS".into(),
                27 | 28 => {
                    if path.contains(&i) {
                        "ACTIVE".into()
                    } else {
                        "OFF".into()
                    }
                }
                13..=26 => {
                    if path.contains(&i) {
                        "FX ON".into()
                    } else {
                        "OFF".into()
                    }
                }
                12 => format!("#{:06X}", self.seed as u32),
                _ => "LIVE".into(),
            };
            painter.text(
                b.center_bottom() - vec2(0., 10.),
                Align2::CENTER_CENTER,
                readout,
                FontId::monospace(10.),
                self.colors.cyan,
            );
        }
        if let Some(source) = self.patch.selected {
            if let Some(cursor) = ui.input(|k| k.pointer.hover_pos()) {
                painter.line_segment(
                    [port(source, true), cursor],
                    Stroke::new(5.5_f32, self.colors.gold),
                );
            }
        }
        let scope = Rect::from_min_max(
            card(8).left_bottom() + vec2(0., 18.),
            pos2(card(11).right(), card(5).bottom()),
        );
        let scope = Rect::from_min_max(pos2(card(11).left(), card(5).top()), scope.max);
        painter.rect_filled(scope, 4., self.colors.scope);
        painter.text(
            scope.min + vec2(9., 7.),
            Align2::LEFT_TOP,
            "FFT  /  LOG Hz",
            FontId::monospace(11.),
            self.colors.dim,
        );
        let width = (scope.width() - 24.) / 32.;
        let spectrum = if self.patch.has(0, 1) {
            &self.an.spectrum
        } else {
            &self.cv_fft.spectrum
        };
        for (i, v) in spectrum.iter().enumerate() {
            let x = scope.left() + 12. + width * i as f32;
            let y = scope.bottom() - 12.;
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(
                        x,
                        y - (v.sqrt() * 0.8).min(1.) * (scope.height() - 38.) - 1.,
                    ),
                    pos2(x + (width - 1.).max(1.), y),
                ),
                1.,
                if i < 12 {
                    self.colors.cyan
                } else {
                    self.colors.gold
                },
            );
        }
        let cursor = ui.input(|k| k.pointer.hover_pos()).filter(|p| {
            ui.clip_rect().contains(*p)
                && ui.rect_contains_pointer(Rect::from_center_size(*p, vec2(1., 1.)))
        });
        let mut wires = Vec::new();
        let mut nearest = None;
        let mut best = 8.5;
        for &(i, j) in &self.patch.edges {
            let a = port(i, true);
            let b = port(j, false);
            let (a, b) = match (self.moving, pointer) {
                (Some((edge, true)), Some(pos)) if edge == (i, j) => (pos, b),
                (Some((edge, false)), Some(pos)) if edge == (i, j) => (a, pos),
                _ => (a, b),
            };
            let points = wire_points(a, b);
            if let Some(p) = cursor {
                let dist = wire_distance(p, &points);
                if dist < best && p.distance(a) > 6. && p.distance(b) > 6. {
                    best = dist;
                    nearest = Some((i, j));
                }
            }
            let index = self.cable_colors.len() % CABLES.len();
            let color = *self.cable_colors.entry((i, j)).or_insert(index);
            wires.push(((i, j), points, CABLES[color]));
        }
        if let (Some(key), Some(at)) = (nearest, cursor) {
            if ui.input(|k| k.pointer.secondary_clicked()) {
                self.palette = Some((key, at))
            }
        }
        let focus = self
            .moving
            .or(grip)
            .map(|v| v.0)
            .or(self.palette.map(|v| v.0))
            .or(nearest);
        wires.sort_by_key(|(key, _, _)| Some(*key) == focus);
        for (key, points, color) in wires {
            let active = Some(key) == focus;
            let width = if active { 8.0_f32 } else { 5.5 };
            let ends = [points[0], *points.last().unwrap()];
            let outline = C::from_rgb(9, 17, 26);
            painter.add(Shape::line(
                points.clone(),
                Stroke::new(width + 2.6, outline),
            ));
            painter.add(Shape::line(points, Stroke::new(width, color)));
            for p in ends {
                painter.circle_filled(p, 6., outline);
                painter.circle_stroke(p, 4., Stroke::new(2.6_f32, color));
            }
        }
    }
    fn cable_menu(&mut self, ctx: &Context) {
        let Some((key, at)) = self.palette else {
            return;
        };
        if !self.patch.edges.contains(&key) || ctx.input(|k| k.key_pressed(Key::Escape)) {
            self.palette = None;
            return;
        }
        let mut close = false;
        let menu = Area::new(Id::new("wire palette"))
            .order(Order::Foreground)
            .fixed_pos(at)
            .constrain(true)
            .show(ctx, |ui| {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(RichText::new("CABLE COLOR").strong());
                    ui.small(format!("{} → {}", RACK[key.0].0, RACK[key.1].0));
                    for row in 0..2 {
                        ui.horizontal(|ui| {
                            for col in 0..5 {
                                let idx = row * 5 + col;
                                let (rect, res) =
                                    ui.allocate_exact_size(vec2(32., 30.), Sense::click());
                                ui.painter().rect_filled(rect, 4., CABLES[idx]);
                                if self.cable_colors.get(&key) == Some(&idx) {
                                    ui.painter().circle_filled(rect.center(), 5., C::BLACK);
                                }
                                if res.hovered() {
                                    ui.painter().rect_stroke(
                                        rect,
                                        4.,
                                        Stroke::new(2.0_f32, C::BLACK),
                                        StrokeKind::Inside,
                                    );
                                }
                                if res.clicked() {
                                    self.cable_colors.insert(key, idx);
                                    close = true
                                }
                            }
                        });
                    }
                });
            });
        if close || menu.response.clicked_elsewhere() && ctx.input(|k| k.pointer.primary_clicked())
        {
            self.palette = None
        }
    }
    fn bank(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.colored_label(self.colors.dim, "16 STEPS   /   MODULATION");
            if ui.button("Clear steps").clicked() {
                self.seq = [[false; 16]; 6]
            }
            ui.label("Only patched stages respond");
        });
        let width = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(width, 122.), Sense::hover());
        let painter = ui.painter();
        let dx = (width - 100.) / 16.;
        for (y, name) in ROWS.iter().enumerate() {
            let start = r.min + vec2(0., 2. + y as f32 * 20.);
            painter.text(
                start + vec2(1., 8.),
                Align2::LEFT_CENTER,
                name,
                FontId::monospace(11.),
                self.colors.dim,
            );
            for x in 0..16 {
                let b =
                    Rect::from_min_size(start + vec2(100. + dx * x as f32, 0.), vec2(dx - 3., 16.));
                let a = ui.interact(b, ui.id().with(("step", y, x)), Sense::click());
                let on = &mut self.seq[y][x];
                paint_switch(ui, b, on);
                painter.rect_filled(
                    b,
                    2.,
                    if *on {
                        self.colors.cyan
                    } else if a.hovered() || x % 4 == 0 {
                        self.colors.head
                    } else {
                        self.colors.panel
                    },
                );
                if x == self.step {
                    painter.line_segment(
                        [b.left_bottom(), b.right_bottom()],
                        Stroke::new(2.0_f32, self.colors.gold),
                    );
                }
            }
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.tick();
        if ctx.input(|i| i.key_pressed(Key::Space)) && !ctx.wants_keyboard_input() {
            self.toggle()
        }
        let mut open = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O));
        TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.add_space(5.);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("WAVE VIEWER")
                        .color(self.colors.cyan)
                        .size(17.)
                        .strong(),
                );
                ui.menu_button("File", |ui| {
                    if ui.button("Open WAV…    Ctrl+O").clicked() {
                        open = true;
                        ui.close_menu()
                    }
                    if ui.button("Reference signal").clicked() {
                        self.track = Track::demo();
                        self.bpm = 120.;
                        self.bpm_state = "REF";
                        self.cue(0., false);
                        ui.close_menu()
                    }
                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Close)
                    }
                });
                ui.menu_button("Settings", |ui| {
                    ui.menu_button("Theme", |ui| {
                        for (value, name) in [(false, "Dark"), (true, "Light")] {
                            if ui.selectable_label(self.light == value, name).clicked() {
                                self.light = value;
                                self.colors = apply_theme(ctx, value);
                                if let Some(path) = theme_path() {
                                    if let Err(e) = std::fs::create_dir_all(path.parent().unwrap())
                                        .and_then(|_| {
                                            std::fs::write(
                                                path,
                                                if value { "light" } else { "dark" },
                                            )
                                        })
                                    {
                                        self.message = format!("Could not save theme: {e}");
                                    }
                                }
                                ui.close_menu();
                            }
                        }
                    });
                });
                if ui.button("Open WAV").clicked() {
                    open = true
                }
                if ui
                    .button(if self.playing { "PAUSE" } else { "PLAY" })
                    .clicked()
                {
                    self.toggle()
                }
                if ui.button("STOP").clicked() {
                    self.cue(0., false)
                }
                ui.toggle_value(&mut self.repeat, "LOOP");
                ui.colored_label(self.colors.dim, self.bpm_state)
                    .on_hover_text(
                        "AUTO: estimated from WAV · BPM ?: uncertain, using 120 · Drag to override",
                    );
                if ui
                    .add(
                        DragValue::new(&mut self.bpm)
                            .range(30.0..=300.)
                            .speed(0.1)
                            .suffix(" BPM"),
                    )
                    .changed()
                {
                    self.bpm_state = "MAN";
                }
                ui.menu_button("Modules", |ui| {
                    if ui
                        .button("Pixel rack")
                        .on_hover_text("Bypass and close the two lower rows of effects")
                        .clicked()
                    {
                        for id in 15..=26 {
                            self.close_module(id);
                        }
                        self.visible[27] = true;
                        self.visible[28] = true;
                        ui.close_menu();
                    }
                    if ui.button("Show FX rows").clicked() {
                        self.visible[15..=26].fill(true);
                        ui.close_menu();
                    }
                    if ui.button("Show all").clicked() {
                        for id in 0..RACK.len() {
                            if !self.visible[id] {
                                self.add_module(id)
                            }
                        }
                        ui.close_menu();
                    }
                    if ui.button("Hide unused").clicked() {
                        for id in 0..RACK.len() {
                            if !self.patch.edges.iter().any(|&(s, d)| s == id || d == id) {
                                self.close_module(id)
                            }
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    ScrollArea::vertical().max_height(430.).show(ui, |ui| {
                        for (id, m) in RACK.iter().enumerate() {
                            if ui
                                .selectable_label(
                                    self.visible[id],
                                    format!("{} {}", if self.visible[id] { "−" } else { "+" }, m.0),
                                )
                                .clicked()
                            {
                                if self.visible[id] {
                                    self.close_module(id)
                                } else {
                                    self.add_module(id)
                                }
                            }
                        }
                    });
                });
                ui.menu_button("Patch", |ui| {
                    if ui
                        .button("Pixel lab · Random → Pixel → Interactions")
                        .clicked()
                    {
                        self.patch = Patch::default();
                        self.patch.edges = vec![(12, 27), (27, 28), (28, 11)];
                        for id in [11, 12, 27, 28] {
                            self.visible[id] = true
                        }
                        self.pixels.epoch += 1;
                        self.visible[15..=26].fill(false);
                        self.pixels.bank = [0; 2];
                        self.message.clear();
                        ui.close_menu();
                    }
                    if ui.button("New · raw noise").clicked() {
                        self.visible[11] = true;
                        self.visible[12] = true;
                        self.patch = Patch::default();
                        self.pads.fill(false);
                        self.p = DEFAULT;
                        let epoch = self.pixels.epoch + 1;
                        self.pixels = pixels::Pixels::default();
                        self.pixels.epoch = epoch;
                        self.seq = [[false; 16]; 6];
                        self.seed = seed();
                        self.mixed = 0.;
                        ui.close_menu()
                    }
                    if ui.button("Reseed").clicked() {
                        self.seed = seed();
                        ui.close_menu()
                    }
                    if ui.button("Example · audio modulation").clicked() {
                        self.visible[..13].fill(true);
                        self.patch = Patch::example();
                        ui.close_menu()
                    }
                    ui.separator();
                    ui.label("Click a + header to insert a stage.");
                    ui.label("OUT → IN toggles a cable. Right-click a port to clear.");
                });
                if ui.button("Reset knobs").clicked() {
                    self.p = DEFAULT;
                    let epoch = self.pixels.epoch + 1;
                    self.pixels = pixels::Pixels::default();
                    self.pixels.epoch = epoch;
                    self.seq = [[false; 16]; 6]
                }
                if ui
                    .button(if self.detached {
                        "Dock monitor"
                    } else {
                        "Detach monitor"
                    })
                    .clicked()
                {
                    self.detached = !self.detached;
                    self.fullscreen = false
                }
                ui.colored_label(self.colors.dim, "GL 3.3  /  0.1");
            });
            ui.horizontal(|ui| {
                ui.colored_label(
                    self.colors.gold,
                    format!("{:07.2} / {:07.2} s", self.pos, self.track.duration()),
                );
                let mut pos = self.pos;
                ui.spacing_mut().slider_width = ui.available_width() * 0.43;
                if ui
                    .add(Slider::new(&mut pos, 0.0..=self.track.duration()).show_value(false))
                    .changed()
                {
                    self.cue(pos, self.playing)
                }
                ui.add(
                    Label::new(format!(
                        "{} CH   {} Hz   {}",
                        self.track.channels, self.track.rate, self.track.name
                    ))
                    .truncate(),
                );
            });
            let route = self.patch.path();
            ui.horizontal(|ui| {
                ui.colored_label(
                    self.colors.cyan,
                    if route.is_empty() {
                        "NO SIGNAL".to_owned()
                    } else {
                        route
                            .iter()
                            .map(|&id| RACK[id].0)
                            .collect::<Vec<_>>()
                            .join(" → ")
                    },
                );
                if let Some(source) = self.patch.selected {
                    ui.colored_label(
                        self.colors.gold,
                        format!("{} OUT · select IN", RACK[source].0),
                    );
                } else {
                    ui.colored_label(
                        self.colors.dim,
                        "Header: ON/OFF   /   OUT → IN   /   Right-click cable: color",
                    );
                }
            });
            if !self.message.is_empty() {
                ui.colored_label(self.colors.gold, &self.message);
            }
            ui.add_space(4.);
        });
        if open {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Wave audio", &["wav"])
                .pick_file()
            {
                self.open(&path)
            }
        }
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.open(&path)
        }
        TopBottomPanel::bottom("sequencer").show(ctx, |ui| {
            ui.add_space(4.);
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 27.), Sense::hover());
            for (i, id) in [
                13, 14, 15, 16, 17, 10, 18, 9, 19, 20, 21, 22, 23, 24, 25, 26,
            ]
            .into_iter()
            .enumerate()
            {
                let w = area.width() / 16.;
                let b = Rect::from_min_size(area.min + vec2(i as f32 * w, 0.), vec2(w - 3., 25.));
                ui.interact(b, ui.id().with(("pad", i)), Sense::click_and_drag())
                    .on_hover_text(format!(
                        "P{:02} · {} modulation · left on / right off · requires patch",
                        i + 1,
                        RACK[id].0
                    ));
                paint_switch(ui, b, &mut self.pads[i]);
                ui.painter().rect_filled(
                    b,
                    3.,
                    if self.pads[i] {
                        self.colors.cyan
                    } else {
                        self.colors.panel
                    },
                );
                ui.painter().text(
                    b.center(),
                    Align2::CENTER_CENTER,
                    format!("P{:02}", i + 1),
                    FontId::monospace(11.),
                    if self.pads[i] {
                        self.colors.bg
                    } else {
                        self.colors.text
                    },
                );
            }
            ui.collapsing("SEQUENCER", |ui| self.bank(ui));
        });
        if self.detached {
            let id = ViewportId::from_hash_of("monitor");
            ctx.show_viewport_immediate(
                id,
                ViewportBuilder::default()
                    .with_title("Wave Viewer | GPU Monitor")
                    .with_inner_size([900., 540.])
                    .with_min_inner_size([320., 180.])
                    .with_resizable(true)
                    .with_fullscreen(self.fullscreen)
                    .with_window_level(if self.pin {
                        WindowLevel::AlwaysOnTop
                    } else {
                        WindowLevel::Normal
                    }),
                |c, _| {
                    if c.input(|i| i.viewport().close_requested()) {
                        self.detached = false;
                        self.fullscreen = false
                    }
                    if c.input(|i| i.key_pressed(Key::Escape)) {
                        self.fullscreen = false
                    }
                    CentralPanel::default().show(c, |ui| self.monitor(ui));
                    c.request_repaint();
                },
            );
        } else {
            let limit = (ctx.screen_rect().width() - 670.).max(260.);
            SidePanel::right("monitor")
                .resizable(true)
                .default_width(430.)
                .width_range(250.0..=limit)
                .show(ctx, |ui| self.monitor(ui));
        }
        CentralPanel::default().show(ctx, |ui| {
            ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| self.rack(ui));
        });

        self.cable_menu(ctx);
        ctx.request_repaint_after(Duration::from_millis(12));
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        let Some(gpu) = &self.gpu else { return };
        if let Ok(r) = gpu.lock() {
            unsafe { r.destroy() }
        }
    }
}
fn main() {
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1480., 900.])
            .with_min_inner_size([980., 620.])
            .with_maximized(true),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Wave Viewer | Signal Workstation",
        opts,
        Box::new(|cc| Ok(Box::new(App::new(cc)?))),
    ) {
        rfd::MessageDialog::new()
            .set_title("Wave Viewer")
            .set_description(e.to_string())
            .show();
    }
}

#[test]
fn patch_and_pad_gestures() {
    let ctx = Context::default();
    let mut app = App::setup(None, None, false, apply_theme(&ctx, false));
    app.visible.fill(true);
    let mut on = false;
    let mut frame = |pos: Pos2, event: Option<(PointerButton, bool)>| {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 735.))),
            ..Default::default()
        };
        input.events.push(Event::PointerMoved(pos));
        if let Some((button, pressed)) = event {
            input.events.push(Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            })
        }
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                app.rack(ui);
                paint_switch(
                    ui,
                    Rect::from_min_size(pos2(20., 10.), vec2(50., 12.)),
                    &mut on,
                );
            });
        });
        (
            app.patch.path(),
            app.patch.has(12, 6),
            on,
            app.patch.edges.clone(),
            app.cable_colors.clone(),
        )
    };
    let left = PointerButton::Primary;
    let right = PointerButton::Secondary;
    let random = pos2(575., 430.);
    let mesh = pos2(411., 146.);
    frame(random, None);
    frame(random, Some((left, true)));
    frame(mesh, None);
    assert!(
        frame(mesh, Some((left, false))).1,
        "random to mesh drag failed"
    );
    let out = pos2(585., 146.);
    let dest = pos2(1011., 146.);
    frame(out, Some((left, true)));
    frame(out, Some((left, false)));
    frame(dest, Some((left, true)));
    assert_eq!(frame(dest, Some((left, false))).0, vec![12, 6, 11]);
    let original = frame(dest, None).4[&(6, 11)];
    let raster = pos2(605., 146.);
    for (a, b, expect) in [
        (pos2(1005., 146.), raster, (6, 8)),
        (pos2(591., 146.), pos2(591., 430.), (12, 8)),
        (raster, pos2(300., 70.), (12, 8)),
        (raster, pos2(1005., 146.), (12, 11)),
        (pos2(591., 430.), pos2(591., 146.), (6, 11)),
    ] {
        frame(a, Some((left, true)));
        frame(b, None);
        let result = frame(b, Some((left, false)));
        assert!(
            result.3.contains(&expect),
            "missing {expect:?} in {:?}",
            result.3
        );
        assert_eq!(result.4[&expect], original);
    }
    let pad = pos2(35., 15.);
    assert!(frame(pad, Some((left, true))).2);
    assert!(frame(pad, Some((left, false))).2);
    assert!(!frame(pad, Some((right, true))).2);
    frame(pad, Some((right, false)));
    let line = wire_points(pos2(591., 146.), pos2(1005., 146.));
    let mid = line[line.len() / 2];
    frame(mid, Some((right, true)));
    frame(mid, Some((right, false)));
    assert_eq!(app.palette.map(|v| v.0), Some((6, 11)));
    assert_eq!(app.patch.path(), vec![12, 6, 11]);
}

#[test]
fn universal_patch() {
    let ctx = Context::default();
    let mut a = App::setup(None, None, false, apply_theme(&ctx, false));
    a.patch.edges.clear();
    for (from, to) in [(0, 1), (1, 5), (5, 11)] {
        a.patch.toggle(from, to)
    }
    a.pos = 0.01;
    a.tick();
    assert_eq!(a.patch.path(), vec![5, 11]);
    assert!(a.u[21] > 0. && (a.u[21] - a.u[17] * a.p[12]).abs() < 0.0001);
    a.patch.toggle(5, 0);
    assert!(!a.patch.has(5, 0));
    for i in 0..29 {
        for j in 0..29 {
            if i != 11 && i != j {
                let mut p = Patch::default();
                p.edges.clear();
                p.toggle(i, j);
                assert!(p.has(i, j));
            }
        }
    }
}

#[test]
fn pixel_front_panels() {
    let ctx = Context::default();
    let mut app = App::setup(None, None, false, apply_theme(&ctx, false));
    let mut frame = |x, y, down: Option<bool>| {
        let pos = pos2(x, y);
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 735.))),
            ..Default::default()
        };
        input.events.push(Event::PointerMoved(pos));
        if let Some(pressed) = down {
            input.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| app.rack(ui));
        });
        (app.patch.path(), app.p[56], app.pixels.bank)
    };
    frame(700., 425., None);
    frame(700., 425., Some(true));
    assert_eq!(frame(700., 425., Some(false)).0, [12, 27, 11]);
    frame(900., 589., Some(true));
    assert_eq!(frame(900., 589., Some(false)).0, [12, 27, 28, 11]);
    frame(637., 492., Some(true));
    frame(637., 468., None);
    assert!(frame(637., 468., Some(false)).1 > 1.);
    frame(700., 568., Some(true));
    assert_eq!(frame(700., 568., Some(false)).2, [1, 0]);
    frame(700., 589., Some(true));
    assert_eq!(frame(700., 589., Some(false)).0, [12, 28, 11]);
    frame(900., 425., Some(true));
    assert_eq!(frame(900., 425., Some(false)).0, [12, 11]);
}
