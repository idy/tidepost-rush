mod audio;
mod cast;
mod draw;
mod game;
mod mesh;
mod port;
#[cfg(any(test, not(target_os = "emscripten")))]
mod replay;
mod ui;

use audio::{Audio, Cue, Track};
use draw::Painter;
use game::{Game, Pad, Screen, Settings};
use gizlet_device_input::Input;
use raylib_sys as rl;
use std::ffi::CString;
use ui::Ui;

#[cfg(target_os = "emscripten")]
extern "C" {
    fn tidepost_load(buffer: *mut u8, capacity: i32) -> i32;
    fn tidepost_save(text: *const std::ffi::c_char);
    fn tidepost_active() -> i32;
    fn tidepost_chinese() -> i32;
    fn tidepost_viewport_width() -> i32;
    fn tidepost_viewport_height() -> i32;
    fn emscripten_set_main_loop_arg(
        callback: extern "C" fn(*mut std::ffi::c_void),
        app: *mut std::ffi::c_void,
        fps: i32,
        simulate: i32,
    );
}

#[cfg(not(target_os = "emscripten"))]
fn save_dir() -> std::path::PathBuf {
    std::env::var_os("GIZLET_SAVE_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".tidepost-rush")
        })
}

fn preferences() -> Settings {
    #[cfg(target_os = "emscripten")]
    let contents = unsafe {
        let mut buffer = [0; 128];
        let size = tidepost_load(buffer.as_mut_ptr(), 128).clamp(0, 127) as usize;
        String::from_utf8_lossy(&buffer[..size]).into_owned()
    };
    #[cfg(not(target_os = "emscripten"))]
    let contents = std::fs::read_to_string(save_dir().join("record.sav")).unwrap_or_default();
    let values: Vec<_> = contents.split_whitespace().collect();
    if let [best, chinese, music, sound, motion] = values.as_slice() {
        Settings {
            best: best.parse().unwrap_or_default(),
            chinese: *chinese == "true",
            music: *music == "true",
            sound: *sound == "true",
            motion: *motion == "true",
        }
    } else {
        #[cfg(target_os = "emscripten")]
        return Settings {
            chinese: unsafe { tidepost_chinese() != 0 },
            ..Settings::default()
        };
        #[cfg(not(target_os = "emscripten"))]
        Settings::default()
    }
}

fn store(prefs: Settings) {
    let text = format!(
        "{} {} {} {} {}",
        prefs.best, prefs.chinese, prefs.music, prefs.sound, prefs.motion
    );
    #[cfg(target_os = "emscripten")]
    unsafe {
        tidepost_save(CString::new(text).unwrap().as_ptr());
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        let dir = save_dir();
        let temp = dir.join("record.tmp");
        let result = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(&temp, text))
            .and_then(|_| std::fs::rename(&temp, dir.join("record.sav")));
        if let Err(error) = result {
            eprintln!("Could not save record: {error}");
        }
    }
}

struct App {
    game: Game,
    input: Input,
    last: u32,
    painter: Painter,
    ui: Ui,
    audio: Audio,
    previous: f64,
}

