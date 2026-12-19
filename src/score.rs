//! “Огни у воды” — original evening-garden music in D major.
//! The arrangement and four memory-puzzle tones are generated as stereo PCM.
//! No sound files, devices, system settings or external libraries are needed here.

use std::f32::consts::TAU;

pub const RATE: usize = 44_100;
const PERIOD: usize = 48;
const FRAMES: usize = RATE * PERIOD;
const BAR: f32 = 3.0;
const BEAT: f32 = BAR / 4.0;
#[cfg(any(windows, test))]
const CUE_NOTES: [u8; 4] = [62, 66, 69, 74];

// Four phrases: twilight, a reply, the shadow under the bridge, and home again.
// Bass notes and upper voicings are separate, so the piano need not double its low roots.
const CHORDS: [[u8; 5]; 16] = [
    [38, 57, 61, 64, 66],
    [37, 57, 61, 64, 69],
    [35, 57, 62, 66, 69],
    [43, 55, 59, 62, 66],
    [42, 57, 62, 64, 69],
    [40, 55, 59, 62, 66],
    [45, 55, 59, 62, 64],
    [45, 55, 57, 61, 64],
    [35, 57, 62, 66, 69],
    [42, 57, 61, 64, 69],
    [43, 55, 59, 62, 66],
    [43, 55, 58, 62, 64],
    [42, 57, 62, 64, 69],
    [40, 55, 59, 62, 66],
    [45, 55, 57, 61, 66],
    [38, 57, 61, 64, 66],
];

// A sparse upper melody, including two bars with room to hear the garden.
const MELODY: [&[(u8, f32, f32)]; 16] = [
    &[(78, 0.21, 0.85), (76, 1.48, 0.63), (73, 2.67, 1.03)],
    &[(76, 0.40, 0.76), (81, 1.92, 0.93), (78, 3.25, 0.62)],
    &[(76, 0.08, 0.76), (74, 1.58, 0.66), (69, 2.87, 0.91)],
    &[(71, 0.45, 0.74), (74, 2.38, 0.61)],
    &[(78, 0.19, 0.80), (81, 1.42, 0.58), (85, 2.64, 0.86)],
    &[(83, 0.30, 0.91), (78, 1.72, 0.64), (74, 2.92, 0.81)],
    &[],
    &[(73, 0.53, 0.62), (76, 2.22, 0.80)],
    &[(78, 0.33, 0.82), (81, 1.57, 0.68), (83, 2.94, 0.93)],
    &[(81, 0.40, 0.65), (76, 2.16, 0.57)],
    &[(78, 0.53, 0.76), (74, 1.88, 0.66), (71, 3.18, 0.91)],
    &[(70, 0.25, 0.67), (76, 2.38, 0.63)],
    &[(78, 0.22, 0.87), (76, 1.47, 0.67), (73, 2.79, 0.82)],
    &[(74, 0.41, 0.69), (71, 2.11, 0.76)],
    &[(69, 0.83, 0.52), (73, 2.10, 0.65), (76, 3.22, 0.72)],
    &[(74, 0.27, 0.96)],
];

#[derive(Clone, Copy)]
enum Voice {
    Felt,
    Glass,
    Bow,
    #[cfg(any(windows, test))]
    Lantern,
}

fn smooth(t: f32) -> f32 {
    let v = t.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

fn freq(midi: u8) -> f32 {
    440.0 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0)
}

