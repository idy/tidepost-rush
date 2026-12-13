use crate::{audio::Cue, port};
use gizlet_device_input::{Button, Frame};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[cfg(test)]
mod tests;

pub const EYE: f32 = 1.42;
pub const ROUTES: [&[&[usize]]; 3] = [
    &[&[0, 0, 1], &[0, 1, 0, 1], &[2, 0, 1, 0]],
    &[
        &[1, 0, 2, 1],
        &[2, 0, 1, 2, 0],
        &[1, 2, 0, 1, 0],
        &[2, 2, 1, 0, 1],
    ],
    &[&[1, 2, 0, 2, 1], &[0, 1, 1, 2, 2], &[3, 0, 1]],
];

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum Screen {
    Home,
    Guide,
    Play,
    Pause,
    Perk,
    Lost,
    Won,
}

#[derive(Default, Clone, Copy)]
pub struct Pad {
    pub walk: Vec2,
    pub aim: Vec2,
    pub menu: i32,
    pub shoot: bool,
    pub confirm: bool,
    pub back: bool,
    pub pulse: bool,
    pub face: bool,
    pub start: bool,
    pub language: bool,
}

impl Pad {
    pub fn read(frame: &Frame, last: &mut u32) -> Self {
        let held = |key| frame.active(key);
        let pressed = |key| held(key) && *last & (1 << (key as u32)) == 0;
        let pair = |positive, negative| held(positive) as i32 - held(negative) as i32;
        let [left, right] = frame.mapped.sticks;
        use Button::*;
        let menu = if pressed(Down) || pressed(Right) {
            1
        } else if pressed(Up) || pressed(Left) {
            -1
        } else {
            0
        };
        let controls = Self {
            walk: vec2(
                left.0 + pair(R1, L1) as f32,
                -left.1 + pair(Up, Down) as f32,
            )
            .clamp_length_max(1.),
            aim: vec2(
                (right.0 + pair(Right, Left) as f32).clamp(-1., 1.),
                -right.1,
            ),
            shoot: held(A) || held(R2) || frame.mapped.triggers[1] > 0.35,
            confirm: pressed(A),
            back: pressed(B),
            pulse: pressed(X) || pressed(L2),
            face: pressed(Y),
            start: pressed(Start),
            language: pressed(Select),
            menu,
        };
        *last = frame.mapped.bits();
        controls
    }
}

#[derive(Clone, Copy)]
pub struct Bot {
    pub kind: usize,
    pub at: Vec2,
    pub hp: i32,
    pub beat: f32,
    pub timer: f32,
    pub flash: f32,
    pub push: Vec2,
    pub age: f32,
}

impl Bot {
    pub fn max(&self) -> i32 {
        [55, 42, 115, 900][self.kind]
    }
    pub fn size(&self) -> f32 {
        [1.05, 0.93, 1.32, 2.45][self.kind]
    }
    pub fn center(&self) -> Vec3 {
        let height = [0.82, 1.93, 1.05, 2.45][self.kind]
            + (self.beat * 3.).sin() * [0.045, 0.25, 0.05, 0.21][self.kind];
        space(self.at, height)
    }
    pub fn charging(&self) -> bool {
        self.timer < 0.61
    }
}
pub struct Orb {
    pub pos: Vec3,
    pub dir: Vec3,
    pub returned: bool,
}
pub struct Fx {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub color: u32,
    pub life: f32,
}
pub struct Loot {
    pub at: Vec2,
    pub life: f32,
}
pub struct Pop {
    pub pos: Vec3,
    pub amount: i32,
    pub life: f32,
    pub crit: bool,
}

pub fn space(at: Vec2, height: f32) -> Vec3 {
    vec3(at.x, height, at.y)
}
pub fn flat(pos: Vec3) -> Vec2 {
    vec2(pos.x, pos.z)
}
pub fn angle(offset: Vec2) -> f32 {
    offset.x.atan2(-offset.y)
}
pub fn delta(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}
pub fn forward(yaw: f32) -> Vec2 {
    vec2(yaw.sin(), -yaw.cos())
}