impl App {
    unsafe fn tick(&mut self) {
        #[cfg(target_os = "emscripten")]
        {
            let width = tidepost_viewport_width();
            let height = tidepost_viewport_height();
            if width > 0
                && height > 0
                && (width != rl::GetScreenWidth() || height != rl::GetScreenHeight())
            {
                rl::SetWindowSize(width, height);
            }
        }
        #[cfg(target_os = "emscripten")]
        let active = tidepost_active() != 0;
        #[cfg(not(target_os = "emscripten"))]
        let active = cfg!(feature = "gizlet-os") || rl::IsWindowFocused();
        let time = rl::GetTime();
        let elapsed = (time - self.previous).clamp(0.001, 0.09) as f32;
        self.previous = time;
        let mut pad = Pad::read(&self.input.read(time), &mut self.last);
        if !active {
            self.game.suspend();
            pad = Pad::default();
        }
        let steps = (elapsed * 60. - 0.045).ceil().max(1.) as u32;
        for _ in 0..steps {
            self.game.update(pad, elapsed / steps as f32);
            pad = Pad {
                walk: pad.walk,
                aim: pad.aim,
                shoot: pad.shoot,
                ..Pad::default()
            };
        }
        let track = match self.game.screen {
            Screen::Play | Screen::Pause if self.game.boss() => Track::Boss,
            Screen::Play | Screen::Pause => Track::Run,
            Screen::Lost | Screen::Won => Track::Silent,
            _ => Track::Home,
        };
        let settings = self.game.prefs;
        self.audio.tick(
            track,
            !active || self.game.screen == Screen::Pause,
            settings.music && active,
            settings.sound && active,
        );
        let mut impact = (0., 0., 0);
        for cue in self.game.sounds.drain(..) {
            let pulse = match cue {
                Cue::Hit => (0.09, 0.26, 29),
                Cue::Critical => (0.46, 0.56, 63),
                Cue::Break => (0.58, 0.32, 82),
                Cue::Dash => (0.06, 0.38, 48),
                Cue::Hurt => (0.49, 0.37, 105),
                Cue::Pulse => (0.82, 0.54, 135),
                _ => (0., 0., 0),
            };
            if pulse.2 > impact.2 {
                impact = pulse;
            }
            self.audio.play(cue);
        }
        if active && settings.motion && impact.2 > 0 {
            self.input.rumble(impact.0, impact.1, impact.2);
        }
        if self.game.changed {
            self.game.changed = false;
            store(settings);
        }
        self.paint(None);
    }
    unsafe fn paint(&mut self, file: Option<&std::path::Path>) {
        let (width, height) = (
            rl::GetScreenWidth().max(1) as f32,
            rl::GetScreenHeight().max(1) as f32,
        );
        if self.game.screen != Screen::Home {
            self.painter.render(&self.game, width, height);
        }
        rl::BeginDrawing();
        rl::ClearBackground(draw::color(draw::INK, 255));
        self.ui.paint(&self.game, &self.painter, width, height);
        if let Some(path) = file {
            rl::rlDrawRenderBatchActive();
            let image = rl::LoadImageFromScreen();
            let name = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            assert!(rl::ExportImage(image, name.as_ptr()));
            rl::UnloadImage(image);
        }
        rl::EndDrawing();
    }
    #[cfg(not(target_os = "emscripten"))]
    unsafe fn capture(&mut self, folder: &std::path::Path) {
        std::fs::create_dir_all(folder).unwrap();
        self.paint(Some(&folder.join("title.png")));
        self.game.screen = Screen::Guide;
        self.paint(Some(&folder.join("guide.png")));
        for (stage, name) in ["quay", "sunset", "reef"].iter().enumerate() {
            self.game.begin(stage);
            if stage == 2 {
                self.game.bots.clear();
                self.game.wave = 2;
                self.game.spawn_wave();
            }
            for frame in 0..210 {
                let pad = Pad {
                    shoot: (84..121).contains(&frame),
                    walk: if frame < 38 {
                        glam::Vec2::Y
                    } else {
                        glam::Vec2::ZERO
                    },
                    ..Pad::default()
                };
                self.game.update(pad, 1. / 60.);
                self.game.sounds.clear();
                if [30, 81, 86, 96, 111, 138, 166, 204].contains(&frame) {
                    self.paint(Some(&folder.join(format!("{name}-{frame}.png"))));
                    println!(
                        "{name}-{frame} tris={} draws={}",
                        self.painter.stats.tris, self.painter.stats.calls
                    );
                }
            }
            if stage == 0 {
                self.game.screen = Screen::Pause;
                self.paint(Some(&folder.join("pause.png")));
                self.game.screen = Screen::Perk;
                self.paint(Some(&folder.join("pip.png")));
            }
        }
        self.game.screen = Screen::Lost;
        self.paint(Some(&folder.join("retry.png")));
        self.delivery(folder);
    }
    #[cfg(not(target_os = "emscripten"))]
    unsafe fn delivery(&mut self, folder: &std::path::Path) {
        self.game = Game::new(Settings::default());
        let mut last = 0;
        let mut samples = Vec::new();
        let mut peak = (0, 0, 0);
        let mut boss_start = None;
        let mut next_shot = 0;
        for tick in 0..10800 {
            let instant = std::time::Instant::now();
            let pad = Pad::read(&replay::pilot(&self.game, tick, [0, 0]), &mut last);
            self.game.update(pad, 1. / 60.);
            self.game.sounds.clear();
            if self.game.boss() {
                boss_start.get_or_insert(tick);
            }
            let name = match self.game.screen {
                Screen::Won => Some("end".to_string()),
                Screen::Perk => Some(format!("offer-{}", self.game.stage)),
                Screen::Play
                    if tick >= next_shot
                        && self.game.wait == 0.
                        && (self.game.muzzle > 0.063
                            || self.game.pulse > 0.32
                            || self.game.ward > 0.) =>
                {
                    next_shot = tick + if self.game.boss() { 22 } else { 68 };
                    Some(format!("run-{}-{tick:04}", self.game.stage))
                }
                _ => None,
            };
            let capture = name.map(|name| folder.join(format!("{name}.png")));
            self.paint(capture.as_deref());
            if tick >= 60 && capture.is_none() {
                samples.push(instant.elapsed().as_secs_f64() * 1000.);
            }
            peak.0 = peak.0.max(self.painter.stats.tris);
            peak.1 = peak.1.max(self.painter.stats.calls);
            peak.2 = peak.2.max(self.game.orbs.len());
            if self.game.screen == Screen::Won {
                samples.sort_by(f64::total_cmp);
                println!("Full delivery in {:.1}s, boss {:.1}s, {} letters, {} pts, {} HP. Render peak {} tris, {} 3D draws, {} orbs. p95 {:.2}ms over {} frames without exports",tick as f32/60.,(tick-boss_start.unwrap()) as f32/60.,self.game.delivered,self.game.score,self.game.hp,peak.0,peak.1,peak.2,samples[samples.len()*95/100],samples.len());
                return;
            }
        }
        panic!("delivery stalled");
    }
    #[cfg(not(target_os = "emscripten"))]
    unsafe fn benchmark(&mut self, frames: usize) {
        use std::time::Instant;
        for stage in 0..3 {
            self.game.begin(stage);
            self.game.bots.clear();
            self.game.wave = if stage == 2 { 2 } else { 1 };
            self.game.spawn_wave();
            let mut samples = Vec::with_capacity(frames);
            let mut tris = 0;
            let mut calls = 0;
            for frame in 0..(frames + 60) {
                let instant = Instant::now();
                self.game.update(Pad::default(), 1. / 60.);
                self.game.hp = 100;
                self.game.yaw = (frame as f32 * 0.027).sin() * 0.55;
                self.game.sounds.clear();
                self.paint(None);
                if frame >= 60 {
                    samples.push(instant.elapsed().as_secs_f64() * 1000.);
                    tris = tris.max(self.painter.stats.tris);
                    calls = calls.max(self.painter.stats.calls);
                }
            }
            samples.sort_by(f64::total_cmp);
            println!("Route {} n={frames} mean={:.2} ms p95={:.2} ms p99={:.2} ms max={:.2} ms peak={tris} tris / {calls} draws",stage+1,samples.iter().sum::<f64>()/frames as f64,samples[frames*95/100],samples[frames*99/100],samples[frames-1]);
        }
    }
}

