use crate::{draw::*, game::*};
use glam::{vec2, Vec2};
use raylib_sys as rl;
use std::{ffi::CString, path::PathBuf};

pub struct Ui {
    regular: rl::Font,
    hero: rl::Font,
    cover: rl::Texture2D,
    pip: rl::Texture2D,
    scale: f32,
    width: f32,
    height: f32,
    chinese: bool,
}

const PANEL_SKEW: f32 = 28.;
const TIPS: [(&str, &str); 10] = [
    (
        "Hold A to fire. Y finds your mark!",
        "按住 A 连射，按 Y 转向敌人！",
    ),
    (
        "Hit a charging core for a critical!",
        "趁核心蓄力时命中，打出暴击！",
    ),
    (
        "Press X to send their shots back!",
        "能量满了按 X，弹幕原路奉还！",
    ),
    ("Mail secured! Catch your breath.", "信件到手！歇口气。"),
    (
        "The Crown Squid! Save your pulse.",
        "王冠乌贼来了！留好潮汐反弹。",
    ),
    ("Special delivery!", "原件奉还！"),
    ("Grab a letter to heal!", "快去捡信件回血！"),
    ("Watch the flanks!", "小心两侧的援兵！"),
    ("Letter recovered! HP +18", "找回信件！体力 +18"),
    (
        "Shield up! X returns its volley.",
        "护盾开启！等弹幕靠近按 X 反弹！",
    ),
];

unsafe fn font(file: PathBuf, size: i32, letters: &[i32]) -> rl::Font {
    let name = CString::new(file.to_string_lossy().as_bytes()).unwrap();
    let face = rl::LoadFontEx(name.as_ptr(), size, letters.as_ptr(), letters.len() as i32);
    rl::SetTextureFilter(face.texture, 1);
    face
}

