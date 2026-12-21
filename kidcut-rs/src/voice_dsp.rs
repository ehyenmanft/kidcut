use std::f64::consts::PI;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Result of analyzing a microphone recording for room noise, voice level, and electrical whine tones.
#[derive(Debug, Clone)]
pub struct MicAnalysis {
    pub noise_db: f64,
    pub voice_db: f64,
    pub whine_tones_hz: Vec<f64>,
}

/// Builds the FFmpeg audio filter chain tuned to the analyzed mic recording.
pub fn build_voice_filter(wav_path: &Path) -> String {
    let analysis = analyze_mic_wav(wav_path).unwrap_or(MicAnalysis {
        noise_db: -60.0,
        voice_db: -30.0,
        whine_tones_hz: Vec::new(),
    });
    build_voice_filter_from_analysis(&analysis)
}

pub fn build_voice_filter_from_analysis(a: &MicAnalysis) -> String {
    let speech = a.voice_db - a.noise_db >= 6.0;
    let gain = if speech {
        (-11.0 - a.voice_db).clamp(0.0, 23.0)
    } else {
        0.0
    };
    let gate_db = (if speech {
        (a.noise_db + a.voice_db) / 2.0
    } else {
        a.voice_db + 3.0
    }) + gain;
    let gate_thresh = 10.0_f64.powf(gate_db / 20.0).clamp(0.001, 0.5);
    let nf = a.noise_db.clamp(-80.0, -20.0);

    let mut filter = String::from("highpass=f=90");
    for hz in &a.whine_tones_hz {
        filter.push_str(&format!(",bandreject=f={:.0}:width_type=q:w=25", hz));
    }
    filter.push_str(&format!(
        ",lowpass=f=12000,afftdn=nr=18:nf={:.0}:tn=1,volume={:.1}dB,\
         agate=threshold={:.4}:ratio=3:range=0.06:attack=5:release=400:detection=rms,\
         equalizer=f=3000:t=q:w=1:g=2,acompressor=threshold=-15dB:ratio=2.5:attack=10:release=200,\
         alimiter=limit=0.89:level=0",
        nf, gain, gate_thresh
    ));
    filter
}

/// Analyzes up to 180 seconds of a 16-bit PCM or 32-bit float WAV file.
pub fn analyze_mic_wav(path: &Path) -> Option<MicAnalysis> {
    let (samples, rate) = read_wav_mono(path, 180)?;
    if samples.len() < rate * 2 {
        return None;
    }

    // 50 ms window RMS levels
    let win = (rate / 20).max(1);
    let mut levels = Vec::with_capacity(samples.len() / win);
    for chunk in samples.chunks_exact(win) {
        let sum_sq: f64 = chunk.iter().map(|&v| (v as f64) * (v as f64)).sum();
        levels.push(10.0 * (sum_sq / win as f64 + 1e-12).log10());
    }
    levels.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let noise_db = levels[(levels.len() as f64 * 0.20) as usize];
    let voice_db = levels[((levels.len() as f64 * 0.95) as usize).min(levels.len() - 1)];

    // Steady electrical whine detection using 8192-point Hann-windowed FFT
    const N: usize = 8192;
    let frames = samples.len() / N;
    let mut whine_tones_hz = Vec::new();
    if frames >= 5 {
        let bins = N / 2;
        let mut mag: Vec<Vec<f32>> = vec![vec![0.0; frames]; bins];
        let mut re = vec![0.0_f64; N];
        let mut im = vec![0.0_f64; N];
        let hann: Vec<f64> = (0..N)
            .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / (N - 1) as f64).cos())
            .collect();

        for fr in 0..frames {
            for i in 0..N {
                re[i] = samples[fr * N + i] as f64 * hann[i];
                im[i] = 0.0;
            }
            fft_in_place(&mut re, &mut im);
            for b in 0..bins {
                mag[b][fr] = (re[b] * re[b] + im[b] * im[b]).sqrt() as f32;
            }
        }

        let mut p20 = vec![0.0_f64; bins];
        for b in 0..bins {
            mag[b].sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            p20[b] = 20.0 * (mag[b][frames / 5] as f64 + 1e-12).log10();
        }

        let bw = rate as f64 / N as f64;
        let mut candidates: Vec<(f64, f64)> = Vec::new();
        let start_bin = (1000.0 / bw).max(40.0) as usize;
        let end_bin = ((16000.0 / bw) as usize).min(bins.saturating_sub(41));
        let mut around = [0.0_f64; 81];

        for b in start_bin..end_bin {
            if p20[b] < p20[b - 2]
                || p20[b] < p20[b - 1]
                || p20[b] < p20[b + 1]
                || p20[b] < p20[b + 2]
            {
                continue;
            }
            around.copy_from_slice(&p20[b - 40..=b + 40]);
            around.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let prominence = p20[b] - around[40];
            if prominence > 12.0 {
                candidates.push((prominence, b as f64 * bw));
            }
        }

        candidates.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, hz) in candidates {
            if whine_tones_hz.len() == 6 {
                break;
            }
            if whine_tones_hz.iter().all(|&existing: &f64| (existing - hz).abs() > 300.0) {
                whine_tones_hz.push(hz);
            }
        }
    }

    Some(MicAnalysis {
        noise_db,
        voice_db,
        whine_tones_hz,
    })
}

