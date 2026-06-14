use rand::RngExt;

use crate::instruments::{Instruments, Note};
use crate::synth::Sound;

pub fn travelers(sample_rate: u16, instr: Instruments, human: usize) -> Vec<Sound> {
    let e: usize = {
        let bpm = 95;
        (sample_rate as usize) * 60 / (2 * bpm)
    };
    let q = e * 2;
    let h = q * 2;
    let f = h * 2;

    let notes = vec![
        Some(Note::C(3)),
        Some(Note::G(4)),
        Some(Note::B(4)),
        None,
        Some(Note::G(4)),
        Some(Note::C(5)),
        Some(Note::B(4)),
        Some(Note::A(4)),
        Some(Note::G(4)),
        Some(Note::A(4)),
        Some(Note::B(4)),
        Some(Note::G(4)),
        //
        Some(Note::E(3)),
        Some(Note::G(4)),
        Some(Note::B(4)),
        None,
        Some(Note::G(4)),
        Some(Note::C(5)),
        Some(Note::B(4)),
        Some(Note::A(4)),
        Some(Note::G(4)),
        Some(Note::A(4)),
        Some(Note::B(4)),
        Some(Note::D(5)),
        Some(Note::B(4)),
        //
        Some(Note::C(3)),
        Some(Note::G(4)),
        Some(Note::B(4)),
        None,
        Some(Note::G(4)),
        Some(Note::C(5)),
        Some(Note::B(4)),
        Some(Note::A(4)),
        Some(Note::G(4)),
        Some(Note::A(4)),
        Some(Note::B(4)),
        Some(Note::G(4)),
        //
        Some(Note::E(3)),
        Some(Note::G(4)),
        Some(Note::B(4)),
        None,
        Some(Note::G(4)),
        Some(Note::C(5)),
        Some(Note::B(4)),
        Some(Note::A(4)),
        Some(Note::G(4)),
        Some(Note::A(4)),
        Some(Note::B(4)),
        Some(Note::D(5)),
        Some(Note::B(4)),
    ];
    let dur = vec![
        q, q, q, e, e, e, e, e, e, e, e, q, //
        q, q, q, e, e, e, e, e, e, e, e, e, e, //
        q, q, q, e, e, e, e, e, e, e, e, q, //
        q, q, q, e, e, e, e, e, e, e, e, e, e,
    ];
    let press = vec![
        h, h, f, 0, e, e, e, e, e, e, e, h, //
        h, h, f, 0, e, e, e, e, e, e, e, e, e, //
        h, h, f, 0, e, e, e, e, e, e, e, h, //
        h, h, f, 0, e, e, e, e, e, e, e, e, e,
    ];
    let he = h + e;
    let fe = f + e;
    let len = vec![
        he, he, fe, 0, q, q, q, q, q, q, q, he, //
        he, he, fe, 0, q, q, q, q, q, q, q, q, q, //
        he, he, fe, 0, q, q, q, q, q, q, q, he, //
        he, he, fe, 0, q, q, q, q, q, q, q, q, q, //
    ];

    let mut t = 0;
    let mut rng = rand::rng();
    let r: Vec<Option<Sound>> = notes
        .iter()
        .enumerate()
        .map(|(j, x)| match x {
            Some(n) => {
                t += dur[j];
                Some(Sound::new(
                    *n,
                    match instr {
                        Instruments::Simple => Instruments::Simple,
                        Instruments::Tsng => Instruments::Tsng,
                        Instruments::Piano(_) => Instruments::Piano(press[j]),
                    },
                    200,
                    t - dur[j] + rng.random_range(0..human),
                    t - dur[j] + len[j] + rng.random_range(0..human),
                ))
            }
            None => {
                t += dur[j];
                None
            }
        })
        .collect();
    let r: Vec<Sound> = r.iter().filter_map(|x| *x).collect();
    r
}