#[cfg(target_os = "emscripten")]
extern "C" fn next(app: *mut std::ffi::c_void) {
    unsafe {
        (*app.cast::<App>()).tick();
    }
}

fn main() {
    let handheld = cfg!(feature = "gizlet-os");
    let capture = std::env::var_os("TIDE_CAPTURE").map(std::path::PathBuf::from);
    let bench = std::env::var("TIDE_BENCH")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|&count| count > 0);
    let unattended = capture.is_some() || bench.is_some();
    if let Some(folder) = std::env::var_os("GIZLET_APP_DIR") {
        let _ = std::env::set_current_dir(folder);
    }
    #[cfg(feature = "gizlet-os")]
    if !std::path::Path::new("assets").is_dir() {
        if let Ok(bin) = std::env::current_exe() {
            if let Some(folder) = bin.ancestors().nth(2) {
                let _ = std::env::set_current_dir(folder);
            }
        }
    }
    unsafe {
        #[cfg(target_os = "macos")]
        if unattended {
            extern "C" {
                fn glfwInitHint(hint: i32, value: i32);
            }
            glfwInitHint(0x00051002, 0);
        }
        #[cfg(not(target_os = "emscripten"))]
        let size = std::env::var("TIDE_SIZE")
            .ok()
            .and_then(|value| {
                let (width, height) = value.split_once('x')?;
                Some((width.parse().ok()?, height.parse().ok()?))
            })
            .unwrap_or((1024, 768));
        #[cfg(target_os = "emscripten")]
        let size = (tidepost_viewport_width(), tidepost_viewport_height());
        let (width, height) = if handheld { (0, 0) } else { size };
        rl::SetTraceLogLevel(4);
        rl::SetConfigFlags(if handheld || cfg!(target_os = "emscripten") {
            0
        } else if unattended {
            128
        } else {
            4 | 8192
        });
        rl::InitWindow(width, height, c"Tidepost Rush".as_ptr());
        rl::SetExitKey(0);
        if !unattended && !cfg!(target_os = "emscripten") {
            rl::SetTargetFPS(60);
        }
        let lite = handheld || std::env::var_os("TIDE_LITE").is_some();
        let app = App {
            game: Game::new(if unattended {
                Settings::default()
            } else {
                preferences()
            }),
            input: Input::default(),
            last: 0,
            painter: Painter::new(lite),
            ui: Ui::new(),
            audio: Audio::new(!unattended || std::env::var_os("TIDE_AUDIO").is_some()),
            previous: rl::GetTime(),
        };
        #[cfg(not(target_os = "emscripten"))]
        {
            let mut app = app;
            if let Some(folder) = capture {
                app.capture(&folder);
            } else if let Some(count) = bench {
                app.benchmark(count);
            } else {
                while !rl::WindowShouldClose() && !app.game.exit {
                    app.tick();
                }
            }
            drop(app);
            rl::CloseWindow();
        }
        #[cfg(target_os = "emscripten")]
        emscripten_set_main_loop_arg(next, Box::into_raw(Box::new(app)).cast(), 0, 1);
    }
}
