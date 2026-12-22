use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::{f32::consts::TAU, path::Path, sync::Arc, time::Duration};

pub struct Track {
    pub name: String,
    pub rate: u32,
    pub channels: u16,
    pub data: Arc<[f32]>,
}
impl Track {
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut r = hound::WavReader::open(path).map_err(|e| e.to_string())?;
        let s = r.spec();
        if !(1..=2).contains(&s.channels)
            || !(8000..=192000).contains(&s.sample_rate)
            || r.duration() == 0
        {
            return Err("Expected mono/stereo WAV, 8–192 kHz".into());
        }
        let data = match s.sample_format {
            hound::SampleFormat::Int => r
                .samples::<i32>()
                .map(|x| x.map(|v| v as f32 / 2f32.powi(s.bits_per_sample as i32 - 1)))
                .collect::<Result<Vec<_>, _>>(),
            hound::SampleFormat::Float => r.samples::<f32>().collect(),
        }
        .map_err(|e| e.to_string())?;
        if data.is_empty() || data.iter().any(|v| !v.is_finite()) {
            return Err("Invalid samples".into());
        }
        Ok(Self {
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            rate: s.sample_rate,
            channels: s.channels,
            data: data.into(),
        })
    }
    pub fn demo() -> Self {
        let rate = 48000;
        let data: Vec<f32> = (0..rate * 16)
            .map(|i| {
                let t = i as f32 / rate as f32;
                let b = t % 0.5;
                let kick = (TAU * (51. * b - 2.8 * (-32. * b).exp())).sin() * (-10. * b).exp();
                let hat = (t * 73291.).sin() * (t * 31452.).cos() * (-48. * (t % 0.25)).exp();
                let tone = [220., 330., 440., 293.66][(t as usize / 2) % 4];
                0.32 * kick + 0.07 * hat + 0.09 * (TAU * t * tone).sin() * (TAU * b).sin().powi(2)
            })
            .collect();
        Self {
            name: "REFERENCE / 120 BPM".into(),
            rate,
            channels: 1,
            data: data.into(),
        }
    }
    pub fn duration(&self) -> f32 {
        self.data.len() as f32 / self.channels as f32 / self.rate as f32
    }
}
pub struct Player {
    _out: OutputStream,
    handle: OutputStreamHandle,
    pub sink: Sink,
    pub offset: f32,
}
impl Player {
    pub fn new() -> Option<Self> {
        let (_out, handle) = OutputStream::try_default().ok()?;
        let sink = Sink::try_new(&handle).ok()?;
        Some(Self {
            _out,
            handle,
            sink,
            offset: 0.,
        })
    }
    pub fn cue(&mut self, t: &Track, pos: f32, play: bool) -> Result<(), String> {
        let s = Sink::try_new(&self.handle).map_err(|e| e.to_string())?;
        s.pause();
        self.offset = pos;
        s.append(Stream {
            samples: t.data.clone(),
            rate: t.rate,
            channels: t.channels,
            index: (pos * t.rate as f32) as usize * t.channels as usize,
        });
        self.sink = s;
        if play {
            self.sink.play()
        }
        Ok(())
    }
}
pub struct Analyzer {
    fft: Arc<dyn Fft<f32>>,
    buf: Vec<Complex32>,
    pub bands: [f32; 3],
    pub spectrum: [f32; 32],
}
impl Default for Analyzer {
    fn default() -> Self {
        Self {
            fft: FftPlanner::new().plan_fft_forward(2048),
            buf: vec![],
            bands: [0.; 3],
            spectrum: [0.; 32],
        }
    }
}
impl Analyzer {
    pub fn control_fft(&mut self, samples: &[f32]) -> f32 {
        let n = samples.len();
        if self.fft.len() != n {
            self.fft = FftPlanner::new().plan_fft_forward(n)
        }
        self.buf.clear();
        self.buf.extend(samples.iter().enumerate().map(|(i, &s)| {
            Complex32::new(s * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()), 0.)
        }));
        self.fft.process(&mut self.buf);
        self.spectrum.fill(0.);
        for (i, c) in self.buf[..n / 2].iter().enumerate() {
            self.spectrum[i * 64 / n] += c.norm_sqr()
        }
        for v in &mut self.spectrum {
            *v = v.sqrt() * 2. / n as f32
        }
        self.spectrum.iter().map(|x| x * x).sum::<f32>().sqrt()
    }
    pub fn run(&mut self, t: &Track, pos: f32, n: usize, gain: f32) {
        if self.fft.len() != n {
            self.fft = FftPlanner::new().plan_fft_forward(n)
        }
        self.buf.resize(n, Complex32::default());
        self.bands.fill(0.);
        self.spectrum.fill(0.);
        let nc = t.channels as usize;
        for c in 0..nc {
            for (i, v) in self.buf.iter_mut().enumerate() {
                let frame = (pos * t.rate as f32) as isize + i as isize - n as isize / 2;
                let x = if frame < 0 {
                    0.
                } else {
                    t.data.get(frame as usize * nc + c).copied().unwrap_or(0.)
                };
                *v = Complex32::new(x * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()), 0.);
            }
            self.fft.process(&mut self.buf);
            for (i, x) in self.buf[1..n / 2].iter().enumerate() {
                let hz = (i + 1) as f32 * t.rate as f32 / n as f32;
                let power = x.norm_sqr() / nc as f32;
                self.bands[if hz < 160. {
                    0
                } else if hz < 2500. {
                    1
                } else {
                    2
                }] += power;
                self.spectrum[((hz / 20.).log2() * 3.2) as usize % 32] += power;
            }
        }
        for x in self.bands.iter_mut().chain(&mut self.spectrum) {
            *x = (x.sqrt() * gain * 9. / n as f32).min(2.)
        }
    }
}
struct Stream {
    samples: Arc<[f32]>,
    rate: u32,
    channels: u16,
    index: usize,
}
impl Iterator for Stream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let v = self.samples.get(self.index)?;
        self.index += 1;
        Some(*v)
    }
}
impl Source for Stream {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Spectral-flux tempo estimator. Stereo energy is accumulated without downmixing.
pub fn tempo(t: &Track) -> Option<f32> {
    let nc = t.channels as usize;
    let hop = (t.rate / 200) as usize;
    let length = (t.data.len() / nc).min(t.rate as usize * 90);
    if length < 4 * t.rate as usize {
        return None;
    }
    let mut onset = Vec::new();
    let mut prev = [0f32; 2];
    let mut prev_level = [0f32; 2];
    for frame in t.data[..length * nc].chunks_exact(hop * nc) {
        let mut e = [0f32; 2];
        for pair in frame.chunks_exact(nc) {
            for (c, &x) in pair.iter().enumerate() {
                e[0] += x * x;
                e[1] += (x - prev[c]).powi(2);
                prev[c] = x;
            }
        }
        let mut v = 0.;
        for k in 0..2 {
            let l = (1. + e[k] * 50.).ln();
            v += (l - prev_level[k]).max(0.);
            prev_level[k] = l;
        }
        onset.push(v);
    }
    let mean = onset.iter().sum::<f32>() / onset.len() as f32;
    for v in &mut onset {
        *v = (*v - mean * 1.6).max(0.)
    }
    if onset.iter().filter(|&&v| v > 0.01).count() < 4 {
        return None;
    }
    let rate = t.rate as f32 / hop as f32;
    let corr = |lag: usize| {
        let (mut aa, mut bb, mut ab) = (0f32, 0f32, 0f32);
        for (&x, &y) in onset.iter().zip(onset.iter().skip(lag)) {
            aa += x * x;
            bb += y * y;
            ab += x * y
        }
        ab / (aa * bb).sqrt().max(1e-8)
    };
    let mut best = (0., 0.);
    for bpm in 600..=2000 {
        let b = bpm as f32 / 10.;
        let lag = 60. * rate / b;
        let score = (corr(lag.round() as usize)
            + 0.5 * corr((lag * 2.).round() as usize)
            + 0.25 * corr((lag * 3.).round() as usize))
            * (1. - 0.08 * (b / 120.).log2().abs());
        if score > best.0 {
            best = (score, b)
        }
    }
    if best.0 < 0.24 {
        return None;
    }
    let center = 60. * rate / best.1;
    let mut sum = 0.;
    let mut weight = 0.;
    for k in 1..=4 {
        let l = (center * k as f32).round() as usize;
        for i in l - 2..=l + 2 {
            let w = corr(i).powi(3);
            sum += i as f32 * w / k as f32;
            weight += w
        }
    }
    let b = 60. * rate * weight / sum;
    Some(if (b - b.round()).abs() < 0.22 {
        b.round()
    } else {
        (b * 10.).round() / 10.
    })
}
