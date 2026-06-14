use crate::synth::Note;
use std::cmp::{max, min};
use std::f32::consts::PI;

pub fn play(t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16 {
    let v = ladr_mult(1000, 20000, 10000, 5000, t);
    let t = t as f32 / sample_rate as f32;
    sin(t, to_freq(note), v * vol)
}

fn to_freq(x: &Note) -> f32 {
    match x {
        Note::C => 261.63,
        Note::Cs => 277.18,
        Note::D => 293.66,
        Note::Ds => 311.13,
        Note::E => 329.63,
        Note::F => 349.23,
        Note::Fs => 369.99,
        Note::G => 392.0,
        Note::Gs => 415.3,
        Note::A => 440.0,
        Note::As => 466.16,
        Note::B => 493.88,
    }
}

fn ladr_mult(atk: usize, dec: usize, prs: usize, rel: usize, t: usize) -> f32 {
    let mut v: f32 = (t as f32 / atk as f32).clamp(0.0, 1.0);

    let decay_time: f32 = min(max(t, atk), prs + atk) as f32 - atk as f32;
    v *= (1.0 - decay_time / dec as f32).clamp(0.0, 1.0);

    if t >= prs {
        v *= (1.0 - ((t - prs) as f32) / rel as f32).clamp(0.0, 1.0)
    }

    v
}

fn sin(t: f32, freq: f32, vol: f32) -> i16 {
    ((t * freq * 2.0 * PI).sin() * vol) as i16
}