fn intersect(origin: Vec2, direction: Vec2, wall: [f32; 4], margin: f32) -> Option<f32> {
    let center = vec2(wall[0], wall[1]) - origin;
    let half = vec2(wall[2], wall[3]) + margin;
    let inv = vec2(
        if direction.x.abs() < 0.00001 {
            1e6
        } else {
            1. / direction.x
        },
        if direction.y.abs() < 0.00001 {
            1e6
        } else {
            1. / direction.y
        },
    );
    let low = (center - half) * inv;
    let high = (center + half) * inv;
    let entry = low.min(high).max_element().max(0.);
    (entry <= low.max(high).min_element()).then_some(entry)
}

pub fn visible(walls: &[[f32; 4]], from: Vec2, to: Vec2) -> bool {
    !walls
        .iter()
        .any(|&wall| intersect(from, to - from, wall, 0.).is_some_and(|distance| distance < 1.))
}

fn slide(walls: &[[f32; 4]], from: Vec2, motion: Vec2, radius: f32) -> Vec2 {
    let mut pos = from;
    for axis in 0..2 {
        let transverse = 1 - axis;
        let prior = pos[axis];
        pos[axis] = (prior + motion[axis]).clamp(-11.95 + radius, 11.95 - radius);
        for wall in walls {
            if (pos[transverse] - wall[transverse]).abs() >= wall[transverse + 2] + radius - 0.0001
            {
                continue;
            }
            let low = wall[axis] - wall[axis + 2] - radius;
            let high = wall[axis] + wall[axis + 2] + radius;
            if prior <= low + 0.0001 {
                pos[axis] = pos[axis].min(low);
            } else if prior >= high - 0.0001 {
                pos[axis] = pos[axis].max(high);
            }
        }
    }
    pos
}

fn detour(walls: &[[f32; 4]], from: Vec2, target: Vec2, radius: f32) -> Vec2 {
    let clearance = radius - 0.01;
    let nearest = walls
        .iter()
        .filter_map(|&wall| {
            intersect(from, target - from, wall, clearance)
                .filter(|&time| time < 1.)
                .map(|time| (time, wall))
        })
        .min_by(|first, second| first.0.total_cmp(&second.0));
    let Some((_, wall)) = nearest else {
        return (target - from).normalize_or_zero();
    };
    let center = vec2(wall[0], wall[1]);
    let extent = vec2(wall[2], wall[3]) + radius + 0.06;
    let mut best = f32::INFINITY;
    let mut direction = (target - from).normalize_or_zero();
    for side in [Vec2::ONE, vec2(1., -1.), -Vec2::ONE, vec2(-1., 1.)] {
        let corner = center + extent * side;
        let path = corner - from;
        if path.length_squared() < 0.0025
            || walls
                .iter()
                .any(|&other| intersect(from, path, other, clearance).is_some_and(|time| time < 1.))
        {
            continue;
        }
        let blocked =
            intersect(corner, target - corner, wall, clearance).is_some_and(|time| time < 1.);
        let cost = path.length() + corner.distance(target) + if blocked { 4. } else { 0. };
        if cost < best {
            best = cost;
            direction = path.normalize();
        }
    }
    direction
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub chinese: bool,
    pub music: bool,
    pub sound: bool,
    pub motion: bool,
    pub best: i32,
}

impl Default for Settings {
    fn default() -> Self {
        let chinese = std::env::var("GIZLET_LANG").is_ok_and(|lang| lang.starts_with("zh"));
        Self {
            chinese,
            music: true,
            sound: true,
            motion: true,
            best: 0,
        }
    }
}

