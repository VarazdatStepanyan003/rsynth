use crate::synth::Note;

mod piano;
mod simple;

pub enum Instrument {
    Simple,
    Piano(usize),
}

pub trait Playable {
    fn play(&self, t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16;
}

impl Playable for Instrument {
    fn play(&self, t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16 {
        match self {
            Instrument::Simple => simple::play(t, note, vol, sample_rate),
            Instrument::Piano(pressed) => piano::play(t, note, vol, sample_rate, *pressed),
        }
    }
}