fn play(
    mix: &mut [[f32; 2]],
    start: f32,
    note: u8,
    duration: f32,
    gain: f32,
    pan: f32,
    voice: Voice,
) {
    let len = mix.len();
    let mut at = (start * RATE as f32).round() as usize % len;
    let frames = (duration * RATE as f32).round() as usize;
    let s = freq(note) * TAU / RATE as f32;
    let panning = [
        gain * ((1.0 - pan) * 0.5).sqrt(),
        gain * ((1.0 + pan) * 0.5).sqrt(),
    ];
    for i in 0..frames {
        let t = i as f32 / RATE as f32;
        let p = i as f32 * s;
        let tail = duration - t;
        let sample = match voice {
            Voice::Felt => {
                let v = p.sin() * (-t * 1.60).exp()
                    + 0.29 * (p * 2.004).sin() * (-t * 3.80).exp()
                    + 0.12 * (p * 3.015).sin() * (-t * 6.80).exp()
                    + 0.065 * (p * 4.038).sin() * (-t * 11.5).exp();
                v * smooth(t / 0.022) * smooth(tail / 0.222)
            }
            Voice::Glass => {
                let v = p.sin() * (-t * 2.54).exp()
                    + 0.34 * (p * 2.017).sin() * (-t * 5.80).exp()
                    + 0.13 * (p * 4.060).sin() * (-t * 10.1).exp()
                    + 0.037 * (p * 6.576).sin() * (-t * 15.0).exp();
                v * smooth(t / 0.014) * smooth(tail / 0.259)
            }
            Voice::Bow => {
                let bend = 0.15 * smooth(t / 1.3) * (t * TAU * 3.5).sin();
                let v = 0.59 * (p + bend).sin()
                    + 0.28 * (p * 1.0019 + bend * 0.6).sin()
                    + 0.16 * (p * 2.002 + bend).sin()
                    + 0.047 * (p * 3.013).sin();
                v * smooth(t / 0.79) * smooth(tail / 1.19)
            }
            #[cfg(any(windows, test))]
            Voice::Lantern => {
                let v = p.sin() * (-t * 2.72).exp()
                    + 0.29 * (p * 2.000).sin() * (-t * 5.25).exp()
                    + 0.14 * (p * 3.006).sin() * (-t * 9.0).exp()
                    + 0.035 * (p * 4.145).sin() * (-t * 14.0).exp();
                v * smooth(t / 0.009) * smooth(tail / 0.162)
            }
        };
        mix[at][0] += sample * panning[0];
        mix[at][1] += sample * panning[1];
        at += 1;
        if at == len {
            at = 0;
        }
    }
}

fn pcm(v: f32) -> i16 {
    // Smooth saturation is insurance for simultaneous upper-part attacks.
    (31_942.0 * v.tanh()).round() as i16
}

/// A 48-second seamless interleaved stereo track at 44.1 kHz.
pub fn music() -> Vec<i16> {
    let mut mix = vec![[0.0; 2]; FRAMES];
    for (bar, ch) in CHORDS.into_iter().enumerate() {
        let begin = bar as f32 * BAR;
        let breathe = if matches!(bar, 6 | 7 | 15) { 0.77 } else { 1.0 };
        play(
            &mut mix,
            begin,
            ch[0],
            2.57,
            0.082 * breathe,
            -0.07,
            Voice::Felt,
        );
        for (i, &note) in ch[2..].iter().enumerate() {
            play(
                &mut mix,
                begin + [0.00, 0.17, 0.35][i],
                note,
                [3.64, 3.43, 3.25][i],
                [0.024, 0.017, 0.022][i] * breathe,
                [-0.65, 0.20, 0.63][i],
                Voice::Bow,
            );
        }
        let offsets = [0.44, 1.17, 1.94, 2.54, 3.39];
        let chord_order = if bar % 4 == 3 {
            [1, 2, 4, 3, 2]
        } else {
            [1, 2, 3, 4, 2]
        };
        for i in 0..offsets.len() {
            let note = ch[chord_order[i]];
            play(
                &mut mix,
                begin + offsets[i] * BEAT,
                note,
                1.42,
                [0.047, 0.033, 0.037, 0.035, 0.024][i] * breathe,
                [-0.43, 0.10, -0.22, 0.29, -0.12][i],
                Voice::Felt,
            );
        }
        for (i, &(note, beat, weight)) in MELODY[bar].iter().enumerate() {
            play(
                &mut mix,
                begin + beat * BEAT,
                note,
                1.87,
                0.115 * weight * breathe,
                [-0.12, 0.32, 0.02][i % 3],
                Voice::Glass,
            );
        }
        if matches!(bar, 3 | 7 | 11 | 14) {
            play(
                &mut mix,
                begin + 2.29,
                ch[3] + 12,
                1.62,
                0.033,
                0.57,
                Voice::Glass,
            );
        }
    }

    // A compact stereo room. Tap indexing intentionally wraps, including across 48→0.
    let delays = [(2400, 0.109), (5447, 0.082), (10541, 0.061), (17331, 0.038)];
    let mut out = Vec::with_capacity(FRAMES * 2);
    for f in 0..FRAMES {
        for channel in 0..2 {
            let mut s = mix[f][channel];
            for (i, &(tap, strength)) in delays.iter().enumerate() {
                let at = if f < tap { FRAMES + f - tap } else { f - tap };
                s += mix[at][channel ^ (i % 2 == 0) as usize] * strength;
            }
            out.push(pcm(s * 1.65));
        }
    }
    out
}

