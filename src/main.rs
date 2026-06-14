mod instruments;
mod music;
mod synth;

use synth::*;

fn main() {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut sounds: Vec<Sound> = music::travelers(44100, instruments::Instruments::Piano(0), 800);
    //let mut sounds: Vec<Sound> = music::travelers(44100, instruments::Instruments::Tsng, 800);
    let frame_size: usize = sounds.iter().map(|x| x.final_frame()).max().unwrap();

    let mut writer = hound::WavWriter::create("piano.wav", spec).unwrap();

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
