use crate::synth::Note;
use std::cmp::{max, min};
use std::f32::consts::PI;

pub fn play(t: usize, note: &Note, vol: f32, sample_rate: u16, pressed: usize) -> i16 {
    let t = t as f32 / sample_rate as f32;
    todo!()
}
