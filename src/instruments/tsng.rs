use super::envelopes::{Envelope, Envelopes::LinearADR};
use super::{to_freq, Note};
use std::f32::consts::PI;

pub fn play(t: usize, note: &Note, vol: f32, sample_rate: u16) -> i16 {
    let v = LinearADR(1000, 30000, 10000, 2000).profile(t);
    let t = t as f32 / sample_rate as f32;
    let harmonics: [Harmonic; 10] = denote(note);

    harmonics
        .iter()
        .map(|harmonic| sin(t, harmonic.freq, v * vol * harmonic.lev))
        .sum()
}

#[derive(Default, Clone, Copy)]
struct Harmonic {
    freq: f32,
    lev: f32,
}

fn denote(x: &Note) -> [Harmonic; 10] {
    let f: f32 = to_freq(x);
    let res: Vec<Harmonic> = (0..10)
        .map(|j| Harmonic {
            freq: f * (1 + j) as f32,
            lev: {
                if j != 4 {
                    (0.48f32).powi(j)
                } else {
                    0.9
                }
            },
        })
        .collect();

    res[0..10].try_into().unwrap()
}

fn sin(t: f32, freq: f32, vol: f32) -> i16 {
    ((t * freq * 2.0 * PI).sin() * vol) as i16
}