pub struct Game {
    pub screen: Screen,
    pub prefs: Settings,
    pub changed: bool,
    pub menu: i32,
    pub exit: bool,
    pub clock: f32,
    pub elapsed: f32,
    pub stage: usize,
    pub wave: usize,
    pub wait: f32,
    pub walls: Vec<[f32; 4]>,
    pub bots: Vec<Bot>,
    pub orbs: Vec<Orb>,
    pub fx: Vec<Fx>,
    pub loot: Vec<Loot>,
    pub pop: Vec<Pop>,
    pub player: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub score: i32,
    pub chain: i32,
    pub chain_time: f32,
    pub delivered: i32,
    pub dash: f32,
    pub dash_cd: f32,
    pub energy: f32,
    pub pulse: f32,
    pub hurt: f32,
    pub hurt_angle: f32,
    pub recoil: f32,
    pub shake: f32,
    pub stop: f32,
    pub hit: f32,
    pub critical: bool,
    pub muzzle: f32,
    pub impact: Vec3,
    pub stride: f32,
    pub speed: f32,
    pub toast: f32,
    pub message: usize,
    pub sounds: Vec<Cue>,
    pub perks: [bool; 4],
    pub level_time: f32,
    pub focus: Option<usize>,
    pub defeated_boss: bool,
    dash_dir: Vec2,
    fire_cd: f32,
    seed: u32,
    saved_score: i32,
    saved_count: i32,
    turning: Option<f32>,
    boss_phase: usize,
    pub ward: f32,
    iframes: f32,
}