/// Reads 16-bit PCM or 32-bit float WAV into mono f32 samples (up to `max_seconds`).
pub fn read_wav_mono(path: &Path, max_seconds: usize) -> Option<(Vec<f32>, usize)> {
    let mut file = File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    let mut hdr = [0u8; 12];
    file.read_exact(&mut hdr).ok()?;
    if &hdr[0..4] != b"RIFF" || &hdr[8..12] != b"WAVE" {
        return None;
    }

    let mut tag = 0u16;
    let mut channels = 0usize;
    let mut rate = 0usize;
    let mut bits = 0u16;

    while let Ok(pos) = file.stream_position() {
        if pos + 8 > file_len {
            break;
        }
        let mut chdr = [0u8; 8];
        if file.read_exact(&mut chdr).is_err() {
            break;
        }
        let id = &chdr[0..4];
        let size = u32::from_le_bytes([chdr[4], chdr[5], chdr[6], chdr[7]]) as u64;
        let next = pos + 8 + size + (size & 1);

        if id == b"fmt " && size >= 16 {
            let mut fmt = vec![0u8; size.min(64) as usize];
            file.read_exact(&mut fmt).ok()?;
            tag = u16::from_le_bytes([fmt[0], fmt[1]]);
            channels = u16::from_le_bytes([fmt[2], fmt[3]]) as usize;
            rate = i32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]) as usize;
            bits = u16::from_le_bytes([fmt[14], fmt[15]]);
            if tag == 0xFFFE && fmt.len() >= 26 {
                tag = u16::from_le_bytes([fmt[24], fmt[25]]);
            }
        } else if id == b"data" {
            let is_float = tag == 3 && bits == 32;
            let is_pcm = tag == 1 && bits == 16;
            if channels == 0 || rate == 0 || !(is_float || is_pcm) {
                return None;
            }
            let frame_bytes = channels * (bits as usize / 8);
            let mut avail = file_len.saturating_sub(pos + 8);
            if size > 0 && size < avail {
                avail = size;
            }
            let total_frames = ((avail as usize) / frame_bytes).min(max_seconds * rate);
            let mut samples = Vec::with_capacity(total_frames);
            let mut buf = vec![0u8; rate.min(total_frames.max(1)) * frame_bytes];

            while samples.len() < total_frames {
                let want = (total_frames - samples.len()).min(buf.len() / frame_bytes);
                let byte_len = want * frame_bytes;
                let n = file.read(&mut buf[..byte_len]).ok()?;
                let got = n / frame_bytes;
                if got == 0 {
                    break;
                }
                for i in 0..got {
                    let mut sum = 0.0_f32;
                    for c in 0..channels {
                        let o = i * frame_bytes + c * (bits as usize / 8);
                        sum += if is_float {
                            f32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]])
                        } else {
                            i16::from_le_bytes([buf[o], buf[o + 1]]) as f32 / 32768.0
                        };
                    }
                    samples.push(sum / channels as f32);
                }
            }
            return Some((samples, rate));
        }

        if file.seek(SeekFrom::Start(next)).is_err() {
            break;
        }
    }
    None
}

/// Iterative in-place radix-2 Cooley-Tukey FFT.
pub fn fft_in_place(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);

    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        let wr = ang.cos();
        let wi = ang.sin();
        let half = len / 2;
        for i in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0_f64, 0.0_f64);
            for k in 0..half {
                let a = i + k;
                let b = a + half;
                let xr = re[b] * cr - im[b] * ci;
                let xi = re[b] * ci + im[b] * cr;
                re[b] = re[a] - xr;
                im[b] = im[a] - xi;
                re[a] += xr;
                im[a] += xi;
                let t = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = t;
            }
        }
        len <<= 1;
    }
}

/// 5-band peaking biquad EQ matching KidCut & KidNoez (60Hz, 250Hz, 1kHz, 4kHz, 12kHz).
pub const EQ_BANDS_HZ: [f64; 5] = [60.0, 250.0, 1000.0, 4000.0, 12000.0];

#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    pub fn peaking(sample_rate: f64, freq_hz: f64, q: f64, gain_db: f64) -> Self {
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq_hz / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    pub fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Generates an FFmpeg equalizer filter chain for the 5 bands in dB (clamped to ±12 dB).
pub fn build_ffmpeg_eq_filter(gains_db: &[f64; 5]) -> String {
    EQ_BANDS_HZ
        .iter()
        .zip(gains_db.iter())
        .filter(|(_, &g)| g.abs() > 0.05)
        .map(|(&hz, &g)| {
            format!(
                "equalizer=f={:.0}:t=q:w=1.0:g={:.1}",
                hz,
                g.clamp(-12.0, 12.0)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}
