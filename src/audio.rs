use raylib_sys as rl;
use std::ffi::CStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    Home,
    Run,
    Boss,
    Silent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Tap,
    Start,
    Fire,
    Hit,
    Critical,
    Break,
    Dash,
    Pulse,
    Hurt,
    Heal,
    Talk,
    Alert,
    Clear,
    Win,
    Lose,
}

const GAIN: f32 = 0.67;
const EFFECTS: [(&CStr, f32, &[f32]); Cue::Lose as usize + 1] = [
    (c"assets/sound/tap.wav", 0.48, &[1.0]),
    (c"assets/sound/start.wav", 0.50, &[1.0]),
    (c"assets/sound/fire.wav", 0.35, &[1.0, 1.054, 0.963]),
    (c"assets/sound/hit.wav", 0.33, &[1.0, 1.08]),
    (c"assets/sound/critical.wav", 0.36, &[1.0, 1.0]),
    (c"assets/sound/break.wav", 0.38, &[1.0, 0.93, 1.06]),
    (c"assets/sound/dash.wav", 0.41, &[1.0]),
    (c"assets/sound/pulse.wav", 0.44, &[1.0]),
    (c"assets/sound/hurt.wav", 0.46, &[1.0]),
    (c"assets/sound/heal.wav", 0.40, &[1.0]),
    (c"assets/sound/talk.wav", 0.41, &[1.0, 1.08, 0.955]),
    (c"assets/sound/alert.wav", 0.32, &[1.0]),
    (c"assets/sound/clear.wav", 0.52, &[1.0]),
    (c"assets/sound/win.wav", 0.55, &[1.0]),
    (c"assets/sound/lose.wav", 0.54, &[1.0]),
];

struct Song {
    stream: rl::Music,
    _encoded: Vec<u8>,
}

impl Song {
    fn load(path: &str) -> Option<Self> {
        let encoded = std::fs::read(path).ok()?;
        let size = encoded.len().try_into().ok()?;
        if size == 0 {
            return None;
        }
        unsafe {
            let mut stream =
                rl::LoadMusicStreamFromMemory(c".mp3".as_ptr(), encoded.as_ptr(), size);
            if !rl::IsMusicValid(stream) || !rl::IsAudioStreamValid(stream.stream) {
                rl::UnloadMusicStream(stream);
                return None;
            }
            stream.looping = true;
            Some(Self {
                stream,
                _encoded: encoded,
            })
        }
    }
}

#[derive(Default)]
struct Effect {
    voices: Vec<rl::Sound>,
    next: usize,
}

impl Effect {
    fn load((path, _, pitches): (&CStr, f32, &[f32])) -> Self {
        let mut effect = Self::default();
        unsafe {
            let source = rl::LoadSound(path.as_ptr());
            if !rl::IsSoundValid(source) {
                rl::UnloadSound(source);
                return effect;
            }
            for (index, &pitch) in pitches.iter().enumerate() {
                let voice = if index == 0 {
                    source
                } else {
                    rl::LoadSoundAlias(source)
                };
                if rl::IsSoundValid(voice) {
                    rl::SetSoundPitch(voice, pitch);
                    effect.voices.push(voice);
                }
            }
        }
        effect
    }
}

pub struct Audio {
    owns_device: bool,
    songs: [Option<Song>; 3],
    effects: Vec<Effect>,
    current: Track,
    paused: bool,
    sfx: bool,
    played: u16,
    gain: f32,
}

impl Audio {
    pub fn new(enabled: bool) -> Self {
        let mut audio = Self {
            owns_device: false,
            songs: [None, None, None],
            effects: Vec::new(),
            current: Track::Silent,
            paused: false,
            sfx: false,
            played: 0,
            gain: GAIN,
        };
        if !enabled {
            return audio;
        }
        unsafe {
            if !rl::IsAudioDeviceReady() {
                rl::InitAudioDevice();
                if !rl::IsAudioDeviceReady() {
                    return audio;
                }
                audio.owns_device = true;
                rl::SetAudioStreamBufferSizeDefault(4096);
            }
        }
        audio.songs = [
            "assets/sound/home.mp3",
            "assets/sound/run.mp3",
            "assets/sound/boss.mp3",
        ]
        .map(Song::load);
        if audio.owns_device {
            unsafe { rl::SetAudioStreamBufferSizeDefault(0) };
        }
        audio.effects = EFFECTS.into_iter().map(Effect::load).collect();
        audio.sfx = true;
        audio
    }

    fn stream(&self) -> Option<rl::Music> {
        self.songs
            .get(self.current as usize)?
            .as_ref()
            .map(|song| song.stream)
    }

    pub fn tick(&mut self, track: Track, paused: bool, music: bool, sfx: bool) {
        if self.effects.is_empty() {
            return;
        }
        self.played = 0;
        unsafe {
            if self.sfx && !sfx {
                for effect in &self.effects {
                    for &voice in &effect.voices {
                        rl::StopSound(voice);
                    }
                }
                self.gain = GAIN;
            }
            self.sfx = sfx;
            if track != self.current {
                if let Some(stream) = self.stream() {
                    rl::StopMusicStream(stream);
                }
                self.current = Track::Silent;
                self.paused = false;
                self.gain = GAIN;
            }
            if paused || !music {
                if !self.paused {
                    if let Some(stream) = self.stream() {
                        rl::PauseMusicStream(stream);
                        self.paused = true;
                    }
                }
                return;
            }
            let start = self.current != track;
            self.current = track;
            if let Some(stream) = self.stream() {
                rl::SetMusicVolume(stream, self.gain);
                if start {
                    rl::PlayMusicStream(stream);
                } else if self.paused {
                    rl::ResumeMusicStream(stream);
                } else if !rl::IsMusicStreamPlaying(stream) {
                    rl::PlayMusicStream(stream);
                }
                self.paused = false;
                rl::UpdateMusicStream(stream);
                self.gain = (self.gain + 0.42 * rl::GetFrameTime()).min(GAIN);
            }
        }
    }

    pub fn play(&mut self, cue: Cue) {
        let bit = 1 << cue as usize;
        if !self.sfx || self.played & bit != 0 {
            return;
        }
        let effect = &mut self.effects[cue as usize];
        let Some(&voice) = effect.voices.get(effect.next) else {
            return;
        };
        unsafe {
            if cue == Cue::Alert && rl::IsSoundPlaying(voice) {
                return;
            }
            let headroom = 1.0 + 0.23 * self.played.count_ones() as f32;
            rl::SetSoundVolume(voice, EFFECTS[cue as usize].1 / headroom);
            rl::PlaySound(voice);
        }
        self.played |= bit;
        effect.next = (effect.next + 1) % effect.voices.len();
        let level = match cue {
            Cue::Clear | Cue::Win | Cue::Lose => 0.19,
            Cue::Start | Cue::Talk | Cue::Pulse | Cue::Hurt => 0.46,
            _ => GAIN,
        };
        self.gain = self.gain.min(level);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        unsafe {
            for effect in &self.effects {
                if let Some((&source, aliases)) = effect.voices.split_first() {
                    for &alias in aliases {
                        rl::UnloadSoundAlias(alias);
                    }
                    rl::UnloadSound(source);
                }
            }
            for song in self.songs.iter().flatten() {
                rl::UnloadMusicStream(song.stream);
            }
            if self.owns_device {
                rl::CloseAudioDevice();
            }
        }
    }
}
