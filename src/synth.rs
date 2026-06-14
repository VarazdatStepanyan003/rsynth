use crate::instruments::Instrument;
use crate::instruments::Playable;

pub struct Sound {
    note: Note,
    vol: f32,
    frame_i: usize,
    frame_f: usize,
    instr: Instrument,
}

impl Sound {
    pub fn new(note: Note, instr: Instrument, vol: u8, frame_i: usize, frame_f: usize) -> Sound {
        Sound {
            note,
            instr,
            vol: (vol as f32 / 255.0) * (1 << 13) as f32,
            frame_i,
            frame_f,
        }
    }

    pub fn alive(&self, frame: usize) -> bool {
        frame < self.frame_f
    }

    pub fn pressed(&self, frame: usize) -> bool {
        frame >= self.frame_i
    }

    pub fn play(&self, frame: usize, sample_rate: u16) -> i16 {
        let t = frame - self.frame_i;
        self.instr.play(t, &self.note, self.vol, sample_rate)
    }
}

pub enum Note {
    A,
    As,
    B,
    C,
    Cs,
    D,
    Ds,
    E,
    F,
    Fs,
    G,
    Gs,
}
