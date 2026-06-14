mod instruments;
mod synth;

use instruments::Instrument;
use synth::*;

fn main() {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let frame_size: usize = 50000;

    let mut writer = hound::WavWriter::create("out.wav", spec).unwrap();

    let mut sounds: Vec<Sound> = vec![];
    sounds.push(Sound::new(Note::C, Instrument::Simple, 200, 0, 30000));
    sounds.push(Sound::new(Note::E, Instrument::Simple, 200, 10000, 40000));
    sounds.push(Sound::new(Note::G, Instrument::Simple, 200, 20000, 50000));

    for t in 0..frame_size {
        sounds.retain(|x| x.alive(t));
        let mut res = 0i16;
        for sound in &sounds {
            if sound.pressed(t) {
                res += sound.play(t, 44100)
            }
        }
        writer.write_sample(res).unwrap();
    }
    writer.finalize().unwrap();
}