/// A short stereo cue: indices 0–3 are memory tones; 4 is success; 5 is a bouquet.
/// Any other index is ignored, by returning an empty buffer.
#[cfg(any(windows, test))]
pub fn cue(index: u8) -> Vec<i16> {
    let (seconds, notes): (f32, &[(u8, f32, f32)]) = match index {
        0..=3 => {
            let mut mix = vec![[0.0; 2]; RATE * 43 / 100];
            play(
                &mut mix,
                0.0,
                CUE_NOTES[index as usize],
                0.409,
                0.42,
                [-0.20, -0.07, 0.07, 0.20][index as usize],
                Voice::Lantern,
            );
            return mix.into_iter().flat_map(|f| f.map(pcm)).collect();
        }
        4 => (
            0.82,
            &[(66, 0.00, 0.29), (69, 0.11, 0.24), (74, 0.24, 0.31)],
        ),
        5 => (
            0.71,
            &[(69, 0.00, 0.26), (76, 0.13, 0.26), (78, 0.23, 0.16)],
        ),
        _ => return Vec::new(),
    };
    let mut mix = vec![[0.0; 2]; (RATE as f32 * seconds).round() as usize];
    for (i, &(note, start, gain)) in notes.iter().enumerate() {
        play(
            &mut mix,
            start,
            note,
            0.46,
            gain,
            [-0.17, 0.13, 0.02][i],
            Voice::Lantern,
        );
    }
    mix.into_iter().flat_map(|f| f.map(pcm)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_is_48_seconds_stereo_with_headroom_and_no_seam_click() {
        let pcm = music();
        assert_eq!(pcm.len(), RATE * 48 * 2);
        let peak = pcm.iter().map(|&v| (v as i32).abs()).max().unwrap();
        assert!((2500..=16_000).contains(&peak), "{peak}");
        assert!(pcm.chunks_exact(2).any(|p| p[0] != p[1]));
        for ch in 0..2 {
            // The seam obeys the same local waveform slope as nearby samples, not a fade gap.
            let seam = (pcm[ch] as i32 - pcm[pcm.len() - 2 + ch] as i32).abs();
            let nearby_slope = (1..256)
                .map(|k| (pcm[2 * k + ch] as i32 - pcm[2 * k - 2 + ch] as i32).abs())
                .max()
                .unwrap();
            assert!(seam <= nearby_slope + 36);
        }
    }

    #[test]
    fn puzzle_tones_are_audible_distinct_and_end_silently() {
        for i in 0..6 {
            let stereo = cue(i);
            assert_eq!(stereo.len() % 2, 0);
            let peak = stereo.iter().map(|&v| (v as i32).abs()).max().unwrap();
            assert!((5000..=16_000).contains(&peak));
            assert_eq!(&stereo[..2], &[0, 0]);
            assert_eq!(&stereo[stereo.len() - 2..], &[0, 0]);
            if i < 4 {
                fn band(stereo: &[i16], midi: u8) -> f64 {
                    let step = (freq(midi) * TAU / RATE as f32) as f64;
                    let (mut a, mut b) = (0.0, 0.0);
                    for (n, frame) in stereo.chunks_exact(2).take(RATE / 4).enumerate() {
                        let (s, c) = (step * n as f64).sin_cos();
                        a += frame[0] as f64 * s;
                        b += frame[0] as f64 * c;
                    }
                    a * a + b * b
                }
                let own = band(&stereo, CUE_NOTES[i as usize]);
                for (j, &other) in CUE_NOTES.iter().enumerate() {
                    if j != i as usize {
                        assert!(own > 3.0 * band(&stereo, other));
                    }
                }
            }
        }
        assert!(cue(255).is_empty());
    }
}