impl Ui {
    pub unsafe fn new() -> Self {
        let mut letters: Vec<i32> = (32..=126).collect();
        letters.extend(
            include_str!("ui.rs")
                .chars()
                .filter(|letter| !letter.is_ascii())
                .map(|letter| letter as i32),
        );
        letters.sort_unstable();
        letters.dedup();
        let file = std::env::var_os("GIZLET_FONT_DIR")
            .map(|folder| PathBuf::from(folder).join("GizletSans-Bold.ttf"))
            .filter(|path| path.is_file())
            .unwrap_or_else(|| "assets/fonts/GizletSans-Bold.ttf".into());
        let cover = rl::LoadTexture(c"assets/title.png".as_ptr());
        let pip = rl::LoadTexture(c"assets/pip.png".as_ptr());
        rl::SetTextureFilter(cover, 1);
        rl::SetTextureFilter(pip, 1);
        Self {
            regular: font(file, 50, &letters),
            hero: font(
                "assets/fonts/Montserrat-BlackItalic.ttf".into(),
                96,
                &letters[..95],
            ),
            cover,
            pip,
            scale: 1.,
            width: 640.,
            height: 480.,
            chinese: false,
        }
    }
    fn pick<'a>(&self, en: &'a str, zh: &'a str) -> &'a str {
        if self.chinese {
            zh
        } else {
            en
        }
    }
    unsafe fn panel(&self, left: f32, top: f32, width: f32, height: f32, rgb: u32, alpha: u8) {
        let scale = self.scale;
        rl::DrawRectangleRec(
            rect(left * scale, top * scale, width * scale, height * scale),
            color(rgb, alpha),
        );
    }
    unsafe fn dash(&self, start: Vec2, end: Vec2, size: f32, rgb: u32, alpha: u8) {
        let screen = |pos: Vec2| point(pos.x * self.scale, pos.y * self.scale);
        rl::DrawLineEx(
            screen(start),
            screen(end),
            size * self.scale,
            color(rgb, alpha),
        );
    }
    unsafe fn disk(&self, pos: Vec2, size: f32, rgb: u32, alpha: u8) {
        rl::DrawCircleSector(
            point(pos.x * self.scale, pos.y * self.scale),
            size * self.scale,
            0.,
            360.,
            12,
            color(rgb, alpha),
        );
    }
    unsafe fn stripe(&self, left: f32, top: f32, width: f32, height: f32, rgb: u32, alpha: u8) {
        let skew = (height * 0.21).min(PANEL_SKEW).min(width * 0.45);
        let vert = |xpos: f32, ypos: f32| point(xpos * self.scale, ypos * self.scale);
        let corners = [
            vert(left + skew, top),
            vert(left, top + height),
            vert(left + width - skew, top + height),
            vert(left + width, top),
        ];
        rl::DrawTriangle(corners[0], corners[1], corners[2], color(rgb, alpha));
        rl::DrawTriangle(corners[0], corners[2], corners[3], color(rgb, alpha));
    }
    unsafe fn type_at(
        &self,
        value: &str,
        at: Vec2,
        (size, width): (f32, f32),
        rgb: u32,
        hero: bool,
        align: f32,
    ) {
        let font = if hero && value.is_ascii() {
            self.hero
        } else {
            self.regular
        };
        let text = CString::new(value).unwrap();
        let size = size * self.scale;
        let length = rl::MeasureTextEx(font, text.as_ptr(), size, 0.).x;
        let adjust = (width * self.scale / length.max(1.)).min(1.);
        let origin = point(
            at.x * self.scale - length * adjust * align,
            at.y * self.scale - size * adjust * 0.51,
        );
        rl::DrawTextEx(
            font,
            text.as_ptr(),
            origin,
            size * adjust,
            0.,
            color(rgb, 255),
        );
    }
    unsafe fn label(&self, value: &str, left: f32, mid: f32, size: f32, width: f32, rgb: u32) {
        self.type_at(value, vec2(left, mid), (size, width), rgb, false, 0.);
    }
    unsafe fn big(&self, value: &str, left: f32, mid: f32, size: f32, width: f32, rgb: u32) {
        self.type_at(value, vec2(left, mid), (size, width), rgb, true, 0.);
    }
    unsafe fn center(&self, value: &str, mid: f32, size: f32, width: f32, rgb: u32) {
        self.type_at(
            value,
            vec2(self.width * 0.5, mid),
            (size, width),
            rgb,
            false,
            0.5,
        );
    }
    unsafe fn option(&self, text: &str, selected: bool, left: f32, mid: f32, width: f32) {
        let tint = if selected { GOLD } else { 0x0a3449 };
        let shift = if selected { 5. } else { 0. };
        self.stripe(left + shift, mid - 19., width, 38., tint, 245);
        self.stripe(
            left + shift + 4.,
            mid - 19.,
            9.,
            38.,
            if selected { CORAL } else { 0x18647b },
            255,
        );
        self.label(
            text,
            left + 25. + shift,
            mid,
            23.,
            width - 56.,
            if selected { INK } else { PAPER },
        );
        if selected {
            self.big(">", left + width - 25., mid, 22., 20., INK);
        }
    }
    unsafe fn home(&self, game: &Game) {
        let (width, height) = (self.width, self.height);
        let texture = self.cover;
        if texture.id != 0 {
            let zoom = (width / texture.width as f32).max(height / texture.height as f32);
            let crop = rect(
                (texture.width as f32 - width / zoom) * 0.72,
                (texture.height as f32 - height / zoom) * 0.5,
                width / zoom,
                height / zoom,
            );
            rl::DrawTexturePro(
                texture,
                crop,
                rect(0., 0., width * self.scale, height * self.scale),
                point(0., 0.),
                0.,
                color(0xffffff, 255),
            );
        }
        let left = width * 0.057;
        let mid = height * 0.5;
        rl::DrawRectangleGradientH(
            0,
            0,
            ((left + 405.) * self.scale) as i32,
            (height * self.scale) as i32,
            color(0x041838, 210),
            color(0x06183a, 0),
        );
        self.stripe(left + 8., mid - 195., 184., 23., CORAL, 255);
        self.big(
            "P I P   /   A I R M A I L",
            left + 21.,
            mid - 184.,
            16.,
            156.,
            PAPER,
        );
        for (offset, tint) in [(5., 0x052744), (0., PAPER)] {
            self.big("TIDEPOST", left, mid - 135. + offset, 70., 318., tint);
            self.big(
                "RUSH",
                left,
                mid - 76. + offset,
                84.,
                251.,
                if offset == 0. { GOLD } else { tint },
            );
        }
        if self.chinese {
            self.label("潮汐快递", left + 9., mid - 25., 27., 225., PAPER);
        }
        for (index, (en, zh)) in [
            ("Start shift", "开始派送"),
            ("Field guide", "操作指南"),
            ("Quit", "退出游戏"),
        ]
        .iter()
        .enumerate()
        {
            if index == 2 && cfg!(target_os = "emscripten") {
                continue;
            }
            self.option(
                self.pick(en, zh),
                index as i32 == game.menu,
                left,
                mid + 30. + index as f32 * 46.,
                202.,
            );
        }
        if game.prefs.best > 0 {
            self.big(
                &format!("BEST  {:06}", game.prefs.best),
                left + 6.,
                mid + 162.,
                18.,
                200.,
                PAPER,
            );
        }
        self.stripe(left - 1., height - 39., 245., 26., INK, 211);
        self.label(
            self.pick(
                "A   Confirm      SELECT   中文",
                "A   确认       SELECT   English",
            ),
            left + 10.,
            height - 26.,
            16.,
            222.,
            PAPER,
        );
    }
    unsafe fn story(&self, game: &Game) {
        let middle = self.height * 0.5;
        let outer = (self.width * 0.044).min(66.);
        let width = (self.width * 0.505).min(404.);
        let skew = PANEL_SKEW;
        let padding = 22.;
        let left = outer + skew + padding;
        let area = width - 2. * (skew + padding);
        self.stripe(outer, middle - 204., width, 408., INK, 243);
        self.stripe(outer + skew, middle - 204., 67., 5., AQUA, 255);
        self.stripe(outer + skew + 71., middle - 204., 21., 5., GOLD, 255);
        let title = match game.screen {
            Screen::Guide => self.pick("Field guide", "派送指南"),
            Screen::Perk => self.pick("Route clear!", "航线畅通！"),
            Screen::Won => self.pick("Mail delivered!", "全数送达！"),
            _ => self.pick("Lost at sea", "落水啦！"),
        };
        self.big("PIP    /    TIDEPOST", left, middle - 169., 16., area, AQUA);
        self.big(title, left, middle - 133., 38., area, GOLD);
        self.panel(left, middle - 105., area, 1., AQUA, 88);
        let option = |label: &str, selected: bool, mid: f32| {
            self.option(label, selected, left, middle + mid, area - 5.)
        };
        if game.screen == Screen::Guide {
            for (index, (key, en, zh)) in [
                ("D-PAD", "Walk / turn", "前进、后退和转向"),
                ("L / R", "Strafe", "左右平移"),
                ("A / R2", "Hold to fire", "按住连射"),
                ("B", "Dash", "踏浪冲刺"),
                ("Y", "Face a threat", "转向最近的敌人"),
                ("X / L2", "Tide pulse", "满能量反弹"),
                ("START", "Pause / audio", "暂停和声音设置"),
            ]
            .iter()
            .enumerate()
            {
                let row = middle - 82. + index as f32 * 26.;
                self.stripe(left, row - 10., 63., 20., 0x10516a, 246);
                self.type_at(key, vec2(left + 31.5, row), (15., 52.), AQUA, true, 0.5);
                self.label(self.pick(en, zh), left + 75., row, 19., area - 75., PAPER);
            }
            self.label(
                self.pick("Sticks move and aim.", "左摇杆移动，右摇杆瞄准。"),
                left,
                middle + 105.,
                17.,
                area,
                AQUA,
            );
            self.label(
                self.pick("Collect letters to heal.", "拾取信件可以恢复体力。"),
                left,
                middle + 127.,
                17.,
                area,
                AQUA,
            );
            self.panel(left, middle + 147., area, 1., AQUA, 88);
            self.label(
                self.pick(
                    "A   Start shift       B   Back",
                    "A   开始派送       B   返回",
                ),
                left,
                middle + 171.,
                19.,
                area,
                GOLD,
            );
        } else if game.screen == Screen::Perk {
            let gifts = [
                (("Rapid tide", "连潮"), ("Fire 40% faster", "射速提升 40%")),
                (
                    ("Shell vest", "贝壳护甲"),
                    ("Gain 40 max HP", "体力上限增加 40"),
                ),
                (
                    ("High tide", "涨潮"),
                    ("Stronger waves and returns", "反弹和冲击伤害提升"),
                ),
                (
                    ("Jet fins", "飞鱼鳍"),
                    ("Shorter dash cooldown", "冲刺冷却大幅缩短"),
                ),
            ];
            self.label(
                if game.stage == 0 {
                    self.pick("Pick a parcel, partner!", "搭档，挑个包裹吧！")
                } else {
                    self.pick("Last stop, Star Reef!", "下一站，星光礁！")
                },
                left,
                middle - 76.,
                21.,
                area,
                PAPER,
            );
            for index in 0..2 {
                let (name, body) = gifts[game.stage * 2 + index];
                let mid = -22. + index as f32 * 87.;
                option(self.pick(name.0, name.1), game.menu == index as i32, mid);
                self.label(
                    self.pick(body.0, body.1),
                    left + 6.,
                    middle + mid + 37.,
                    18.,
                    area - 6.,
                    PAPER,
                );
            }
            self.panel(left, middle + 140., area, 1., AQUA, 88);
            self.label(
                self.pick("A   Equip and sail", "A   选择并出发"),
                left,
                middle + 166.,
                19.,
                area,
                GOLD,
            );
        } else {
            let win = game.screen == Screen::Won;
            self.label(
                if win {
                    self.pick("Just in time for sunrise!", "刚好赶在日出前送到了！")
                } else {
                    self.pick("I'll dry the letters.", "我来烘干信件，再试一次吧！")
                },
                left,
                middle - 77.,
                20.,
                area,
                PAPER,
            );
            self.big(
                &format!("{:06}", game.score),
                left,
                middle - 27.,
                49.,
                area,
                PAPER,
            );
            self.label(
                &format!(
                    "{} {}    /    {:02}:{:02}",
                    game.delivered,
                    self.pick("LETTERS", "封信件"),
                    game.elapsed as i32 / 60,
                    game.elapsed as i32 % 60
                ),
                left,
                middle + 13.,
                19.,
                area,
                AQUA,
            );
            self.panel(left, middle + 47., area, 1., AQUA, 88);
            if win {
                self.big(
                    &format!("BEST    {:06}", game.prefs.best),
                    left,
                    middle + 82.,
                    22.,
                    area,
                    GOLD,
                );
                option(self.pick("Back to port", "返回港口"), true, 143.);
            } else {
                option(self.pick("Retry route", "重试本关"), game.menu == 0, 93.);
                option(self.pick("Back to port", "返回港口"), game.menu == 1, 143.);
            }
        }
    }
    unsafe fn pause(&self, game: &Game) {
        let mid = self.height / 2.;
        let left = self.width / 2. - 126.;
        self.panel(0., 0., self.width, self.height, INK, 184);
        self.stripe(left - 36., mid - 179., 326., 363., INK, 239);
        self.big(
            self.pick("PAUSED", "暂停派送"),
            left + 23.,
            mid - 138.,
            37.,
            220.,
            PAPER,
        );
        for (index, (en, zh, on)) in [
            ("Resume", "继续", None),
            ("Music", "音乐", Some(game.prefs.music)),
            ("SFX", "音效", Some(game.prefs.sound)),
            ("Shake & rumble", "震动反馈", Some(game.prefs.motion)),
            ("Back to port", "返回港口", None),
        ]
        .iter()
        .enumerate()
        {
            let mut title = self.pick(en, zh).to_string();
            if let Some(yes) = on {
                title.push_str(if *yes {
                    self.pick("    ON", "    开")
                } else {
                    self.pick("    OFF", "    关")
                });
            }
            self.option(
                &title,
                index as i32 == game.menu,
                left + 19. - index as f32 * 9.,
                mid - 82. + index as f32 * 45.,
                249.,
            );
        }
        self.label(
            self.pick("A   Select       B   Resume", "A   选择       B   继续"),
            left - 4.,
            mid + 150.,
            17.,
            215.,
            AQUA,
        );
    }
    unsafe fn hud(&self, game: &Game, scene: &Painter) {
        let (width, height) = (self.width, self.height);
        let view = vec2(width, height);
        let center = view * 0.5;
        let clock = game.clock;
        let player = game.player;
        let project = |pos| scene.project(pos).map(|screen| screen * view);
        if game.hurt > 0. {
            let alpha = (game.hurt * 300.) as u8;
            let border = height * 0.23 * self.scale;
            rl::DrawRectangleGradientV(
                0,
                0,
                (width * self.scale) as i32,
                border as i32,
                color(CORAL, alpha),
                color(CORAL, 0),
            );
            rl::DrawRectangleGradientV(
                0,
                (height * self.scale - border) as i32,
                (width * self.scale) as i32,
                border as i32,
                color(CORAL, 0),
                color(CORAL, alpha),
            );
            let incoming = forward(game.hurt_angle - game.yaw);
            self.dash(
                center + incoming * 74. - incoming.perp() * 18.,
                center + incoming * 74. + incoming.perp() * 18.,
                6.,
                CORAL,
                233,
            );
        }
        for orb in &game.orbs {
            if let Some(pos) = project(orb.pos) {
                if !visible(&game.walls, player, flat(orb.pos)) {
                    continue;
                }
                let tint = if orb.returned { AQUA } else { CORAL };
                let radius = (110. / player.distance(flat(orb.pos))).clamp(3., 69.);
                self.disk(pos, radius, tint, 70);
                if let Some(tail) = project(orb.pos - orb.dir * 0.066) {
                    self.dash(pos, tail, radius * 0.55, tint, 138);
                }
            }
        }
        for spark in &game.fx {
            if let (Some(pos), Some(end)) = (
                project(spark.pos),
                project(spark.pos - spark.velocity * 0.033),
            ) {
                self.dash(pos, end, (spark.life * 10.).clamp(1., 4.), spark.color, 245);
            }
        }
        let mut target = center;
        for (index, bot) in game.bots.iter().enumerate() {
            let head = bot.center() + glam::Vec3::Y * bot.size() * 0.95;
            if bot.kind == 3 {
                self.stripe(center.x - 131., 51., 262., 31., INK, 224);
                if game.ward > 0. {
                    self.center(
                        self.pick("SHIELD   /   RETURN WITH X", "护盾开启   /   X 反弹"),
                        63.,
                        16.,
                        220.,
                        AQUA,
                    );
                    self.panel(center.x - 121., 51., 242. * game.ward / 3.25, 2., AQUA, 250);
                } else {
                    self.center(self.pick("CROWN SQUID", "王冠乌贼"), 63., 16., 220., PAPER);
                }
                self.panel(center.x - 121., 74., 242., 5., 0x534155, 255);
                self.panel(
                    center.x - 121.,
                    74.,
                    242. * bot.hp as f32 / bot.max() as f32,
                    5.,
                    CORAL,
                    255,
                );
            }
            let main = game.focus == Some(index);
            if let Some(pos) = project(bot.center()).filter(|pos| pos.x > 5. && pos.x < width - 5.)
            {
                if !visible(&game.walls, player, bot.at) {
                    continue;
                }
                if bot.kind == 3 && game.ward > 0. {
                    let radius = (height * 2.3 / bot.at.distance(player).max(2.)).min(height * 0.9);
                    for part in 0..6 {
                        let start = part as f32 * 60. + (clock * 72.).rem_euclid(360.);
                        rl::DrawRing(
                            point(pos.x * self.scale, pos.y * self.scale),
                            radius * self.scale,
                            (radius + 3.) * self.scale,
                            start,
                            start + 52.,
                            7,
                            color(AQUA, 220),
                        );
                    }
                }
                if main {
                    target = pos;
                }
                if let Some(mark) = project(head) {
                    if bot.kind != 3 && (bot.hp < bot.max() || main || bot.charging()) {
                        self.panel(mark.x - 19., mark.y - 4., 38., 6., INK, 222);
                        self.panel(
                            mark.x - 18.,
                            mark.y - 3.,
                            36. * bot.hp as f32 / bot.max() as f32,
                            4.,
                            if bot.charging() { CORAL } else { GOLD },
                            255,
                        );
                    }
                    if bot.charging() {
                        self.big("!", mark.x - 5., mark.y - 16., 24., 14., CORAL);
                        self.disk(pos, 13. + 3. * (clock * 23.).sin(), CORAL, 76);
                    }
                }
            } else {
                let dir = forward(angle(bot.at - player) - game.yaw);
                let marker = center + dir * 123.;
                let tint = if bot.charging() { CORAL } else { GOLD };
                for side in [-1., 1.] {
                    self.dash(
                        marker,
                        marker - dir * 9. + dir.perp() * side * 6.,
                        5.,
                        INK,
                        172,
                    );
                    self.dash(
                        marker,
                        marker - dir * 9. + dir.perp() * side * 6.,
                        2.5,
                        tint,
                        255,
                    );
                }
            }
        }
        if game.muzzle > 0. {
            let muzzle = center + vec2(0.126, 0.113) * height;
            if let Some(hit) = project(game.impact) {
                self.dash(muzzle, hit, 7., AQUA, 93);
                self.dash(muzzle, hit, 2.5, PAPER, 225);
                self.disk(hit, 9., AQUA, 119);
                self.disk(hit, 4., PAPER, 252);
            }
            for index in 0..9 {
                let dir = forward(index as f32 * 0.698 + clock * 11.);
                self.dash(
                    muzzle + dir * 7.,
                    muzzle + dir * game.muzzle * (if index % 2 == 0 { 350. } else { 220. }),
                    5.,
                    AQUA,
                    179,
                );
            }
            self.disk(muzzle, 16., AQUA, 161);
            self.disk(muzzle, 10., PAPER, 243);
        }
        for number in &game.pop {
            if let Some(pos) = project(number.pos) {
                let text = number.amount.to_string();
                let size = if number.crit { 27. } else { 18. };
                self.big(&text, pos.x + 15., pos.y + 2., size, 50., INK);
                self.big(
                    &text,
                    pos.x + 15.,
                    pos.y,
                    size,
                    50.,
                    if number.crit { GOLD } else { PAPER },
                );
            }
        }
        if game.pulse > 0. {
            let radius = height * (0.55 - game.pulse) * 1.45;
            rl::DrawRing(
                point(center.x * self.scale, center.y * self.scale),
                radius * self.scale,
                (radius + 7.) * self.scale,
                0.,
                360.,
                36,
                color(AQUA, (game.pulse * 410.) as u8),
            );
        }
        if game.dash > 0. {
            for index in 0..16 {
                let direction = forward(index as f32 * std::f32::consts::FRAC_PI_8);
                self.dash(
                    center + direction * height * 0.375,
                    center + direction * height * 0.74,
                    3.,
                    AQUA,
                    132,
                );
            }
        }
        for index in 0..4 {
            let direction = forward(index as f32 * std::f32::consts::FRAC_PI_2);
            let radius = 6. + game.recoil * 4.;
            let inner = target + direction * radius;
            let outer = inner + direction * 7.;
            self.dash(inner, outer, 4., INK, 211);
            self.dash(
                inner,
                outer,
                2.,
                if game.focus.is_some() { GOLD } else { 0xffffff },
                255,
            );
            if game.hit > 0. {
                let arm = forward(index as f32 * std::f32::consts::FRAC_PI_2 + 0.785);
                self.dash(
                    target + arm * 11.,
                    target + arm * (16. + game.hit * 37.),
                    3.,
                    if game.critical { GOLD } else { PAPER },
                    255,
                );
            }
        }
        self.disk(center, 2., PAPER, 255);
        let label = [
            ("Sunlit Quay", "晴湾码头"),
            ("Mango Port", "芒果货港"),
            ("Star Reef", "星光礁"),
        ][game.stage];
        self.stripe(10., 11., 183., 33., INK, 225);
        self.stripe(10., 11., 39., 33., GOLD, 255);
        self.big(&format!("0{}", game.stage + 1), 17., 27., 19., 25., INK);
        self.label(self.pick(label.0, label.1), 55., 27., 19., 93., PAPER);
        self.big(
            &format!("{}/{}", game.wave + 1, ROUTES[game.stage].len()),
            150.,
            27.,
            15.,
            33.,
            AQUA,
        );
        self.stripe(width - 143., 11., 132., 33., INK, 227);
        self.big(
            &format!("{:06}", game.score),
            width - 129.,
            27.,
            23.,
            108.,
            PAPER,
        );
        if game.chain >= 2 {
            self.big(
                &format!("x{}  CHAIN", game.chain),
                width - 125.,
                60.,
                20.,
                108.,
                GOLD,
            );
        }
        let life = game.hp as f32 / game.max_hp as f32;
        self.stripe(11., height - 55., 201., 42., INK, 227);
        self.big(
            "+",
            24.,
            height - 35.,
            26.,
            20.,
            if life < 0.34 { CORAL } else { AQUA },
        );
        self.big(&game.hp.to_string(), 45., height - 35., 23., 48., PAPER);
        for tick in 0..10 {
            let tint = if tick as f32 >= life * 10. {
                0x315064
            } else if life < 0.34 {
                CORAL
            } else {
                AQUA
            };
            self.stripe(92. + tick as f32 * 10.4, height - 43., 11., 16., tint, 255);
        }
        self.stripe(width - 202., height - 56., 106., 43., INK, 222);
        self.stripe(width - 99., height - 56., 89., 43., INK, 222);
        let charged = game.energy >= 100.;
        self.label(
            if charged {
                self.pick("X   Pulse", "X   反弹")
            } else {
                self.pick("X   Tide", "X   潮汐")
            },
            width - 185.,
            height - 40.,
            18.,
            73.,
            if charged { GOLD } else { PAPER },
        );
        self.label(
            self.pick("B   Dash", "B   冲刺"),
            width - 87.,
            height - 40.,
            18.,
            65.,
            PAPER,
        );
        self.panel(width - 188., height - 28., 73., 5., 0x405764, 255);
        self.panel(
            width - 188.,
            height - 28.,
            game.energy * 0.73,
            5.,
            if charged { GOLD } else { AQUA },
            255,
        );
        self.panel(width - 88., height - 28., 63., 5., 0x405764, 255);
        self.panel(
            width - 88.,
            height - 28.,
            63. * (1. - game.dash_cd / if game.perks[3] { 0.63 } else { 1.14 }),
            5.,
            AQUA,
            255,
        );
        if game.toast > 0. {
            let tip = TIPS[game.message];
            let top = height - 111. + (0.15 - game.toast).max(0.) * 35.;
            let accent = if game.message == 6 { CORAL } else { GOLD };
            let line = self.pick(tip.0, tip.1);
            let width = (line.chars().count() as f32 * if self.chinese { 15.5 } else { 8.75 })
                .clamp(140., 268.);
            self.stripe(22., top, width + 92., 42., INK, 237);
            self.panel(15., top - 1., 44., 44., accent, 255);
            rl::DrawTexturePro(
                self.pip,
                rect(0., 0., self.pip.width as f32, self.pip.height as f32),
                rect(
                    17. * self.scale,
                    (top + 1.) * self.scale,
                    40. * self.scale,
                    40. * self.scale,
                ),
                point(0., 0.),
                0.,
                color(0xffffff, 255),
            );
            self.big("PIP", 69., top + 11., 14., 37., accent);
            for bar in 0..5 {
                let level = 2. + (clock * 13. + bar as f32).sin().abs() * 6.;
                self.panel(
                    102. + bar as f32 * 4.,
                    top + 11. - level * 0.5,
                    2.,
                    level,
                    AQUA,
                    230,
                );
            }
            self.label(line, 69., top + 29., 18., width, PAPER);
        }
    }
    pub unsafe fn paint(&mut self, game: &Game, scene: &Painter, width: f32, height: f32) {
        self.scale = (height / 480.).min(width / 640.);
        self.width = width / self.scale;
        self.height = height / self.scale;
        self.chinese = game.prefs.chinese;
        if game.screen != Screen::Home {
            scene.compose(width, height);
        }
        match game.screen {
            Screen::Home => self.home(game),
            Screen::Play => self.hud(game, scene),
            Screen::Pause => self.pause(game),
            _ => self.story(game),
        }
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            rl::UnloadFont(self.regular);
            rl::UnloadFont(self.hero);
            rl::UnloadTexture(self.cover);
            rl::UnloadTexture(self.pip);
        }
    }
}
