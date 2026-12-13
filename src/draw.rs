use crate::{
    cast,
    game::*,
    mesh::{channels, Geo, Shape},
    port,
};
use glam::{vec2, vec3, Mat4, Vec2, Vec3};
use raylib_sys as rl;
use std::ffi::CString;

pub const PAPER: u32 = 0xfff7dc;
pub const INK: u32 = 0x06233a;
pub const AQUA: u32 = 0x55ffed;
pub const GOLD: u32 = 0xffdc58;
pub const CORAL: u32 = 0xff593e;

pub fn color(rgb: u32, alpha: u8) -> rl::Color {
    rl::Color {
        r: (rgb >> 16) as u8,
        g: (rgb >> 8) as u8,
        b: rgb as u8,
        a: alpha,
    }
}
pub fn point(xpos: f32, ypos: f32) -> rl::Vector2 {
    rl::Vector2 { x: xpos, y: ypos }
}
pub fn rect(left: f32, top: f32, width: f32, height: f32) -> rl::Rectangle {
    rl::Rectangle {
        x: left,
        y: top,
        width,
        height,
    }
}

struct Program {
    shader: rl::Shader,
    matrix: i32,
    sun: i32,
    mist: i32,
    effect: i32,
}

impl Program {
    unsafe fn new() -> Self {
        let mobile = rl::rlGetVersion() >= 5;
        let vertex = if mobile {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 330\n"
        };
        let frag = if mobile {
            "#version 300 es\nprecision mediump float;\n"
        } else {
            "#version 330\n"
        };
        let vertex = CString::new(format!("{vertex}{}", include_str!("coast.vert"))).unwrap();
        let frag = CString::new(format!("{frag}{}", include_str!("coast.frag"))).unwrap();
        let shader = rl::LoadShaderFromMemory(vertex.as_ptr(), frag.as_ptr());
        assert_ne!(
            shader.id,
            rl::rlGetShaderIdDefault(),
            "coast lighting unavailable"
        );
        Self {
            shader,
            matrix: rl::GetShaderLocation(shader, c"rows[0]".as_ptr()),
            sun: rl::GetShaderLocation(shader, c"sun".as_ptr()),
            mist: rl::GetShaderLocation(shader, c"mist".as_ptr()),
            effect: rl::GetShaderLocation(shader, c"effect".as_ptr()),
        }
    }
    unsafe fn set(&self, id: i32, values: &[f32]) {
        rl::rlSetUniform(id, values.as_ptr().cast(), 3, values.len() as i32 / 4);
    }
    unsafe fn model(
        &self,
        shape: &Shape,
        matrix: Mat4,
        yaw: f32,
        flash: f32,
        near: bool,
        tally: &mut Tally,
    ) {
        let (sine, cosine) = yaw.sin_cos();
        let light = Mat4::from_rotation_y(-yaw).transform_vector3(vec3(-0.48, 0.81, 0.34));
        self.set(
            self.sun,
            &[
                light.x,
                light.y,
                light.z,
                if near || yaw != 0. { 0.52 } else { 0.06 },
            ],
        );
        self.set(
            self.effect,
            &[-sine, cosine, flash, if near { 1. } else { 0. }],
        );
        self.set(self.matrix, &matrix.to_cols_array());
        tally.tris += shape.draw();
        tally.calls += 1;
    }
}

#[derive(Default, Copy, Clone)]
pub struct Tally {
    pub tris: usize,
    pub calls: usize,
}

pub struct Painter {
    shader: Program,
    sets: Vec<Shape>,
    enemies: Vec<Shape>,
    otters: Vec<Shape>,
    gadget: Shape,
    shadow: Shape,
    gift: Shape,
    orb: Shape,
    reflected: Shape,
    frame: rl::RenderTexture,
    pub projection: Mat4,
    pub stats: Tally,
    lite: bool,
}

fn buoy(rgb: u32) -> Geo {
    let mut shape = Geo::new();
    shape.ell([0.; 3], [0.205; 3], 7, 4, rgb);
    shape.tube([0., 0., 0.12], [0., 0., 0.21], 0.15, 0.095, 7, PAPER);
    shape
}

fn letter() -> Geo {
    let mut geo = Geo::new();
    geo.box3([0.; 3], [0.68, 0.46, 0.12], 0xdbfff2);
    for side in [-1., 1.] {
        geo.block(
            [side * 0.154, 0.084, 0.064],
            [0.405, 0.046, 0.02],
            [0., 0., side * 0.58],
            0x16a594,
        );
    }
    geo.tube([0., -0.03, 0.07], [0., -0.03, 0.09], 0.10, 0.10, 8, CORAL);
    geo
}

