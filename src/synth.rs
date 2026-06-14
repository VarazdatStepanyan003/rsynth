use crate::instruments::{Instrument, Instruments, Note};

#[derive(Clone, Copy)]
pub struct Sound {
    note: Note,
    vol: f32,
    frame_i: usize,
    frame_f: usize,
    instr: Instruments,
}

impl Sound {
    pub fn new(note: Note, instr: Instruments, vol: u8, frame_i: usize, frame_f: usize) -> Sound {
        Sound {
            note,
            instr,
            vol: (vol as f32 / 255.0) * (1 << 10) as f32,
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

    pub fn final_frame(&self) -> usize {
        self.frame_f
    }
}
