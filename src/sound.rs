use crate::battle::*;
use macroquad::audio::*;
pub struct Soundscape {
    clips: Vec<Sound>,
    song: Sound,
}
impl Soundscape {
    pub async fn load(muted: bool) -> Self {
        let mut clips = Vec::new();
        for i in 0..10 {
            clips.push(load_sound_from_bytes(&effect(i)).await.unwrap());
        }
        let song = load_sound_from_bytes(include_bytes!("../assets/ash.ogg"))
            .await
            .unwrap();
        play_sound(
            &song,
            PlaySoundParams {
                looped: true,
                volume: if muted { 0. } else { 0.23 },
            },
        );
        Self { clips, song }
    }
    pub fn mute(&self, v: bool) {
        set_sound_volume(&self.song, if v { 0. } else { 0.23 });
    }
    pub fn play(&self, n: usize) {
        play_sound(
            &self.clips[n],
            PlaySoundParams {
                looped: false,
                volume: if n == SWORD { 0.29 } else { 0.56 },
            },
        );
    }
}
// Generate short nonmusical transients for steel, rushing air, and impact.
fn effect(which: usize) -> Vec<u8> {
    let len = ([0.17, 0.25, 0.42, 0.54, 0.24, 0.28, 0.72, 1.3, 0.12, 0.59][which] * 44100.) as u32;
    let mut data = Vec::new();
    data.extend(b"RIFF");
    data.extend((36 + len * 2).to_le_bytes());
    data.extend(b"WAVEfmt ");
    data.extend(16u32.to_le_bytes());
    data.extend([1, 0, 1, 0]);
    data.extend(44100u32.to_le_bytes());
    data.extend(88200u32.to_le_bytes());
    data.extend([2, 0, 16, 0]);
    data.extend(b"data");
    data.extend((len * 2).to_le_bytes());
    let mut seed = 47u32;
    let mut low = 0.;
    for i in 0..len {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = seed as i32 as f32 / i32::MAX as f32;
        low = low * 0.88 + w * 0.12;
        let t = i as f32 / 44100.;
        let u = i as f32 / len as f32;
        let tone = |hz: f32| (std::f32::consts::TAU * hz * t).sin();
        let ring = |f: f32| tone(f) * 0.48 + tone(f * 2.726) * 0.24 + tone(f * 4.15) * 0.14;
        let boom = tone(48. + 97. * (-t * 31.).exp()) * (-t * 16.).exp();
        let snap = w * (-t * 73.).exp();
        let z = match which {
            SWORD | ROLL => {
                ((low * 3.2 + w * 0.21) * (std::f32::consts::PI * u).sin()
                    + 0.08 * tone(940. - 660. * u))
                    * (1. - u)
            }
            GUARD => snap + ring(1253.) * (-t * 7.).exp() + boom * 0.4,
            CLEAR => ring(493.) * (-t * 3.).exp() + 0.6 * boom,
            HEAL => ring(599. + 410. * u) * u * (1. - u) * 2.,
            SELECT => ring(824.) * (-t * 36.).exp(),
            ROAR => (low * 2. + tone(92. - 49. * u) * 0.72) * (1. - u) + snap,
            _ => {
                let freq = if which == IMPACT { 860. } else { 451. };
                (snap
                    + boom * 1.3
                    + low * 2.4 * (-t * 8.).exp()
                    + ring(freq) * if which == HURT { 0.03 } else { 0.51 } * (-t * 15.).exp())
                    * (1. - u)
            }
        };
        data.extend(((z.tanh() * (1. - u.powi(5)) * 30500.) as i16).to_le_bytes());
    }
    data
}
