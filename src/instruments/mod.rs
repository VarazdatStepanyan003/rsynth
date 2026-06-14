mod envelopes;
mod piano;
mod simple;
mod tsng;

#[derive(Clone, Copy)]
pub enum Note {
    A(u8),
    As(u8),
    B(u8),
    C(u8),
    Cs(u8),
    D(u8),
    Ds(u8),
    E(u8),
    F(u8),
    Fs(u8),
    G(u8),
    Gs(u8),
}

fn to_freq(x: &Note) -> f32 {
    match x {
        Note::C(y) => 16.35 * (1 << *y) as f32,
        Note::Cs(y) => 17.2 * (1 << *y) as f32,
        Note::D(y) => 18.35 * (1 << *y) as f32,
        Note::Ds(y) => 19.45 * (1 << *y) as f32,
        Note::E(y) => 20.6 * (1 << *y) as f32,
        Note::F(y) => 21.83 * (1 << *y) as f32,
        Note::Fs(y) => 23.12 * (1 << *y) as f32,
        Note::G(y) => 24.5 * (1 << *y) as f32,
        Note::Gs(y) => 25.96 * (1 << *y) as f32,
        Note::A(y) => 27.5 * (1 << *y) as f32,
        Note::As(y) => 29.14 * (1 << *y) as f32,
        Note::B(y) => 30.87 * (1 << *y) as f32,
    }
}

#[derive(Clone, Copy)]
pub enum Instruments {
    Simple,
    Piano(usize),
    Tsng,
}

pub trait Instrument {
    fn play(&self, t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16;
}

impl Instrument for Instruments {
    fn play(&self, t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16 {
        match self {
            Instruments::Simple => simple::play(t, note, vol, sample_rate),
            Instruments::Piano(pressed) => piano::play(t, note, vol, sample_rate, *pressed),
            Instruments::Tsng => tsng::play(t, note, vol, sample_rate),
        }
    }
}