impl Painter {
    pub unsafe fn new(lite: bool) -> Self {
        let mut shadow = Geo::new();
        shadow.tube([0., 0., 0.], [0., 0.016, 0.], 0.84, 0.83, 12, 0x725564);
        shadow.tube([0., 0.017, 0.], [0., 0.019, 0.], 0.56, 0.55, 10, 0x483e55);
        let sets = (0..3)
            .map(|stage| Shape::upload(port::harbor(stage)))
            .collect();
        let enemies = (0..12)
            .map(|index| Shape::upload(cast::enemy(index / 3, (index % 3) as u8)))
            .collect();
        let otters = (0..3)
            .map(|pose| Shape::upload(cast::otter(pose)))
            .collect();
        Self {
            shader: Program::new(),
            sets,
            enemies,
            otters,
            gadget: Shape::upload(cast::blaster()),
            shadow: Shape::upload(shadow),
            gift: Shape::upload(letter()),
            orb: Shape::upload(buoy(0xff3914)),
            reflected: Shape::upload(buoy(AQUA)),
            frame: std::mem::zeroed(),
            projection: Mat4::IDENTITY,
            stats: Tally::default(),
            lite,
        }
    }
    unsafe fn resize(&mut self, width: f32, height: f32) {
        let limit = if self.lite { 336. } else { 960. };
        let factor = (limit / height).min(limit * 1.9 / width).min(1.);
        let frame_width = (width * factor).round().max(1.) as i32;
        let frame_height = (height * factor).round().max(1.) as i32;
        if self.frame.texture.width != frame_width || self.frame.texture.height != frame_height {
            if self.frame.id != 0 {
                rl::UnloadRenderTexture(self.frame);
            }
            self.frame = rl::LoadRenderTexture(frame_width, frame_height);
            rl::SetTextureFilter(self.frame.texture, 1);
        }
    }
    pub unsafe fn compose(&self, width: f32, height: f32) {
        let tex = self.frame.texture;
        rl::rlDisableColorBlend();
        rl::DrawTexturePro(
            tex,
            rect(0., 0., tex.width as f32, -(tex.height as f32)),
            rect(0., 0., width, height),
            point(0., 0.),
            0.,
            color(0xffffff, 255),
        );
        rl::rlDrawRenderBatchActive();
        rl::rlEnableColorBlend();
    }
    pub fn project(&self, pos: Vec3) -> Option<Vec2> {
        let clip = self.projection * pos.extend(1.);
        if clip.w < 0.08 {
            return None;
        }
        Some(vec2(
            0.5 + clip.x / clip.w * 0.5,
            0.5 - clip.y / clip.w * 0.5,
        ))
    }
    pub unsafe fn render(&mut self, game: &Game, width: f32, height: f32) {
        self.resize(width, height);
        let aspect = width / height;
        let stage = game.stage;
        let actor = matches!(
            game.screen,
            Screen::Perk | Screen::Guide | Screen::Won | Screen::Lost
        );
        let active = game.screen == Screen::Play || game.screen == Screen::Pause;
        let time = game.clock;
        let motion = if game.prefs.motion { 1. } else { 0. };
        let kick = game.recoil;
        let yaw = if actor {
            0.
        } else {
            game.yaw + motion * game.shake * 0.025 * (time * 113.).sin()
        };
        let pitch = if actor {
            -0.12
        } else {
            game.pitch + motion * (kick * 0.018 + game.shake * 0.035 * (time * 83.).cos())
        };
        let focal = if actor {
            49.
        } else {
            62. + motion * game.dash * 52.
        };
        let camera = if actor {
            vec3(0., 1.35, 4.)
        } else {
            space(
                game.player,
                EYE + motion * (game.stride * 2.).sin() * game.speed * 0.039,
            )
        };
        let view = Mat4::from_rotation_x(-pitch)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_translation(-camera);
        let lens = Mat4::perspective_rh_gl(focal.to_radians(), aspect, 0.045, 96.);
        let clip = lens * view;
        self.projection = clip;
        self.stats = Tally::default();
        let sky = [
            (0x067ec9, 0xb0f6f1, 0xfff5bd),
            (0x804586, 0xffaf67, 0xffed9e),
            (0x0d1242, 0x7856ae, 0xb4eeff),
        ][stage];
        let vw = self.frame.texture.width;
        let vh = self.frame.texture.height;
        rl::BeginTextureMode(self.frame);
        rl::ClearBackground(color(sky.1, 255));
        let horizon = vh as f32 * (0.5 + pitch.tan() * lens.y_axis.y * 0.5);
        let top = (horizon - vh as f32 * 0.7) as i32;
        if top > 0 {
            rl::DrawRectangle(0, 0, vw, top.min(vh), color(sky.0, 255));
        }
        rl::DrawRectangleGradientV(
            0,
            top,
            vw,
            (vh as f32 * 0.7) as i32 + 1,
            color(sky.0, 255),
            color(sky.1, 255),
        );
        if let Some(sun) =
            self.project(camera + vec3(19., if stage == 1 { 11. } else { 18. }, -48.))
        {
            let center = point(sun.x * vw as f32, sun.y * vh as f32);
            for (radius, alpha) in [(0.184, 18), (0.127, 36), (0.083, 65), (0.074, 255)] {
                rl::DrawCircleV(center, radius * vh as f32, color(sky.2, alpha));
            }
        }
        rl::rlDrawRenderBatchActive();
        rl::rlDisableColorBlend();
        rl::rlEnableDepthTest();
        rl::rlEnableShader(self.shader.shader.id);
        let fog = channels(sky.1);
        self.shader.set(
            self.shader.mist,
            &[fog[0], fog[1], fog[2], if stage == 2 { 1. } else { 0. }],
        );
        let mut draw = |shape: &Shape, transform: Mat4, rotation: f32, flash: f32, near: bool| {
            let projection = if near { lens } else { clip };
            self.shader.model(
                shape,
                projection * transform,
                rotation,
                flash,
                near,
                &mut self.stats,
            );
        };
        draw(&self.sets[stage], Mat4::IDENTITY, 0., 0., false);
        let pose = |pos: Vec3, yaw: f32, scale: f32| {
            Mat4::from_translation(pos)
                * Mat4::from_rotation_y(yaw)
                * Mat4::from_scale(Vec3::splat(scale))
        };
        if actor {
            let shift = 0.254;
            let pos = vec3(shift * aspect * 2.66, 0.012, 1.);
            let rotation = -0.39 + 0.07 * (time * 2.7).sin();
            draw(&self.shadow, pose(pos, 0., 0.78), 0., 0., false);
            let selection = if game.screen == Screen::Lost {
                0
            } else if game.screen == Screen::Won {
                2
            } else {
                (time * 1.8) as usize % 3
            };
            let stretch = Mat4::from_scale(vec3(1., 1. + (time * 4.4).sin() * 0.014, 1.));
            draw(
                &self.otters[selection],
                pose(pos, rotation, 0.985) * stretch,
                rotation,
                0.,
                false,
            );
        }
        if active {
            let inside = |pos: Vec3, radius: f32| {
                let ndc = clip * pos.extend(1.);
                ndc.w > -radius
                    && ndc.x.abs() < ndc.w + radius * lens.x_axis.x
                    && ndc.y.abs() < ndc.w + radius * lens.y_axis.y
            };
            for bot in &game.bots {
                let center = bot.center();
                if !inside(center, bot.size() * 1.3) {
                    continue;
                }
                let scale = bot.size() * (bot.age * 5.).clamp(0.15, 1.);
                let facing = angle(bot.at - game.player);
                let rotation = -facing;
                let frame = if bot.charging() {
                    2
                } else {
                    (bot.beat * 5.) as usize % 2
                };
                draw(
                    &self.shadow,
                    pose(space(bot.at, 0.012), 0., scale * 0.86),
                    0.,
                    0.,
                    false,
                );
                let squash = bot.flash * 1.55;
                let stretch = Mat4::from_scale(vec3(1. + squash, 1. - squash, 1.));
                draw(
                    &self.enemies[bot.kind * 3 + frame],
                    pose(center, rotation, scale) * stretch,
                    rotation,
                    bot.flash * 8.,
                    false,
                );
            }
            for loot in &game.loot {
                let pos = space(loot.at, 0.54 + 0.1 * (time * 4.3).sin());
                if inside(pos, 0.5) {
                    let rotation = -angle(loot.at - game.player) + (time * 3.3).sin() * 0.56;
                    draw(&self.gift, pose(pos, rotation, 1.), rotation, 0., false);
                }
            }
            for orb in &game.orbs {
                if !inside(orb.pos, 0.5) {
                    continue;
                }
                let which = if orb.returned {
                    &self.reflected
                } else {
                    &self.orb
                };
                draw(which, pose(orb.pos, -yaw, 1.), -yaw, 0., false);
            }
            let sway = game.stride;
            let offset = vec3(
                0.012 * sway.cos() * game.speed,
                0.008 * (sway * 2.).sin() * game.speed - kick * 0.012 - game.dash * 0.32,
                kick * 0.033,
            );
            let gadget = Mat4::from_translation(offset) * Mat4::from_rotation_x(0.025 * kick);
            draw(&self.gadget, gadget, 0., game.muzzle * 1.3, true);
        }
        rl::rlDisableVertexArray();
        rl::rlDisableVertexBuffer();
        rl::rlDisableShader();
        rl::rlDisableDepthTest();
        rl::rlEnableColorBlend();
        rl::EndTextureMode();
    }
}

impl Drop for Painter {
    fn drop(&mut self) {
        unsafe {
            if self.frame.id != 0 {
                rl::UnloadRenderTexture(self.frame);
            }
            rl::UnloadShader(self.shader.shader);
        }
    }
}