impl Game {
    pub fn new(prefs: Settings) -> Self {
        Self {
            screen: Screen::Home,
            prefs,
            changed: false,
            menu: 0,
            exit: false,
            clock: 0.,
            elapsed: 0.,
            stage: 0,
            wave: 0,
            wait: 0.,
            walls: vec![],
            bots: Vec::with_capacity(6),
            orbs: Vec::with_capacity(32),
            fx: Vec::with_capacity(90),
            loot: vec![],
            pop: vec![],
            player: vec2(0., 8.),
            yaw: 0.,
            pitch: 0.,
            hp: 100,
            max_hp: 100,
            score: 0,
            chain: 0,
            chain_time: 0.,
            delivered: 0,
            dash: 0.,
            dash_cd: 0.,
            energy: 0.,
            pulse: 0.,
            hurt: 0.,
            hurt_angle: 0.,
            recoil: 0.,
            shake: 0.,
            stop: 0.,
            hit: 0.,
            critical: false,
            muzzle: 0.,
            impact: Vec3::ZERO,
            stride: 0.,
            speed: 0.,
            toast: 0.,
            message: 0,
            sounds: Vec::with_capacity(8),
            perks: [false; 4],
            level_time: 0.,
            focus: None,
            defeated_boss: false,
            dash_dir: Vec2::ZERO,
            fire_cd: 0.,
            seed: 13,
            saved_score: 0,
            saved_count: 0,
            turning: None,
            boss_phase: 0,
            ward: 0.,
            iframes: 0.,
        }
    }
    pub fn begin(&mut self, stage: usize) {
        self.boss_phase = 0;
        self.ward = 0.;
        self.defeated_boss = false;
        self.screen = Screen::Play;
        self.menu = 0;
        self.stage = stage;
        self.saved_score = self.score;
        self.saved_count = self.delivered;
        self.wave = 0;
        self.walls = port::barriers(stage);
        self.player = vec2(0., 8.);
        self.yaw = 0.;
        self.pitch = 0.;
        self.energy = if stage == 0 { 50. } else { 100. };
        self.max_hp = if self.perks[1] { 140 } else { 100 };
        self.hp = self.max_hp;
        self.orbs.clear();
        self.fx.clear();
        self.loot.clear();
        self.bots.clear();
        self.pop.clear();
        self.level_time = 0.;
        self.wait = 0.;
        self.focus = None;
        self.turning = None;
        self.dash = 0.;
        self.dash_cd = 0.;
        self.chain = 0;
        self.chain_time = 0.;
        self.hurt = 0.;
        self.hit = 0.;
        self.stop = 0.;
        self.shake = 0.;
        self.recoil = 0.;
        self.muzzle = 0.;
        self.pulse = 0.;
        self.iframes = 0.;
        self.fire_cd = 0.17;
        self.spawn_wave();
        self.say(stage);
        self.sounds.push(Cue::Start);
    }
    fn say(&mut self, message: usize) {
        if matches!(message, 4 | 5 | 6 | 9) && (self.message != message || self.toast <= 0.) {
            self.sounds.push(Cue::Talk);
        }
        self.toast = 2.55;
        self.message = message;
    }
    pub fn spawn_wave(&mut self) {
        let layout = ROUTES[self.stage][self.wave];
        for (index, &kind) in layout.iter().enumerate() {
            let spots = [
                vec2(0., -3.),
                vec2(-2., -0.4),
                vec2(2., -0.6),
                vec2(-8.5, -9.75),
                vec2(8.5, -9.75),
                vec2(0., -9.6),
                vec2(10., 0.),
                vec2(-10., 0.),
                vec2(0., 10.),
                vec2(9., 9.8),
                vec2(-9., 9.8),
            ];
            let at = (0..spots.len())
                .map(|offset| {
                    spots[(index + offset + self.wave * 3 * (kind != 3) as usize) % spots.len()]
                })
                .find(|&spot| {
                    spot.distance(self.player) > 5.
                        && self
                            .bots
                            .iter()
                            .all(|other| other.at.distance(spot) > other.size() + 0.8)
                })
                .unwrap_or(spots[index]);
            self.spawn(kind, at, index);
        }
        self.sounds.push(Cue::Alert);
    }
    fn spawn(&mut self, kind: usize, at: Vec2, index: usize) {
        let mut bot = Bot {
            kind,
            at,
            hp: 0,
            beat: index as f32 * 1.53,
            timer: 1.8 + 0.43 * index as f32,
            flash: 0.,
            push: Vec2::ZERO,
            age: 0.,
        };
        bot.hp = bot.max();
        self.bots.push(bot);
    }
    pub fn boss(&self) -> bool {
        self.stage == 2 && self.wave == 2
    }
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    fn burst(&mut self, point: Vec3, color: u32, count: usize, force: f32) {
        for _ in 0..count.min(88usize.saturating_sub(self.fx.len())) {
            let dir = vec3(
                self.random() - 0.5,
                self.random() - 0.25,
                self.random() - 0.5,
            );
            let life = 0.18 + self.random() * 0.33;
            self.fx.push(Fx {
                pos: point,
                velocity: dir * force,
                color,
                life,
            });
        }
    }
    fn movement(&mut self, input: Pad, dt: f32) {
        if input.face {
            let target = self.bots.iter().min_by(|first, second| {
                let cost = |enemy: &Bot| {
                    enemy.at.distance(self.player)
                        + if visible(&self.walls, self.player, enemy.at) {
                            0.
                        } else {
                            30.
                        }
                };
                cost(first).total_cmp(&cost(second))
            });
            self.turning =
                Some(target.map_or(self.yaw + PI, |enemy| angle(enemy.at - self.player)));
            self.pitch = 0.;
        }
        if let Some(goal) = self.turning {
            let turn = delta(goal - self.yaw);
            self.yaw += turn.clamp(-15. * dt, 15. * dt);
            if turn.abs() < 15. * dt {
                self.turning = None;
            }
        } else {
            self.yaw += input.aim.x * dt * 2.58;
        }
        self.pitch = (self.pitch + input.aim.y * dt * 1.9).clamp(-0.76, 0.76);
        if input.aim.y.abs() < 0.04 {
            self.pitch *= (-3. * dt).exp();
        }
        let ahead = forward(self.yaw);
        let motion = ahead * input.walk.y + ahead.perp() * input.walk.x;
        if input.back && self.dash_cd <= 0. {
            self.dash_dir = if motion.length_squared() > 0.01 {
                motion.normalize()
            } else {
                ahead
            };
            self.dash = 0.18;
            self.iframes = self.iframes.max(0.29);
            self.dash_cd = if self.perks[3] { 0.63 } else { 1.14 };
            self.sounds.push(Cue::Dash);
        }
        let velocity = if self.dash > 0. {
            self.dash_dir * 20.
        } else {
            motion * 5.05
        };
        self.player = slide(&self.walls, self.player, velocity * dt, 0.42);
        self.speed += (motion.length() - self.speed) * (dt * 10.).min(1.);
        self.stride += self.speed * dt * 10.;
        if input.shoot && self.turning.is_none() {
            if let Some(index) = self.aimed() {
                let offset = self.bots[index].at - self.player;
                if input.aim.x.abs() < 0.12 {
                    self.yaw += delta(angle(offset) - self.yaw) * (dt * 8.).min(1.);
                }
                if input.aim.y.abs() < 0.12 {
                    let elevation = (self.bots[index].center().y - EYE).atan2(offset.length());
                    self.pitch += (elevation - self.pitch) * (dt * 10.).min(1.);
                }
            }
        }
        self.yaw = delta(self.yaw);
    }
    pub fn aimed(&self) -> Option<usize> {
        let mut closest = None;
        let mut cost = f32::MAX;
        for (index, bot) in self.bots.iter().enumerate() {
            let offset = bot.at - self.player;
            let range = offset.length();
            let yaw = delta(angle(offset) - self.yaw).abs();
            let pitch = ((bot.center().y - EYE).atan2(range) - self.pitch).abs();
            let width = (0.74 * bot.size()).atan2(range);
            let penalty = yaw + pitch * 0.18 + range * 0.005;
            if penalty < cost
                && yaw < width + 0.135
                && pitch < width + 0.25
                && visible(&self.walls, self.player, bot.at)
            {
                closest = Some(index);
                cost = penalty;
            }
        }
        closest
    }
    fn fire(&mut self) {
        self.fire_cd = if self.perks[0] { 0.124 } else { 0.173 };
        self.muzzle = 0.093;
        self.recoil = 1.;
        self.shake = self.shake.max(0.095);
        self.sounds.push(Cue::Fire);
        if let Some(index) = self.aimed() {
            let bot = self.bots[index];
            let distance = bot.at.distance(self.player);
            let accuracy = delta(angle(bot.at - self.player) - self.yaw).abs() * distance;
            let critical = bot.charging() && accuracy < bot.size() * 0.62;
            self.impact = bot.center()
                - space((bot.at - self.player).normalize_or_zero(), 0.) * bot.size() * 0.58;
            if bot.kind == 3 && self.ward > 0. {
                self.burst(self.impact, 0x6cdfff, 6, 6.);
                self.sounds.push(Cue::Hit);
            } else {
                let amount = match (bot.kind == 3, critical) {
                    (true, true) => 24,
                    (true, false) => 11,
                    (false, true) => 38,
                    (false, false) => 17,
                };
                self.damage(index, amount, critical);
            }
        } else {
            let direction = forward(self.yaw);
            let mut range = 30.;
            for &wall in &self.walls {
                if let Some(hit) = intersect(self.player, direction, wall, 0.) {
                    if EYE + hit * self.pitch.tan() < 2.1 && hit < range {
                        range = hit;
                    }
                }
            }
            if self.pitch < 0. {
                range = range.min(-EYE / self.pitch.tan());
            }
            self.impact = space(
                self.player + direction * range,
                (EYE + range * self.pitch.tan()).max(0.06),
            );
            if range < 29. {
                self.burst(self.impact, 0x8effff, 4, 3.);
            }
        }
    }
    fn damage(&mut self, index: usize, amount: i32, crit: bool) {
        let bot = &mut self.bots[index];
        bot.hp -= amount;
        bot.flash = 0.10;
        bot.push =
            (bot.at - self.player).normalize_or_zero() * if bot.kind == 3 { 0.23 } else { 2.35 };
        let pos = bot.center();
        let broken = bot.hp <= 0;
        self.hit = if broken || crit { 0.17 } else { 0.098 };
        self.critical = crit || broken;
        self.energy = (self.energy + if broken { 12. } else { 3.5 }).min(100.);
        self.score += amount;
        self.pop.push(Pop {
            pos: pos + Vec3::Y * bot.size() * 0.5,
            amount,
            life: 0.41,
            crit,
        });
        self.burst(
            pos,
            if crit { 0xffce2c } else { 0x79ffff },
            if crit { 12 } else { 6 },
            7.,
        );
        if broken {
            let bot = self.bots.swap_remove(index);
            self.chain = (self.chain + 1).min(9);
            self.chain_time = 4.2;
            self.score += (90 + bot.kind as i32 * 45) * self.chain;
            self.delivered += 1;
            if bot.kind == 3 {
                self.defeated_boss = true;
                self.ward = 0.;
            }
            self.shake = 0.48;
            self.stop = 0.041;
            self.burst(pos, 0xff5b30, 18, 10.);
            self.burst(pos, 0xffdf47, 10, 9.);
            self.sounds.push(Cue::Break);
            if self.delivered % 3 == 0 || bot.kind == 2 {
                self.loot.push(Loot {
                    at: bot.at,
                    life: 11.,
                });
            }
        } else if crit {
            self.shake = 0.37;
            self.stop = 0.028;
            self.sounds.push(Cue::Critical);
        } else {
            self.sounds.push(Cue::Hit);
        }
    }
    fn reflect(&mut self) {
        self.energy = 0.;
        self.pulse = 0.53;
        self.iframes = 0.65;
        self.shake = 0.62;
        self.sounds.push(Cue::Pulse);
        let mut reflected = false;
        for shot in &mut self.orbs {
            if shot.returned {
                continue;
            }
            reflected = true;
            shot.returned = true;
            shot.dir = -shot.dir.normalize_or_zero() * 19.;
        }
        if reflected {
            self.say(5);
        }
        for index in (0..self.bots.len()).rev() {
            let target = self.bots[index];
            if target.at.distance(self.player) < 8. && visible(&self.walls, self.player, target.at)
            {
                self.damage(index, if self.perks[2] { 99 } else { 60 }, true);
            }
        }
    }
    fn hurt(&mut self, origin: Vec2, amount: i32) {
        if self.iframes > 0. {
            return;
        }
        self.hp = (self.hp - amount).max(0);
        self.chain = 0;
        self.hurt = 0.45;
        self.iframes = 0.72;
        self.hurt_angle = angle(origin - self.player);
        self.shake = 0.70;
        self.sounds.push(Cue::Hurt);
        if self.hp < 35 {
            self.say(6);
        }
    }
    fn enemies(&mut self, dt: f32) {
        for index in 0..self.bots.len() {
            let mut bot = self.bots[index];
            bot.beat += dt;
            bot.age += dt;
            bot.flash = (bot.flash - dt).max(0.);
            let offset = self.player - bot.at;
            let dir = offset.normalize_or_zero();
            let range = offset.length();
            let sight = visible(&self.walls, self.player, bot.at);
            let kind = bot.kind;
            let radius = [0.53, 0.46, 0.69, 1.24][kind];
            let desired = [2.65, 6.75, 4.75, 7.1][kind];
            let travel = if !sight {
                detour(&self.walls, bot.at, self.player, radius)
            } else {
                let walk = ((range - desired) * 0.85).clamp(-1., 1.);
                let weave = (bot.beat * 1.32).sin() * [0.28, 0.89, 0.49, 0.35][kind];
                dir * walk + dir.perp() * weave
            };
            let mut velocity = travel * [2.46, 2.19, 1.64, 1.93][kind];
            if bot.charging() && sight {
                velocity *= 0.24;
            }
            for (other_index, other) in self.bots.iter().enumerate() {
                if other_index == index {
                    continue;
                }
                let gap = bot.at - other.at;
                let overlap = (bot.size() + other.size()) * 0.78 - gap.length();
                if overlap > 0. {
                    velocity += gap.normalize_or_zero() * overlap * 3.8;
                }
            }
            if range < radius + 1.39 && sight {
                velocity -= dir * 9.;
            }
            bot.at = slide(&self.walls, bot.at, (velocity + bot.push) * dt, radius);
            bot.push *= (-10. * dt).exp();
            if sight {
                bot.timer -= dt;
                if bot.timer <= 0. {
                    let spread = [0, 0, 1, 2 + self.boss_phase as i32][kind];
                    let speed = [5.4, 6.1, 5.7, 6.4][kind] + self.stage as f32 * 0.34;
                    for lane in -spread..=spread {
                        let direction = forward(angle(offset) + lane as f32 * 0.20);
                        let elevation = (EYE - bot.center().y) / range.max(1.);
                        self.orbs.push(Orb {
                            pos: bot.center(),
                            dir: space(direction, elevation) * speed,
                            returned: false,
                        });
                    }
                    bot.timer = [2.75, 2.2, 3.05, 1.82][kind]
                        - self.boss_phase as f32 * 0.24
                        - self.stage as f32 * 0.09;
                    if !self.sounds.iter().any(|cue| matches!(cue, Cue::Alert)) {
                        self.sounds.push(Cue::Alert);
                    }
                }
            } else {
                bot.timer = bot.timer.max(0.58);
            }
            if range < radius + 0.71 && sight {
                self.hurt(bot.at, 14);
            }
            if kind == 3 && self.boss_phase < 2 && bot.hp < 600 - self.boss_phase as i32 * 300 {
                self.boss_phase += 1;
                self.ward = 3.25;
                self.energy = 100.;
                bot.timer = 0.85;
                self.say(9);
                self.sounds.push(Cue::Alert);
                if self.bots.len() < 5 {
                    self.spawn(1, vec2(-10., -8.), 1);
                    self.spawn(0, vec2(10., -8.), 2);
                }
            }
            self.bots[index] = bot;
        }
    }
    fn projectiles(&mut self, dt: f32) {
        for index in (0..self.orbs.len()).rev() {
            let shot = &mut self.orbs[index];
            let old = flat(shot.pos);
            if shot.returned {
                if let Some(target) = self
                    .bots
                    .iter()
                    .filter(|bot| visible(&self.walls, old, bot.at))
                    .min_by(|first, second| {
                        first
                            .at
                            .distance_squared(old)
                            .total_cmp(&second.at.distance_squared(old))
                    })
                {
                    shot.dir = (target.center() - shot.pos).normalize_or_zero() * 19.;
                }
            }
            shot.pos += shot.dir * dt;
            let pos = flat(shot.pos);
            if pos.abs().max_element() > 12. || !visible(&self.walls, old, pos) {
                self.orbs.swap_remove(index);
            } else if shot.returned {
                if let Some(target) = self
                    .bots
                    .iter()
                    .position(|bot| bot.at.distance(pos) < bot.size() * 0.82)
                {
                    self.damage(target, if self.perks[2] { 105 } else { 66 }, true);
                    self.orbs.swap_remove(index);
                }
            } else if pos.distance(self.player) < 0.56 {
                self.hurt(old, 11 + self.stage as i32 * 2);
                self.orbs.swap_remove(index);
            }
        }
    }
    fn collect(&mut self, dt: f32) {
        for index in (0..self.loot.len()).rev() {
            let item = &mut self.loot[index];
            item.life -= dt;
            if item.life <= 0. {
                self.loot.swap_remove(index);
                continue;
            }
            let offset = self.player - item.at;
            if offset.length() < 3.6 && visible(&self.walls, self.player, item.at) {
                item.at += offset.normalize_or_zero() * dt * 8.;
                if offset.length() < 1.2 {
                    self.hp = (self.hp + 18).min(self.max_hp);
                    self.energy = (self.energy + 15.).min(100.);
                    self.score += 80;
                    self.loot.swap_remove(index);
                    self.sounds.push(Cue::Heal);
                    self.say(8);
                }
            }
        }
    }
    fn finish(&mut self, won: bool) {
        self.screen = if won { Screen::Won } else { Screen::Lost };
        self.menu = 0;
        self.sounds.push(if won { Cue::Win } else { Cue::Lose });
        if self.score > self.prefs.best {
            self.prefs.best = self.score;
            self.changed = true;
        }
    }
    fn pause(&mut self) {
        self.screen = Screen::Pause;
        self.menu = 0;
        self.sounds.push(Cue::Tap);
    }
    pub fn suspend(&mut self) {
        if self.screen == Screen::Play {
            self.pause();
        }
    }
    fn home(&mut self) {
        let mut fresh = Self::new(self.prefs);
        fresh.changed = self.changed;
        fresh.clock = self.clock;
        fresh.sounds.push(Cue::Tap);
        *self = fresh;
    }
    fn menus(&mut self, input: Pad) {
        let count = match self.screen {
            Screen::Home => {
                if cfg!(target_os = "emscripten") {
                    2
                } else {
                    3
                }
            }
            Screen::Pause => 5,
            Screen::Perk | Screen::Lost => 2,
            _ => 1,
        };
        if input.language {
            self.prefs.chinese = !self.prefs.chinese;
            self.changed = true;
            self.sounds.push(Cue::Talk);
        }
        if input.menu != 0 {
            self.menu = (self.menu + input.menu).rem_euclid(count);
            self.sounds.push(Cue::Tap);
        }
        let ok = input.confirm || input.start;
        match self.screen {
            Screen::Home if ok => match self.menu {
                0 => self.begin(0),
                1 => {
                    self.screen = Screen::Guide;
                    self.sounds.push(Cue::Talk);
                }
                _ => self.exit = true,
            },
            Screen::Guide if ok => self.begin(0),
            Screen::Guide | Screen::Lost if input.back => self.home(),
            Screen::Pause if input.back || input.start || input.confirm && self.menu == 0 => {
                self.screen = Screen::Play;
                self.sounds.push(Cue::Tap);
            }
            Screen::Pause if input.confirm => {
                match self.menu {
                    1 => self.prefs.music = !self.prefs.music,
                    2 => self.prefs.sound = !self.prefs.sound,
                    3 => self.prefs.motion = !self.prefs.motion,
                    _ => self.home(),
                }
                self.changed = true;
                self.sounds.push(Cue::Tap);
            }
            Screen::Perk if ok => {
                self.perks[self.stage * 2 + self.menu as usize] = true;
                self.begin(self.stage + 1);
            }
            Screen::Lost if ok && self.menu == 0 => {
                self.score = self.saved_score;
                self.delivered = self.saved_count;
                self.begin(self.stage);
            }
            Screen::Lost if ok => self.home(),
            Screen::Won if ok || input.back => self.home(),
            _ => {}
        }
    }
    pub fn update(&mut self, input: Pad, mut dt: f32) {
        self.clock += dt;
        if self.screen != Screen::Play {
            self.menus(input);
            return;
        }
        if input.start {
            self.pause();
            return;
        }
        if self.stop > 0. {
            self.stop -= dt;
            dt *= 0.18;
        }
        self.elapsed += dt;
        self.level_time += dt;
        for timer in [
            &mut self.toast,
            &mut self.dash,
            &mut self.dash_cd,
            &mut self.fire_cd,
            &mut self.hurt,
            &mut self.iframes,
            &mut self.pulse,
            &mut self.hit,
            &mut self.muzzle,
            &mut self.chain_time,
        ] {
            *timer = (*timer - dt).max(0.);
        }
        self.recoil *= (-17. * dt).exp();
        self.shake *= (-14. * dt).exp();
        if self.chain_time == 0. {
            self.chain = 0;
        }
        self.fx.retain_mut(|spark| {
            spark.velocity.y -= 11. * dt;
            spark.pos += spark.velocity * dt;
            spark.life -= dt;
            spark.life > 0. && spark.pos.y > 0.
        });
        self.pop.retain_mut(|number| {
            number.pos.y += 1.65 * dt;
            number.life -= dt;
            number.life > 0.
        });
        self.movement(input, dt);
        if input.pulse && self.energy >= 100. {
            self.reflect();
        }
        if input.shoot && self.fire_cd <= 0. && self.wait <= 0. {
            self.fire();
        }
        let ward_before = self.ward;
        self.ward = (self.ward - dt).max(0.);
        if self.ward == 0. && ward_before > 0. && !self.defeated_boss {
            self.say(7);
        }
        self.enemies(dt);
        self.projectiles(dt);
        if self.hp > 0 {
            self.collect(dt);
        }
        self.focus = self.aimed();
        if self.hp <= 0 {
            self.finish(false);
            return;
        }
        if self.bots.is_empty() {
            if self.wait == 0. {
                self.orbs.clear();
                self.wait = 1.55;
                self.sounds.push(Cue::Clear);
                self.say(3);
            }
            self.wait -= dt;
            if self.wait <= 0. {
                self.wait = 0.;
                if self.wave + 1 < ROUTES[self.stage].len() {
                    self.wave += 1;
                    self.spawn_wave();
                    if self.boss() {
                        self.say(4);
                    }
                } else {
                    self.score += self.hp * 7;
                    if self.stage == 2 {
                        self.finish(true);
                    } else {
                        self.screen = Screen::Perk;
                        self.menu = 0;
                        self.sounds.push(Cue::Talk);
                    }
                }
            }
        }
    }
}
