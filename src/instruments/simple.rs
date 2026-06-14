use super::envelopes::{Envelope, Envelopes::LinearADR};
use super::{to_freq, Note};
use std::f32::consts::PI;

pub fn play(t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16 {
    let v = LinearADR(1000, 20000, 10000, 5000).profile(t);
    let t = t as f32 / sample_rate as f32;
    sin(t, to_freq(note), v * vol)
}

fn sin(t: f32, freq: f32, vol: f32) -> i16 {
    ((t * freq * 2.0 * PI).sin() * vol) as i16
}
