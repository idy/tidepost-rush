use crate::mesh::Geo;
use std::f32::consts::TAU;

type Point = [f32; 3];

const SEA: f32 = -0.62;
const INK: u32 = 0x25435e;
const MILK: u32 = 0xfff1ca;
const POPPY: u32 = 0xef4938;
const GOLD: u32 = 0xffbd39;
const LAGOON: u32 = 0x138b98;
const MIDNIGHT: u32 = 0x202653;
const AQUA: u32 = 0x57fff0;
const ORCHID: u32 = 0xff6198;

struct Palette {
    water: [u32; 3],
    foam: u32,
    cloud: [u32; 3],
    peaks: [u32; 2],
    rock: [u32; 2],
    leaves: [u32; 3],
    floor: [u32; 3],
    shade: [u32; 2],
    rail: u32,
    stripe: u32,
    blaze: u32,
}

const PORTS: [Palette; 3] = [
    Palette {
        water: [0x49e1c4, 0x22c7c6, 0x119ac0],
        foam: 0xd5fff2,
        cloud: [0xfff9df, 0xfff3d2, 0xaadeef],
        peaks: [0x659bbc, 0x458b92],
        rock: [0x527083, 0xa19080],
        leaves: [0x157c65, 0x4eb654, 0x9bd548],
        floor: [0xe7b97c, 0xeebf84, 0xe0ad74],
        shade: [0x96807c, 0x645970],
        rail: 0x325576,
        stripe: 0xfff5d6,
        blaze: 0x028e9d,
    },
    Palette {
        water: [0x43b6ad, 0x28899c, 0x2b6984],
        foam: 0xffda95,
        cloud: [0xffea9d, 0xffb571, 0xc57179],
        peaks: [0x976d91, 0x6f557c],
        rock: [0x504662, 0xa16461],
        leaves: [0x316663, 0x98a343, 0xdea940],
        floor: [0x8d8090, 0x897e8a, 0x94858c],
        shade: [0x5d5572, 0x413d63],
        rail: 0x373958,
        stripe: 0xffeabf,
        blaze: 0xffcb52,
    },
    Palette {
        water: [0x1c99ac, 0x155487, 0x243972],
        foam: 0x81fcea,
        cloud: [0xaf9fe3, 0x766bbc, 0x454584],
        peaks: [0x51498e, 0x393678],
        rock: [0x282955, 0x524781],
        leaves: [0x166378, 0x1c9c96, 0x30c6af],
        floor: [0x404b80, 0x394879, 0x424e86],
        shade: [0x282e59, 0x1a1e42],
        rail: MIDNIGHT,
        stripe: AQUA,
        blaze: 0xf5aeed,
    },
];

pub fn barriers(stage: usize) -> Vec<[f32; 4]> {
    match stage {
        0 => vec![
            [-5.4, -4.6, 1.56, 1.04],
            [5.9, -5.7, 1.32, 1.12],
            [-6.45, 3.1, 1.13, 1.45],
            [5.8, 3.8, 1.52, 1.02],
        ],
        1 => vec![
            [-6.4, -6.2, 1.98, 1.06],
            [4.6, -5.0, 1.06, 1.66],
            [-4.65, 0.7, 1.15, 1.3],
            [7.8, 1.25, 1.06, 1.72],
            [4.95, 6.9, 1.72, 0.97],
        ],
        _ => vec![
            [-4.4, -6.3, 1.08, 1.12],
            [4.4, -6.3, 1.08, 1.12],
            [-7.6, -0.2, 1.42, 0.96],
            [7.6, -0.2, 1.42, 0.96],
            [-5.1, 5.9, 1.26, 0.98],
            [5.1, 5.9, 1.26, 0.98],
        ],
    }
}

pub fn harbor(stage: usize) -> Geo {
    let mut geo = Geo::new();
    let colors = &PORTS[stage.min(2)];
    seascape(&mut geo, colors, stage);
    deck(&mut geo, colors, stage);
    for (index, bounds) in barriers(stage).into_iter().enumerate() {
        cover(&mut geo, colors, stage, index, bounds);
    }
    match stage {
        0 => post_quay(&mut geo, colors),
        1 => mango_freight(&mut geo, colors),
        _ => starlight(&mut geo, colors),
    }
    geo
}

#[derive(Clone, Copy)]
struct Wall {
    origin: Point,
    right: [f32; 2],
}

impl Wall {
    fn at(self, across: f32, up: f32, out: f32) -> Point {
        let [dx, dz] = self.right;
        [
            self.origin[0] + dx * across - dz * out,
            self.origin[1] + up,
            self.origin[2] + dz * across + dx * out,
        ]
    }

    fn panel(self, geo: &mut Geo, center: Point, size: [f32; 2], color: u32) {
        let [across, up, out] = center;
        let half = size[0] * 0.5;
        let rise = size[1] * 0.5;
        geo.quad(
            self.at(across - half, up - rise, out),
            self.at(across + half, up - rise, out),
            self.at(across + half, up + rise, out),
            self.at(across - half, up + rise, out),
            color,
        );
    }
}

fn tile(geo: &mut Geo, [cx, height, cz]: Point, [width, depth]: [f32; 2], color: u32) {
    let left = cx - width * 0.5;
    let right = cx + width * 0.5;
    let front = cz + depth * 0.5;
    let back = cz - depth * 0.5;
    geo.quad(
        [left, height, front],
        [right, height, front],
        [right, height, back],
        [left, height, back],
        color,
    );
}

fn polar(angle: f32, radius: f32, height: f32) -> Point {
    [angle.sin() * radius, height, -angle.cos() * radius]
}

fn seascape(geo: &mut Geo, colors: &Palette, stage: usize) {
    for segment in 0..32 {
        let coast = |step: i32, band: usize| {
            let angle = (step % 32) as f32 * TAU / 32.0;
            let radius = [
                0.0,
                17.5 + (angle * 7.0).sin() * 1.7,
                28.5 + (angle * 5.0).sin() * 2.9,
                78.0,
            ][band];
            polar(angle, radius, SEA)
        };
        geo.tri(
            [0.0, SEA, 0.0],
            coast(segment + 1, 1),
            coast(segment, 1),
            colors.water[0],
        );
        for (band, &tint) in colors.water.iter().enumerate().skip(1) {
            geo.quad(
                coast(segment, band),
                coast(segment + 1, band),
                coast(segment + 1, band + 1),
                coast(segment, band + 1),
                tint,
            );
        }
    }
    for index in 0..108 {
        let angle = index as f32 * 2.4;
        let distance = 13.7 + (index * 17 % 47) as f32 * 0.49;
        let length = 0.4 + (index % 7) as f32 * 0.28;
        let wave = Wall {
            origin: polar(angle, distance, SEA + 0.04),
            right: [angle.cos(), angle.sin()],
        };
        let glint = if index % 3 == 0 {
            colors.foam
        } else {
            colors.water[0]
        };
        geo.quad(
            wave.at(-length, 0.0, 0.0),
            wave.at(0.1, 0.0, 0.32),
            wave.at(length, 0.0, 0.0),
            wave.at(-0.2, 0.0, -0.22),
            glint,
        );
    }
    ridge(
        geo,
        43.0,
        colors.peaks[0],
        &[
            0., 7., 19., 5., 3., 15., 8., 0., 4., 13., 10., 18., 6., 0., 13., 4.,
        ],
    );
    ridge(
        geo,
        32.0,
        colors.peaks[1],
        &[
            -3., 2., 9., 3., -3., 6., 10., 5., 0., 3., -3., 5., 7., 2., 6., -1.,
        ],
    );
    let east_cloud = match stage {
        0 => (0.39, 5.8, 27., 4.1),
        1 => (0.42, 3.1, 26., 3.4),
        _ => (0.48, 4.6, 29., 3.9),
    };
    for (angle, height, width, rise) in [
        (-0.69, 9.9, 36., 9.4),
        east_cloud,
        (1.25, 9.9, 24., 6.1),
        (2.25, 6.1, 35., 7.5),
        (3.06, 12.1, 20., 4.0),
        (4.01, 7.4, 33., 8.3),
        (4.89, 11.2, 18., 3.6),
    ] {
        let bank = Wall {
            origin: polar(angle, 34.0, height),
            right: [angle.cos(), angle.sin()],
        };
        cloud(geo, bank, width, rise, colors.cloud);
    }
    if stage < 2 {
        for (angle, elevation) in [(-0.19, 8.1), (0.99, 6.3), (2.86, 9.7), (4.45, 6.2)] {
            for (offset, height, size) in [(0.0, 0.0, 1.0), (2.1, 1.12, 0.75), (3.5, 0.57, 0.61)] {
                let bird = Wall {
                    origin: polar(angle, 21.0, elevation),
                    right: [angle.cos(), angle.sin()],
                };
                for sign in [-1.0, 1.0] {
                    let wing = |along: f32, up: f32| {
                        bird.at(offset + sign * along * size, height + up * size, 0.0)
                    };
                    let hinge = wing(0.0, 0.0);
                    let bend = wing(0.48, 0.39);
                    let underside = wing(0.49, 0.23);
                    let tip = wing(1.03, 0.27);
                    let color = if stage == 0 { 0xfffdf3 } else { colors.rail };
                    if sign > 0.0 {
                        geo.tri(hinge, underside, bend, color);
                        geo.tri(underside, tip, bend, color);
                    } else {
                        geo.tri(hinge, bend, underside, color);
                        geo.tri(underside, bend, tip, color);
                    }
                }
            }
        }
    }
}

fn ridge(geo: &mut Geo, distance: f32, color: u32, peaks: &[f32; 16]) {
    let slope = |index: usize| {
        let step = index % 64;
        let angle = step as f32 * TAU / 64.0;
        let part = (step % 4) as f32 / 4.0;
        let height = peaks[step / 4] * (1.0 - part) + peaks[(step / 4 + 1) % 16] * part;
        let height = (height + (angle * 27.0 + distance).sin() * 1.65).max(SEA - 0.3);
        let radius = distance + (angle * 11.0).sin() * 2.7;
        [
            polar(angle, radius - 4.5, SEA - 0.6),
            polar(angle + 0.019, radius - 2.6, height * 0.56),
            polar(angle, radius, height),
        ]
    };
    for index in 0..64 {
        let left = slope(index);
        let right = slope(index + 1);
        for layer in 0..2 {
            geo.tri(left[layer], right[layer], left[layer + 1], color);
            geo.tri(left[layer + 1], right[layer], right[layer + 1], color);
        }
    }
}

fn cloud(geo: &mut Geo, base: Wall, width: f32, height: f32, palette: [u32; 3]) {
    let profile = [
        (-0.55, 0.0),
        (-0.32, 0.12),
        (-0.27, 0.36),
        (-0.19, 0.41),
        (-0.15, 0.77),
        (-0.08, 1.0),
        (0.03, 0.97),
        (0.09, 0.73),
        (0.11, 0.48),
        (0.16, 0.57),
        (0.23, 0.54),
        (0.29, 0.23),
        (0.37, 0.21),
        (0.41, 0.1),
        (0.63, 0.0),
    ];
    let lobe = |(fraction, rise): (f32, f32)| {
        let offset = fraction * width;
        let size = rise * height;
        [
            base.at(offset, 0.0, 0.0),
            base.at(offset, size * 0.21, size * 0.51),
            base.at(offset, size * 0.81, size * 0.31),
            base.at(offset, size, 0.0),
        ]
    };
    for pair in profile.windows(2) {
        let left = lobe(pair[0]);
        let right = lobe(pair[1]);
        for level in 0..3 {
            let color = palette[2 - level];
            if pair[0].1 > 0.0 {
                geo.tri(left[level], right[level], left[level + 1], color);
            }
            if pair[1].1 > 0.0 {
                geo.tri(left[level + 1], right[level], right[level + 1], color);
            }
        }
    }
    for (offset, lift) in [(-0.3, -0.13), (0.44, 0.31)] {
        let tail =
            |along: f32, up: f32| base.at((along + offset) * width, (lift + up) * height, 0.4);
        geo.quad(
            tail(-0.24, 0.0),
            tail(-0.04, -0.043),
            tail(0.21, 0.0),
            tail(0.06, 0.057),
            palette[1],
        );
    }
}

fn isle(geo: &mut Geo, colors: &Palette, [cx, top, cz]: Point, radius: [f32; 2]) {
    let point = |index: usize| {
        let angle = (index % 9) as f32 * TAU / 9.0;
        let rim = 1.0 + (angle * 4.0 + cx).sin() * 0.09;
        let level = |scale: f32, height: f32| {
            [
                cx + angle.cos() * radius[0] * scale * rim,
                height,
                cz + angle.sin() * radius[1] * scale * rim,
            ]
        };
        [
            level(1.18, SEA - 0.33),
            level(1.01, top * 0.58 - 0.21),
            level(0.98, top - 0.32),
            level(0.82, top),
        ]
    };
    for index in 0..9 {
        let start = point(index);
        let end = point(index + 1);
        for (level, tint) in [colors.rock[0], colors.rock[1], colors.leaves[1]]
            .into_iter()
            .enumerate()
        {
            geo.quad(
                start[level],
                start[level + 1],
                end[level + 1],
                end[level],
                tint,
            );
        }
        geo.tri([cx, top, cz], end[3], start[3], colors.leaves[2]);
    }
}

fn grass(geo: &mut Geo, pos: Point, size: f32, colors: [u32; 3]) {
    let angle = pos[0].atan2(-pos[2]);
    let base = Wall {
        origin: pos,
        right: [angle.cos(), angle.sin()],
    };
    for index in 0..9 {
        let offset = (index as f32 - 4.0) * size * 0.19;
        let breeze = (pos[0] + index as f32 * 2.25).sin();
        let rise = size * (0.73 + breeze * 0.28 + (index % 2) as f32 * 0.12);
        let out = index as f32 * 0.048;
        geo.tri(
            base.at(offset - 0.26 * size, -0.16, out),
            base.at(offset + 0.26 * size, -0.16, out),
            base.at(
                offset * 1.37 + size * (0.29 + breeze * 0.23),
                rise,
                out - 0.17,
            ),
            colors[index * 2 % 3],
        );
    }
}

fn palm(geo: &mut Geo, colors: &Palette, [cx, base, cz]: Point, size: f32, lean: f32) {
    let stem =
        |height: f32, offset: f32| [cx + offset * lean, base + height * size, cz + offset * 0.28];
    geo.tube(
        stem(-0.04, 0.0),
        stem(0.53, 0.33),
        size * 0.057,
        size * 0.036,
        5,
        0x864934,
    );
    geo.tube(
        stem(0.51, 0.31),
        stem(1.0, 1.0),
        size * 0.037,
        size * 0.026,
        5,
        0xbd7441,
    );
    let crown = stem(1.0, 1.0);
    for index in 0..9 {
        let angle = index as f32 * 2.4 + cx;
        let leaf = Wall {
            origin: crown,
            right: [angle.cos(), angle.sin()],
        };
        let rise = (index % 3) as f32 * 0.07;
        let tip = leaf.at((0.58 - rise) * size, (rise * 2.35 - 0.28) * size, 0.0);
        let rib = leaf.at(0.28 * size, (0.09 + rise) * size, 0.0);
        for sign in [-1.0, 1.0] {
            let lobe = leaf.at(0.24 * size, (0.025 + rise) * size, sign * 0.119 * size);
            let tint = colors.leaves[if sign > 0.0 { 1 } else { index % 3 }];
            geo.tri(crown, rib, lobe, tint);
            geo.tri(crown, lobe, rib, tint);
            geo.tri(lobe, rib, tip, tint);
            geo.tri(lobe, tip, rib, tint);
        }
    }
    grass(geo, [cx, base, cz], size * 0.25, colors.leaves);
}

fn hedges(geo: &mut Geo, colors: &Palette, [cx, base, cz]: Point) {
    let angle = cx.atan2(-cz);
    let bed = Wall {
        origin: [cx, base, cz],
        right: [angle.cos(), angle.sin()],
    };
    for (offset, lift, radius, tint) in [
        (-0.86, 0.26, 0.76, 0),
        (0.06, 0.49, 0.97, 1),
        (0.88, 0.24, 0.68, 2),
    ] {
        geo.ell(
            bed.at(offset, lift, 0.0),
            [radius, radius * 0.9, radius],
            6,
            3,
            colors.leaves[tint],
        );
    }
    for (across, up, color) in [
        (-0.87, 0.56, POPPY),
        (-0.22, 0.94, GOLD),
        (0.56, 0.67, MILK),
    ] {
        geo.ell(bed.at(across, up, 0.79), [0.21; 3], 4, 2, color);
    }
}

fn envelope(geo: &mut Geo, pos: impl Fn(f32, f32, f32) -> Point, fold: u32, seal: u32) {
    let bl = pos(-1.0, -0.62, 0.0);
    let br = pos(1.0, -0.62, 0.0);
    let tr = pos(1.0, 0.62, 0.0);
    let tl = pos(-1.0, 0.62, 0.0);
    geo.quad(bl, br, tr, tl, MILK);
    geo.tri(
        pos(-1.0, 0.56, 0.012),
        pos(0.0, -0.26, 0.012),
        pos(1.0, 0.56, 0.012),
        fold,
    );
    geo.tri(
        pos(-1.0, 0.62, 0.023),
        pos(0.0, -0.05, 0.023),
        pos(1.0, 0.62, 0.023),
        0xfffdf0,
    );
    geo.quad(
        pos(-0.16, -0.08, 0.033),
        pos(0.0, -0.24, 0.033),
        pos(0.16, -0.08, 0.033),
        pos(0.0, 0.08, 0.033),
        seal,
    );
}

fn lanes(geo: &mut Geo, colors: &Palette) {
    for sign in [-1.0, 1.0] {
        tile(geo, [2.53 * sign, 0.009, 0.0], [0.17, 22.6], colors.stripe);
        for tick in -5..=5 {
            tile(
                geo,
                [2.27 * sign, 0.01, tick as f32 * 2.0],
                [0.21, 1.12],
                colors.blaze,
            );
        }
        for end in [-1.0, 1.0] {
            tile(
                geo,
                [6.78 * sign, 0.009, end * 11.21],
                [8.33, 0.18],
                colors.stripe,
            );
            tile(
                geo,
                [10.85 * sign, 0.009, end * 9.94],
                [0.19, 2.36],
                colors.stripe,
            );
            for offset in [3.75, 4.94, 8.2, 9.39] {
                let base = end * offset;
                let [left, right] = if end * sign > 0.0 {
                    [0.0, 1.33]
                } else {
                    [1.33, 0.0]
                };
                let point = |along: f32, lift: f32| {
                    [along * sign, 0.009, base + (along * 0.57 + lift) * end]
                };
                geo.quad(
                    point(left, 0.5),
                    point(right, 0.5),
                    point(right, 0.0),
                    point(left, 0.0),
                    if offset == 3.75 || offset == 8.2 {
                        colors.blaze
                    } else {
                        colors.stripe
                    },
                );
            }
        }
    }
    for segment in 0..24 {
        let on_circle = |index: i32, radius: f32| {
            let angle = index as f32 * TAU / 24.0;
            [radius * angle.cos(), 0.005, -radius * 1.28 * angle.sin()]
        };
        geo.quad(
            on_circle(segment, 1.68),
            on_circle(segment, 1.9),
            on_circle(segment + 1, 1.9),
            on_circle(segment + 1, 1.68),
            colors.stripe,
        );
        geo.tri(
            [0.0, 0.005, 0.0],
            on_circle(segment, 1.68),
            on_circle(segment + 1, 1.68),
            colors.rail,
        );
    }
    envelope(
        geo,
        |across, up, lift| [across * 1.13, 0.008 + lift * 0.26, -up * 1.68],
        colors.rail,
        POPPY,
    );
}

fn deck(geo: &mut Geo, colors: &Palette, stage: usize) {
    geo.box3([0.0, -0.71, 0.0], [24.0, 1.39, 24.0], colors.shade[0]);
    let (rows, columns) = match stage {
        0 => (32, 4),
        1 => (6, 6),
        _ => (10, 8),
    };
    let width = 24.0 / columns as f32;
    let depth = 24.0 / rows as f32;
    for row in 0..rows {
        let center = (row as f32 + 0.5) * depth - 12.0;
        let shift = if stage == 1 {
            0.0
        } else {
            (row * 7 % 4) as f32 * 0.25
        };
        for col in 0..=columns {
            let start = (col as f32 - shift) * width - 12.0;
            let left = start.max(-12.0);
            let right = (start + width).min(12.0);
            if right > left {
                let color = colors.floor[(row * 11 + col * 5 + row * col) % 3];
                tile(
                    geo,
                    [(left + right) * 0.5, 0.0, center],
                    [right - left - 0.035, depth - 0.035],
                    color,
                );
            }
        }
    }
    lanes(geo, colors);
    for sign in [-1.0, 1.0] {
        if stage == 1 {
            tile(geo, [sign * 10.85, 0.006, 0.0], [0.93, 16.8], colors.rail);
            for index in -9..=9 {
                let center = index as f32 * 0.86;
                let point = |across: f32, along: f32| {
                    [
                        sign * 10.85 + across,
                        0.013,
                        center + along + across * sign * 0.7,
                    ]
                };
                geo.quad(
                    point(-0.42, 0.21),
                    point(0.42, 0.21),
                    point(0.42, -0.21),
                    point(-0.42, -0.21),
                    colors.blaze,
                );
            }
        }
        for across in [false, true] {
            let axis = |along: f32, height: f32, outward: f32| {
                if across {
                    [along, height, outward]
                } else {
                    [outward, height, along]
                }
            };
            let length = if across { 24.96 } else { 24.0 };
            geo.box3(
                axis(0.0, -0.42, sign * 12.24),
                axis(length, 1.16, 0.48),
                colors.rail,
            );
            for slot in -5..=5 {
                let stripe = if slot % 2 == 0 {
                    colors.stripe
                } else {
                    colors.blaze
                };
                let center = slot as f32 * 2.18;
                tile(
                    geo,
                    axis(center, 0.173, sign * 12.23),
                    if across { [1.83, 0.33] } else { [0.33, 1.83] },
                    stripe,
                );
            }
            for along in [-9.3, -3.1, 3.1, 9.3] {
                let base = if stage == 0 { 0x925842 } else { colors.rail };
                geo.box3(axis(along, -0.2, sign * 12.57), [0.5, 1.63, 0.5], base);
                geo.box3(
                    axis(along, 0.68, sign * 12.57),
                    [0.58, 0.14, 0.58],
                    colors.stripe,
                );
            }
        }
    }
}

fn cover(
    geo: &mut Geo,
    colors: &Palette,
    stage: usize,
    index: usize,
    [cx, cz, half_x, half_z]: [f32; 4],
) {
    let (body, trim, height) = match stage {
        0 => ([LAGOON, POPPY, 0xe99131, LAGOON][index], MILK, 2.05),
        1 => (
            [0xff8152, 0x25879a, 0xefa433, 0xc34445, 0x497fb4][index],
            colors.rail,
            2.25,
        ),
        _ => (
            0x39407a,
            if index.is_multiple_of(3) {
                ORCHID
            } else {
                AQUA
            },
            2.15,
        ),
    };
    let width = half_x * 2.0;
    let depth = half_z * 2.0;
    let shadow = |side: f32, end: f32, offset: f32| {
        [
            cx + half_x * side + 0.96 * offset,
            0.015,
            cz + half_z * end - 0.69 * offset,
        ]
    };
    geo.quad(
        shadow(-1.0, 1.0, 1.0),
        shadow(1.0, 1.0, 1.0),
        shadow(1.0, -1.0, 1.0),
        shadow(-1.0, -1.0, 1.0),
        colors.shade[0],
    );
    geo.tri(
        shadow(-1.0, -1.0, 0.0),
        shadow(-1.0, 1.0, 1.0),
        shadow(-1.0, -1.0, 1.0),
        colors.shade[0],
    );
    geo.tri(
        shadow(-1.0, 1.0, 1.0),
        shadow(1.0, 1.0, 0.0),
        shadow(1.0, 1.0, 1.0),
        colors.shade[0],
    );
    tile(
        geo,
        [cx, 0.021, cz],
        [width + 0.31, depth + 0.31],
        colors.shade[1],
    );
    geo.box3(
        [cx, height * 0.5, cz],
        [width - 0.08, height - 0.17, depth - 0.08],
        body,
    );
    geo.box3([cx, 0.11, cz], [width, 0.24, depth], colors.rail);
    geo.box3(
        [cx, height - 0.105, cz],
        [width, 0.21, depth],
        if stage == 0 { trim } else { colors.rail },
    );
    for sign in [-1.0, 1.0] {
        let front = Wall {
            origin: [cx, height * 0.5, cz + sign * (half_z - 0.04)],
            right: [sign, 0.0],
        };
        let side = Wall {
            origin: [cx - sign * (half_x - 0.04), height * 0.5, cz],
            right: [0.0, sign],
        };
        for (face, span) in [(front, width), (side, depth)] {
            for edge in [-1.0, 1.0] {
                face.panel(
                    geo,
                    [edge * (span * 0.5 - 0.23), 0.0, 0.012],
                    [0.18, height - 0.42],
                    trim,
                );
            }
            match stage {
                0 => {
                    face.panel(geo, [0.0, 0.0, 0.011], [span - 0.74, 0.16], INK);
                    envelope(
                        geo,
                        |across, up, lift| face.at(across * 0.58, up * 0.58, 0.022 + lift * 0.4),
                        INK,
                        POPPY,
                    );
                    for corner in [-1.0, 1.0] {
                        face.panel(
                            geo,
                            [corner * (span * 0.5 - 0.23), -0.41, 0.025],
                            [0.27, 0.24],
                            GOLD,
                        );
                    }
                }
                1 => {
                    for rib in -2..=2 {
                        face.panel(
                            geo,
                            [rib as f32 * (span - 1.0) / 4.0, 0.0, 0.01],
                            [0.105, 1.47],
                            colors.shade[0],
                        );
                    }
                    face.panel(geo, [0.0, 0.17, 0.02], [0.92, 0.68], trim);
                    envelope(
                        geo,
                        |across, up, lift| {
                            face.at(across * 0.36, 0.17 + up * 0.36, 0.03 + lift * 0.35)
                        },
                        INK,
                        POPPY,
                    );
                }
                _ => {
                    face.panel(geo, [0.0, 0.76, 0.013], [span - 0.55, 0.13], trim);
                    for (radius, lift, color) in [
                        (0.66, 0.01, MIDNIGHT),
                        (0.51, 0.021, trim),
                        (0.27, 0.032, MILK),
                    ] {
                        geo.quad(
                            face.at(-radius, 0.0, lift),
                            face.at(0.0, -radius, lift),
                            face.at(radius, 0.0, lift),
                            face.at(0.0, radius, lift),
                            color,
                        );
                    }
                }
            }
        }
    }
}

fn pennant(geo: &mut Geo, [cx, height, cz]: Point, size: f32, color: u32) {
    let cloth =
        |along: f32, up: f32, out: f32| [cx + along * size, height + up * size, cz + out * size];
    let root = cloth(0.0, -0.38, 0.0);
    let tip = cloth(0.0, 0.0, 0.0);
    let low = cloth(0.54, -0.31, 0.14);
    let high = cloth(0.54, 0.09, 0.14);
    geo.quad(root, low, high, tip, color);
    geo.quad(tip, high, low, root, color);
    let ends = [
        low,
        cloth(1.0, -0.42, 0.0),
        cloth(0.78, -0.16, 0.05),
        cloth(1.0, 0.0, 0.0),
        high,
    ];
    for edge in [0, 2] {
        geo.tri(ends[edge], ends[edge + 1], ends[edge + 2], color);
        geo.tri(ends[edge + 2], ends[edge + 1], ends[edge], color);
    }
    geo.tri(low, ends[2], high, color);
    geo.tri(high, ends[2], low, color);
}

fn lighthouse(geo: &mut Geo, [cx, base, cz]: Point) {
    let center = |height: f32| [cx, base + height, cz];
    let mut ring = |bottom, top, foot, head, color| {
        geo.tube(center(bottom), center(top), foot, head, 12, color);
    };
    ring(-0.25, 0.6, 2.46, 2.37, INK);
    for index in 0..5 {
        let from = index as f32;
        let height = 0.56 + from * 1.84;
        let radius = 2.21 - from * 0.19;
        ring(
            height,
            height + 1.84,
            radius,
            radius - 0.19,
            if index % 2 == 0 { MILK } else { POPPY },
        );
    }
    ring(9.72, 10.23, 1.27, 2.1, POPPY);
    ring(10.19, 10.47, 2.14, 2.14, INK);
    ring(10.42, 10.64, 1.45, 1.36, GOLD);
    ring(10.6, 12.17, 1.18, 1.18, 0xffdf74);
    ring(12.1, 12.33, 1.53, 1.53, INK);
    ring(12.29, 13.56, 1.55, 0.19, POPPY);
    geo.tube(center(13.35), center(15.22), 0.1, 0.085, 5, INK);
    pennant(geo, center(15.14), 2.1, POPPY);
    for index in 0..8 {
        let angle = index as f32 * TAU / 8.0;
        let offset = |radius: f32, height: f32| {
            [
                cx + radius * angle.sin(),
                base + height,
                cz + radius * angle.cos(),
            ]
        };
        geo.box3(offset(1.16, 11.38), [0.16, 1.59, 0.16], INK);
        geo.box3(offset(1.92, 10.88), [0.13, 0.87, 0.13], MILK);
        let mid = angle + TAU / 16.0;
        geo.block(
            [cx + 1.78 * mid.sin(), base + 11.28, cz + 1.78 * mid.cos()],
            [1.55, 0.15, 0.17],
            [0.0, mid, 0.0],
            POPPY,
        );
    }
    for (height, radius) in [(1.54, 2.26), (5.14, 1.89), (8.83, 1.51)] {
        for angle in [0.32_f32, 1.89, -1.25, 3.46] {
            let wall = Wall {
                origin: center(height),
                right: [angle.cos(), -angle.sin()],
            };
            wall.panel(geo, [0.0, 0.0, radius], [0.61, 1.01], INK);
            wall.panel(geo, [0.0, -0.49, radius + 0.03], [0.83, 0.17], GOLD);
        }
    }
}

fn awning(geo: &mut Geo, wall: Wall, width: f32, height: f32, color: u32) {
    for index in 0..7 {
        let left = (index as f32 / 7.0 - 0.5) * width;
        let right = left + width / 7.0;
        let tint = if index % 2 == 0 { color } else { MILK };
        geo.quad(
            wall.at(left, height, 0.97),
            wall.at(right, height, 0.97),
            wall.at(right, height + 0.48, 0.0),
            wall.at(left, height + 0.48, 0.0),
            tint,
        );
        wall.panel(
            geo,
            [(left + right) * 0.5, height - 0.125, 0.97],
            [width / 7.0, 0.25],
            tint,
        );
    }
}

fn house(
    geo: &mut Geo,
    [cx, base, cz]: Point,
    [width, height, depth]: Point,
    [stucco, roof, shop]: [u32; 3],
) {
    let sign = if cz < 0.0 { 1.0 } else { -1.0 };
    let front = Wall {
        origin: [cx, base, cz + sign * depth * 0.5],
        right: [sign, 0.0],
    };
    let eave = base + height;
    let span = width * 0.56;
    let rise = width * 0.29;
    geo.box3(
        [cx, base + height * 0.5 - 0.12, cz],
        [width, height + 0.24, depth],
        stucco,
    );
    geo.box3(
        [cx, eave - 0.1, cz],
        [width + 0.14, 0.19, depth + 0.14],
        0x995042,
    );
    for side in [-1.0, 1.0] {
        let wall = Wall {
            origin: [cx - side * width * 0.5, base, cz],
            right: [0.0, side],
        };
        for offset in [-0.23, 0.23] {
            wall.panel(
                geo,
                [depth * offset, height - 1.22, 0.035],
                [0.77, 1.18],
                INK,
            );
        }
        let end = Wall {
            origin: [cx, eave, cz + side * (depth * 0.5 + 0.21)],
            right: [side, 0.0],
        };
        geo.tri(
            end.at(-span, 0.0, 0.0),
            end.at(span, 0.0, 0.0),
            end.at(0.0, rise, 0.0),
            stucco,
        );
        end.panel(geo, [0.0, rise * 0.39, 0.03], [0.61, 0.45], shop);
        let peak = |out| end.at(0.0, rise + 0.19, out);
        let edge = |out| end.at(span, 0.19, out);
        let back = -depth - 0.42;
        geo.quad(peak(0.0), edge(0.0), edge(back), peak(back), roof);
        geo.quad(
            end.at(span, 0.0, 0.0),
            end.at(span, 0.0, back),
            edge(back),
            edge(0.0),
            roof,
        );
        geo.quad(
            end.at(0.0, rise, 0.0),
            end.at(span, 0.0, 0.0),
            edge(0.0),
            peak(0.0),
            roof,
        );
        geo.quad(
            end.at(-span, 0.0, 0.0),
            end.at(0.0, rise, 0.0),
            peak(0.0),
            end.at(-span, 0.19, 0.0),
            roof,
        );
    }
    geo.box3(
        [cx + 0.29 * width, eave + rise * 0.72, cz - 0.52],
        [0.59, 1.54, 0.58],
        stucco,
    );
    geo.box3(
        [cx + 0.29 * width, eave + rise * 0.72 + 0.81, cz - 0.52],
        [0.76, 0.21, 0.73],
        roof,
    );
    if height > 4.0 {
        for side in [-1.0, 1.0] {
            let across = side * width * 0.24;
            front.panel(geo, [across, height - 1.31, 0.04], [1.61, 1.42], shop);
            front.panel(geo, [across, height - 1.31, 0.08], [0.94, 1.42], INK);
            front.panel(geo, [across, height - 2.03, 0.13], [1.32, 0.19], MILK);
        }
    }
    front.panel(geo, [0.0, 1.08, 0.038], [width * 0.56, 2.16], INK);
    awning(geo, front, width * 0.81, 2.09, shop);
}

fn sailboat(geo: &mut Geo, origin: Point, size: f32, sail: u32) {
    let angle = origin[0].atan2(-origin[2]);
    let hull = Wall {
        origin,
        right: [angle.cos(), angle.sin()],
    };
    let point = |along: f32, up: f32, out: f32| hull.at(along * size, up * size, out * size);
    geo.tube(
        point(0.0, 0.31, 0.0),
        point(0.0, 5.94, 0.0),
        0.09 * size,
        0.05 * size,
        4,
        INK,
    );
    pennant(geo, point(0.0, 5.92, 0.0), 1.35 * size, sail);
    for sign in [-1.0, 1.0] {
        let port = point(-2.82 * sign, 0.91, 0.71 * sign);
        let starboard = point(2.82 * sign, 0.91, 0.71 * sign);
        geo.quad(
            point(-1.85 * sign, -0.18, 0.33 * sign),
            point(1.85 * sign, -0.18, 0.33 * sign),
            starboard,
            port,
            INK,
        );
        geo.quad(
            port,
            starboard,
            point(2.9 * sign, 1.09, 0.71 * sign),
            point(-2.9 * sign, 1.09, 0.71 * sign),
            MILK,
        );
        geo.quad(
            point(1.85 * sign, -0.18, 0.33 * sign),
            point(1.85 * sign, -0.18, -0.33 * sign),
            point(2.9 * sign, 1.09, -0.71 * sign),
            point(2.9 * sign, 1.09, 0.71 * sign),
            INK,
        );
        let tack = point(0.17 * sign, 1.38, 0.0);
        let clew = point(2.56 * sign, 1.38, 0.0);
        let head = point(0.17 * sign, if sign > 0.0 { 5.43 } else { 4.24 }, 0.0);
        let belly = point(0.81 * sign, 2.54, 0.49);
        for (start, end, tint) in [
            (tack, clew, sail),
            (clew, head, MILK),
            (head, tack, if sign < 0.0 { sail } else { MILK }),
        ] {
            geo.tri(start, end, belly, tint);
            geo.tri(end, start, belly, tint);
        }
    }
    geo.quad(
        point(-2.9, 1.09, 0.71),
        point(2.9, 1.09, 0.71),
        point(2.9, 1.09, -0.71),
        point(-2.9, 1.09, -0.71),
        0xdb8d52,
    );
}

fn post_quay(geo: &mut Geo, colors: &Palette) {
    isle(geo, colors, [-10.4, 1.27, -20.2], [6.3, 4.5]);
    lighthouse(geo, [-10.4, 1.27, -20.2]);
    isle(geo, colors, [15.4, 1.36, -21.7], [10.6, 8.1]);
    isle(geo, colors, [16.1, 4.95, -25.1], [8.3, 4.2]);
    isle(geo, colors, [-9.1, 1.16, 22.6], [11.7, 6.9]);
    isle(geo, colors, [-8.1, 3.89, 26.2], [7.4, 4.7]);
    let paints = [
        [0xffecc9, 0xe04a2d, LAGOON],
        [0xffc562, 0xb73326, POPPY],
        [0xfff2d9, 0x168895, 0x2a9b93],
        [0xfe9b70, 0xd14432, 0x337398],
    ];
    for (origin, size, paint) in [
        ([8.7, 1.36, -20.5], [4.0, 4.94, 3.7], 0),
        ([13.32, 1.36, -18.9], [4.75, 5.5, 4.1], 1),
        ([18.4, 1.36, -18.2], [5.05, 3.21, 4.3], 0),
        ([23.29, 1.36, -21.0], [3.44, 5.4, 3.9], 3),
        ([12.5, 4.95, -25.3], [4.58, 6.1, 4.1], 3),
        ([17.56, 4.95, -24.8], [4.87, 5.4, 5.0], 0),
        ([21.9, 4.95, -25.9], [3.5, 4.56, 3.6], 2),
        ([-4.0, 1.16, 21.0], [4.35, 4.51, 3.9], 1),
        ([-9.6, 1.16, 20.1], [5.63, 5.5, 4.02], 2),
        ([-15.0, 1.16, 21.4], [4.55, 3.53, 4.3], 0),
        ([-6.3, 3.89, 26.5], [4.5, 5.6, 3.8], 0),
        ([-11.4, 3.89, 26.5], [4.58, 6.72, 4.3], 3),
    ] {
        house(geo, origin, size, paints[paint]);
    }
    isle(geo, colors, [-20.7, 1.21, -4.6], [5.35, 8.3]);
    isle(geo, colors, [18.4, 1.04, 9.8], [4.25, 5.1]);
    for (origin, height, lean) in [
        ([-13.28, 1.27, -18.67], 6.6, -1.87),
        ([-7.33, 1.27, -18.6], 3.86, 0.8),
        ([13.3, 1.36, -15.68], 7.54, 1.68),
        ([19.18, 1.36, -15.62], 5.38, -0.65),
        ([-18.81, 1.21, -6.5], 7.88, 1.01),
        ([-19.31, 1.21, -2.7], 5.1, 1.67),
        ([-13.88, 1.16, 18.44], 6.72, -1.9),
        ([17.12, 1.04, 8.3], 5.85, -1.4),
        ([18.67, 1.04, 11.5], 4.92, 0.91),
    ] {
        palm(geo, colors, origin, height, lean);
    }
    for origin in [
        [-10.4, 1.27, -17.54],
        [11.6, 1.36, -16.6],
        [-8.6, 1.16, 18.45],
        [-18.19, 1.21, -4.23],
        [16.88, 1.04, 10.21],
    ] {
        for shift in [-1.67, 0.0, 1.71] {
            grass(
                geo,
                [origin[0] + shift, origin[1], origin[2]],
                0.94,
                colors.leaves,
            );
        }
    }
    for origin in [
        [-8.72, 1.27, -17.62],
        [8.59, 1.36, -18.17],
        [-17.62, 1.21, -4.04],
        [-11.46, 1.16, 18.31],
    ] {
        hedges(geo, colors, origin);
    }
    sailboat(geo, [0.9, SEA, -23.6], 1.06, POPPY);
    sailboat(geo, [23.4, SEA, -3.5], 1.34, GOLD);
    sailboat(geo, [-22.6, SEA, 9.9], 0.97, LAGOON);
    sailboat(geo, [8.4, SEA, 21.0], 1.29, POPPY);
    for sign in [-1.0, 1.0] {
        for side in [-1.0, 1.0] {
            let dock = [sign * 6.2, -0.14, side * 14.87];
            geo.box3(dock, [6.8, 0.25, 1.9], 0xbb7849);
            for end in [-1.0, 1.0] {
                geo.box3(
                    [dock[0] + end * 3.0, -0.56, dock[2]],
                    [0.38, 1.78, 0.38],
                    0x7c4635,
                );
            }
            let rope = |index: i32| {
                let dist = index as f32 * 0.5 - 1.0;
                [
                    sign * 6.2 + 3.1 * dist,
                    0.29 + 0.23 * dist * dist,
                    side * 12.57,
                ]
            };
            for index in 0..4 {
                geo.tube(rope(index), rope(index + 1), 0.069, 0.069, 4, 0xf8c874);
            }
        }
    }
}

fn freight(geo: &mut Geo, origin: Point, color: u32) {
    geo.box3(origin, [4.19, 1.86, 2.08], color);
    for sign in [-1.0, 1.0] {
        let end = Wall {
            origin,
            right: [0.0, sign],
        };
        end.panel(geo, [0.0, 0.0, 2.13], [0.13, 1.64], INK);
        for across in [-0.71, 0.71] {
            end.panel(geo, [across, 0.0, 2.13], [0.12, 1.62], INK);
            end.panel(geo, [across * 0.53, -0.18, 2.13], [0.36, 0.17], MILK);
        }
        let broadside = Wall {
            origin,
            right: [sign, 0.0],
        };
        for rib in [-1.85, -1.45, 1.45, 1.85] {
            broadside.panel(geo, [rib, 0.0, 1.08], [0.13, 1.61], INK);
        }
        broadside.panel(geo, [0.0, 0.0, 1.08], [2.12, 0.31], MILK);
        broadside.panel(geo, [0.0, 0.0, 1.11], [0.81, 0.7], INK);
    }
}

fn freighter(geo: &mut Geo) {
    let center = [-6.9, 0.0, -23.4];
    let outline = [
        [-12.1, 2.2],
        [-10.34, 3.15],
        [9.35, 3.15],
        [13.86, 0.0],
        [9.35, -3.15],
        [-10.34, -3.15],
        [-12.1, -2.2],
    ];
    for index in 0..outline.len() {
        let flank = |offset: usize, height: f32| {
            let [across, out] = outline[(index + offset) % outline.len()];
            let scale = 0.93 + 0.03 * height;
            [center[0] + across * scale, height, center[2] + out * scale]
        };
        for (bottom, top, tint) in [
            (-1.0, 0.42, POPPY),
            (0.42, 2.65, 0x243453),
            (2.65, 2.87, MILK),
            (2.87, 3.29, 0xff6939),
        ] {
            geo.quad(
                flank(0, bottom),
                flank(1, bottom),
                flank(1, top),
                flank(0, top),
                tint,
            );
        }
        geo.tri(
            [center[0], 3.29, center[2]],
            flank(0, 3.29),
            flank(1, 3.29),
            0x945660,
        );
    }
    let hull = Wall {
        origin: [-6.9, 1.79, -20.14],
        right: [1.0, 0.0],
    };
    for port in -6..=4 {
        hull.panel(geo, [port as f32 * 1.55, 0.0, 0.0], [0.53, 0.37], 0xffd37d);
    }
    envelope(
        geo,
        |across, up, lift| hull.at(8.21 + across, up, 0.04 + lift * 3.0),
        INK,
        POPPY,
    );
    let paints = [0xffab30, 0xd4523a, LAGOON, 0x3d71a0, 0xf27d32];
    for (column, rows) in [2, 3, 2, 1].into_iter().enumerate() {
        for row in 0..rows {
            let across = -10.87 + column as f32 * 4.26;
            freight(
                geo,
                [across, 4.23 + row as f32 * 1.91, -22.32],
                paints[(column + row * 2) % paints.len()],
            );
        }
    }
    geo.box3([-15.23, 5.96, -23.4], [3.84, 5.55, 4.87], MILK);
    geo.box3([-15.23, 8.7, -23.4], [4.54, 0.65, 5.25], POPPY);
    geo.box3([-15.23, 9.59, -23.4], [4.33, 1.21, 4.96], MILK);
    geo.box3([-15.23, 9.66, -23.4], [4.4, 0.72, 5.04], 0x214565);
    geo.box3([-15.23, 10.33, -23.4], [4.7, 0.41, 5.35], MILK);
    for along in -2..=2 {
        geo.box3(
            [-15.23 + along as f32 * 0.98, 9.69, -20.88],
            [0.13, 0.76, 0.12],
            MILK,
        );
    }
    for height in [5.35, 7.29] {
        for offset in [-1.15, 0.0, 1.15] {
            geo.box3([-15.23 + offset, height, -20.953], [0.65, 0.67, 0.13], INK);
        }
    }
    geo.box3([-16.4, 11.43, -24.46], [1.51, 2.02, 1.57], POPPY);
    geo.box3([-16.4, 12.52, -24.46], [1.55, 0.48, 1.63], INK);
    geo.box3([-14.1, 12.03, -22.61], [0.18, 3.16, 0.18], INK);
    geo.box3([-14.1, 12.14, -22.61], [1.72, 0.19, 0.24], MILK);
    pennant(geo, [-14.1, 13.57, -22.61], 1.73, POPPY);
}

fn crane(geo: &mut Geo, [cx, base, cz]: Point, direction: f32, size: f32, payload: u32) {
    let loc = |across: f32, up: f32, out: f32| {
        [
            cx + across * size * direction,
            base + up * size,
            cz + out * size * direction,
        ]
    };
    let beam = |geo: &mut Geo, [start, low]: [f32; 2], [end, high]: [f32; 2], out, width, color| {
        let length = (end - start).hypot(high - low);
        let angle = (high - low).atan2((end - start) * direction);
        geo.block(
            loc((start + end) * 0.5, (low + high) * 0.5, out),
            [length * size, width * size, width * 1.3 * size],
            [0.0, 0.0, angle],
            color,
        );
    };
    let strut = 0xffac25;
    let bright = 0xffdb62;
    for side in [-1.0, 1.0] {
        for out in [-1.1, 1.1] {
            beam(
                geo,
                [side * 2.5, -0.2],
                [side * 0.86, 9.87],
                out,
                0.71,
                strut,
            );
        }
        beam(geo, [0.0, 4.32], [side * 1.28, 8.76], 1.15, 0.32, bright);
        beam(
            geo,
            [side * 1.8, 10.34],
            [side * 0.37, 13.97],
            0.0,
            0.46,
            strut,
        );
    }
    for (height, span) in [(3.26, 5.06), (8.63, 3.48)] {
        geo.box3(
            loc(0.0, height, 0.0),
            [span * size, 0.65 * size, 3.26 * size],
            INK,
        );
    }
    geo.box3(loc(0.0, 4.26, 0.0), [size, size * 2.0, size * 2.68], strut);
    geo.box3(
        loc(0.0, 13.94, 0.0),
        [1.36 * size, 0.38 * size, 0.89 * size],
        POPPY,
    );
    geo.box3(
        loc(0.0, 14.34, 0.0),
        [0.38 * size, 0.48 * size, 0.38 * size],
        MILK,
    );
    beam(geo, [-12.37, 10.67], [-0.25, 13.9], 0.0, 0.14, INK);
    beam(geo, [0.25, 13.9], [4.8, 10.44], 0.0, 0.14, INK);
    for (height, color) in [(9.61, strut), (10.74, bright)] {
        geo.box3(
            loc(-4.25, height, 0.0),
            [19.1 * size, 0.36 * size, 1.36 * size],
            color,
        );
    }
    for index in 0..15 {
        let left = -13.64 + index as f32 * 1.25;
        let angle = if index % 2 == 0 { 0.53 } else { -0.53 };
        beam(
            geo,
            [left, 10.18 - angle],
            [left + 1.25, 10.18 + angle],
            0.46,
            0.21,
            strut,
        );
    }
    geo.box3(
        loc(4.24, 9.27, 0.0),
        [2.36 * size, 2.14 * size, 2.16 * size],
        POPPY,
    );
    geo.box3(
        loc(-1.42, 8.89, 0.0),
        [2.13 * size, 2.32 * size, 3.11 * size],
        bright,
    );
    geo.box3(
        loc(-1.42, 9.22, 0.0),
        [2.17 * size, 0.92 * size, 3.19 * size],
        INK,
    );
    geo.box3(
        loc(-10.57, 9.42, 0.0),
        [2.08 * size, 0.76 * size, 1.63 * size],
        POPPY,
    );
    for side in [-1.0, 1.0] {
        beam(
            geo,
            [-10.57 + side * 0.73, 9.18],
            [-10.57 + side * 1.52, 6.8],
            0.0,
            0.14,
            INK,
        );
    }
    geo.box3(loc(-10.57, 6.78, 0.0), [3.95, 0.36, 1.51], INK);
    let [across, up, out] = loc(-10.57, 6.78, 0.0);
    freight(geo, [across, up - 1.09, out], payload);
}

fn warehouse(geo: &mut Geo, wall: Wall, width: f32, height: f32, depth: f32, trim: u32) {
    let size = |span: f32, rise: f32, length: f32| {
        if wall.right[0] == 0.0 {
            [length, rise, span]
        } else {
            [span, rise, length]
        }
    };
    geo.box3(
        wall.at(0.0, height * 0.5, -depth * 0.5),
        size(width, height, depth),
        0xf4a356,
    );
    let half = width * 0.5 + 0.37;
    let peak = height + 2.03;
    let ridge = |across, out| wall.at(across, if across == 0.0 { peak } else { height }, out);
    geo.tri(
        ridge(-half, 0.46),
        ridge(half, 0.46),
        ridge(0.0, 0.46),
        trim,
    );
    geo.tri(
        ridge(half, -depth - 0.46),
        ridge(-half, -depth - 0.46),
        ridge(0.0, -depth - 0.46),
        trim,
    );
    for side in [-1.0, 1.0] {
        let start = if side < 0.0 { -half } else { 0.0 };
        let end = start + half;
        geo.quad(
            ridge(start, 0.46),
            ridge(end, 0.46),
            ridge(end, -depth - 0.46),
            ridge(start, -depth - 0.46),
            INK,
        );
        geo.box3(
            wall.at(
                0.0,
                height - 0.12,
                -depth * 0.5 + side * (depth * 0.5 + 0.24),
            ),
            size(half * 2.0, 0.27, 0.57),
            INK,
        );
        geo.box3(
            wall.at(side * width * 0.5, height * 0.5, -depth * 0.5),
            size(0.18, 0.87, depth - 0.55),
            0xffdf88,
        );
        wall.panel(
            geo,
            [side * (half - 0.72), height * 0.5, 0.06],
            [0.53, height],
            trim,
        );
        wall.panel(
            geo,
            [side * width * 0.21, height * 0.29, 0.06],
            [width * 0.36, height * 0.58],
            INK,
        );
        for row in 1..=4 {
            wall.panel(
                geo,
                [side * width * 0.21, row as f32 * height * 0.128, 0.092],
                [width * 0.34, 0.15],
                0x526284,
            );
        }
    }
    for pane in -3..=3 {
        wall.panel(
            geo,
            [pane as f32 * width * 0.105, height - 1.24, 0.05],
            [width * 0.086, 0.95],
            0xffdb78,
        );
    }
    envelope(
        geo,
        |across, up, lift| wall.at(across * 1.07, height + 0.81 + up * 1.07, 0.54 + lift * 3.0),
        INK,
        POPPY,
    );
}

fn mango_freight(geo: &mut Geo, colors: &Palette) {
    freighter(geo);
    for (origin, size) in [
        ([13.9, -0.37, -20.3], [11.0, 2.17, 7.6]),
        ([21.7, -0.4, -4.1], [11.24, 2.17, 21.52]),
        ([-22.1, -0.5, -3.5], [10.0, 2.17, 16.6]),
        ([1.6, -0.39, 22.4], [33.4, 2.17, 10.62]),
    ] {
        geo.box3(origin, size, colors.rail);
        geo.box3(
            [origin[0], origin[1] + 0.84, origin[2]],
            [size[0] + 0.13, 0.24, size[2] + 0.14],
            0xf08a3e,
        );
    }
    crane(geo, [14.08, 0.71, -19.3], 1.0, 1.02, POPPY);
    crane(geo, [-10.9, 0.68, 20.88], -1.0, 0.93, LAGOON);
    warehouse(
        geo,
        Wall {
            origin: [2.5, 0.68, 21.1],
            right: [-1.0, 0.0],
        },
        10.2,
        6.54,
        6.6,
        POPPY,
    );
    warehouse(
        geo,
        Wall {
            origin: [13.0, 0.68, 19.5],
            right: [-1.0, 0.0],
        },
        9.2,
        5.66,
        7.5,
        LAGOON,
    );
    warehouse(
        geo,
        Wall {
            origin: [17.2, 0.68, -8.28],
            right: [0.0, 1.0],
        },
        10.54,
        6.82,
        8.69,
        POPPY,
    );
    let paints = [0xff8136, LAGOON, 0xee4940, 0xffbe34, 0x587cc0];
    for (index, (origin, rows)) in [
        ([-19.85, 1.52, -9.33], 2),
        ([-20.34, 1.52, -6.83], 3),
        ([-19.8, 1.52, -4.31], 1),
        ([-24.61, 1.52, -3.81], 3),
        ([-20.1, 1.52, 1.3], 2),
        ([19.05, 1.62, -0.8], 2),
        ([19.76, 1.62, 1.58], 1),
        ([22.6, 1.62, 4.36], 3),
        ([16.35, 1.65, -19.73], 2),
        ([4.95, 1.64, 18.62], 2),
        ([-3.61, 1.64, 18.78], 1),
    ]
    .into_iter()
    .enumerate()
    {
        for row in 0..rows {
            let pos = [origin[0], origin[1] + row as f32 * 1.91, origin[2]];
            freight(geo, pos, paints[(index + row * 3) % paints.len()]);
        }
    }
    for (origin, height, lean) in [
        ([18.73, 1.48, -16.6], 6.68, -1.83),
        ([18.64, 1.08, 10.6], 6.11, -1.62),
        ([-19.4, 2.54, 11.1], 7.2, 1.95),
        ([-21.15, 1.36, -14.39], 5.73, 1.04),
    ] {
        isle(geo, colors, origin, [4.3, 4.06]);
        palm(geo, colors, origin, height, lean);
        grass(
            geo,
            [origin[0] - 1.68, origin[1], origin[2] + 0.64],
            1.3,
            colors.leaves,
        );
        grass(
            geo,
            [origin[0] + 1.54, origin[1], origin[2] + 0.44],
            1.17,
            colors.leaves,
        );
        hedges(
            geo,
            colors,
            [
                origin[0] - origin[0].signum() * 1.52,
                origin[1],
                origin[2] - 0.89,
            ],
        );
    }
}

fn lantern(geo: &mut Geo, [cx, height, cz]: Point, size: f32) {
    let center = |offset: f32| [cx, height + size * offset, cz];
    geo.ell(
        center(0.0),
        [0.53 * size, 0.82 * size, 0.53 * size],
        7,
        4,
        0xffab58,
    );
    for side in [-1.0, 1.0] {
        geo.box3(
            center(side * 0.62),
            [0.72 * size, 0.19 * size, 0.72 * size],
            0xaf2c63,
        );
    }
    geo.tube(
        center(-0.95),
        center(-0.69),
        0.14 * size,
        0.077 * size,
        4,
        ORCHID,
    );
}

fn shrine_gate(geo: &mut Geo, [cx, base, cz]: Point) {
    let vermilion = 0xff3e65;
    let trim = 0xffdd75;
    let face = Wall {
        origin: [cx, base, cz],
        right: [1.0, 0.0],
    };
    for side in [-1.0, 1.0] {
        let foot = |height| face.at(side * 4.81, height, 0.0);
        geo.tube(foot(0.82), foot(9.56), 0.67, 0.53, 9, vermilion);
        geo.box3(foot(0.24), [2.08, 0.57, 2.08], MIDNIGHT);
        geo.box3(foot(0.59), [1.91, 0.19, 1.91], AQUA);
        geo.tube(foot(0.66), foot(2.04), 0.89, 0.76, 9, 0x413467);
        geo.tube(foot(1.97), foot(2.24), 0.8, 0.8, 9, trim);
        geo.tube(foot(6.03), foot(6.22), 0.69, 0.69, 9, trim);
        geo.box3(foot(9.44), [1.83, 0.33, 1.86], vermilion);
        let upsweep = |geo: &mut Geo, height: f32, width: f32, depth: f32, color: u32| {
            geo.block(
                face.at(6.85 * side, height + 0.48, 0.0),
                [3.42, width, depth],
                [0.0, 0.0, side * 0.31],
                color,
            );
        };
        upsweep(geo, 9.85, 0.66, 1.71, vermilion);
        upsweep(geo, 10.24, 0.2, 2.04, AQUA);
        upsweep(geo, 10.62, 0.63, 2.29, MIDNIGHT);
        geo.box3(
            face.at(6.78 * side, 9.72, 0.0),
            [0.115, 1.24, 0.115],
            MIDNIGHT,
        );
        lantern(geo, face.at(6.78 * side, 8.39, 0.0), 1.15);
    }
    for (height, width, thickness, depth, color) in [
        (7.04, 13.04, 0.73, 0.92, vermilion),
        (7.46, 13.3, 0.21, 1.09, trim),
        (9.85, 10.83, 0.66, 1.71, vermilion),
        (10.24, 10.7, 0.2, 2.04, AQUA),
        (10.62, 10.73, 0.63, 2.29, MIDNIGHT),
    ] {
        geo.box3(face.at(0.0, height, 0.0), [width, thickness, depth], color);
    }
    geo.box3(face.at(0.0, 8.53, 0.0), [2.06, 2.43, 0.94], 0x8d305e);
    for (span, lift, color) in [(1.63, 0.5, trim), (1.32, 0.55, MIDNIGHT), (0.75, 0.6, AQUA)] {
        geo.quad(
            face.at(-span, 8.53, lift),
            face.at(0.0, 8.53 - span, lift),
            face.at(span, 8.53, lift),
            face.at(0.0, 8.53 + span, lift),
            color,
        );
    }
    let rope = |step: i32| {
        let across = step as f32 * 1.17;
        face.at(across, 5.01 + 0.061 * across * across, 0.0)
    };
    for step in -4..4 {
        geo.tube(rope(step), rope(step + 1), 0.085, 0.085, 4, trim);
        if step % 2 != 0 {
            let [across, height, out] = rope(step);
            geo.block(
                [across, height - 0.34, out],
                [0.31, 0.8, 0.19],
                [0.13, 0.0, -0.18],
                MILK,
            );
        }
    }
}

fn pagoda(geo: &mut Geo, [cx, base, cz]: Point, size: f32, stories: usize) {
    let center = |height: f32| [cx, base + height * size, cz];
    for level in 0..stories {
        let height = level as f32 * 2.37;
        let half = 3.24 - level as f32 * 0.43;
        let width = half * 1.26;
        geo.box3(
            center(height + 1.05),
            [width * size, 2.44 * size, width * size],
            0x882f68,
        );
        geo.box3(
            center(height + 1.1),
            [width * size + 0.08, 0.81 * size, width * size + 0.08],
            0xffc574,
        );
        for across in [-0.48, 0.48] {
            for out in [-0.48, 0.48] {
                geo.box3(
                    [
                        cx + width * size * across,
                        base + (height + 1.02) * size,
                        cz + width * size * out,
                    ],
                    [0.37 * size, 2.22 * size, 0.37 * size],
                    ORCHID,
                );
            }
        }
        for right in [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]] {
            let wall = Wall {
                origin: center(height + 1.88),
                right,
            };
            let gable = |offset: f32, lift: f32| {
                wall.at(
                    half * size * offset,
                    (lift + offset.abs() * 0.46) * size,
                    half * size,
                )
            };
            let peak = center(height + 3.41);
            for start in [-1.0, 0.0] {
                let end = start + 1.0;
                geo.tri(gable(start, 0.0), gable(end, 0.0), peak, MIDNIGHT);
                geo.tri(
                    gable(end, -0.19),
                    gable(start, -0.19),
                    center(height + 1.69),
                    0x382259,
                );
                geo.quad(
                    gable(start, -0.19),
                    gable(end, -0.19),
                    gable(end, 0.0),
                    gable(start, 0.0),
                    AQUA,
                );
            }
        }
    }
    let height = stories as f32 * 2.37 + 0.88;
    geo.tube(
        center(height),
        center(height + 1.5),
        0.21 * size,
        0.0,
        6,
        0xffde84,
    );
    geo.ell(center(height + 0.65), [0.34 * size; 3], 5, 2, ORCHID);
}

fn blossom(geo: &mut Geo, [cx, base, cz]: Point, size: f32, lean: f32) {
    let point = |out: f32, rise: f32| [cx + out * size * lean, base + rise * size, cz + out * 0.25];
    let fork = point(0.17, 0.58);
    geo.tube(
        point(0.0, -0.05),
        fork,
        0.122 * size,
        0.069 * size,
        5,
        MIDNIGHT,
    );
    for (across, up, width, tint) in [
        (-0.28, 0.86, 0.47, 0xd34395),
        (0.6, 1.04, 0.46, ORCHID),
        (0.21, 1.29, 0.6, 0xff99bd),
    ] {
        let crown = point(across, up);
        geo.tube(fork, crown, 0.057 * size, 0.037 * size, 4, MIDNIGHT);
        geo.ell(
            crown,
            [width * size, 0.245 * size, width * size],
            7,
            3,
            tint,
        );
    }
}

fn starlight(geo: &mut Geo, colors: &Palette) {
    for index in 0..104 {
        let angle = index as f32 * 2.4;
        let height = 7.6 + (index * 19 % 67) as f32 * 0.3;
        let star = Wall {
            origin: polar(angle, 30.0, height),
            right: [angle.cos(), angle.sin()],
        };
        let radius = if index % 4 == 0 { 0.31 } else { 0.13 };
        let color = if index % 3 == 0 { MILK } else { AQUA };
        geo.quad(
            star.at(-radius, 0.0, 0.0),
            star.at(0.0, -radius * 1.72, 0.0),
            star.at(radius, 0.0, 0.0),
            star.at(0.0, radius * 1.72, 0.0),
            color,
        );
    }
    for (origin, radius) in [
        ([-8.91, 1.14, -20.4], [4.49, 4.71]),
        ([0.71, 1.14, -20.4], [3.17, 4.82]),
        ([-18.8, 3.51, -23.1], [6.87, 6.24]),
        ([14.23, 1.52, -20.1], [6.83, 5.8]),
        ([23.4, 2.47, -10.52], [5.13, 6.48]),
        ([18.27, 1.67, 4.1], [4.05, 7.18]),
        ([-20.42, 1.58, -2.2], [5.04, 6.96]),
        ([-18.6, 3.78, 12.42], [4.44, 6.52]),
        ([-2.78, 2.37, 24.32], [9.1, 7.85]),
        ([12.3, 1.39, 19.8], [5.36, 4.88]),
    ] {
        isle(geo, colors, origin, radius);
        for offset in [-1.68, 0.0, 1.73] {
            let angle = origin[0].atan2(-origin[2]);
            let wall = Wall {
                origin,
                right: [angle.cos(), angle.sin()],
            };
            grass(geo, wall.at(offset, 0.0, 2.38), 1.13, colors.leaves);
        }
    }
    shrine_gate(geo, [-4.1, 1.14, -20.4]);
    pagoda(geo, [-18.8, 3.51, -23.1], 1.02, 3);
    pagoda(geo, [23.4, 2.47, -10.52], 0.93, 3);
    pagoda(geo, [-2.78, 2.37, 24.32], 1.23, 4);
    for (origin, size, lean) in [
        ([14.32, 1.52, -19.9], 4.33, 1.0),
        ([10.24, 1.52, -19.2], 2.56, -1.0),
        ([-15.21, 3.51, -21.4], 3.19, 1.0),
        ([18.27, 1.67, 4.1], 4.26, -1.0),
        ([-20.42, 1.58, -2.2], 4.95, 1.0),
        ([-18.6, 3.78, 12.42], 4.07, -1.0),
        ([-6.63, 2.37, 22.15], 3.57, -1.0),
        ([12.3, 1.39, 19.8], 4.48, 1.0),
    ] {
        blossom(geo, origin, size, lean);
    }
    for (angle, height, size) in [
        (0.26, 5.6, 0.68),
        (0.36, 3.58, 0.87),
        (1.29, 7.3, 1.34),
        (1.97, 4.02, 0.84),
        (2.28, 8.75, 0.79),
        (2.71, 5.63, 0.81),
        (3.76, 7.42, 1.1),
        (4.01, 4.31, 0.86),
        (5.04, 5.39, 1.06),
        (5.37, 8.01, 0.86),
    ] {
        lantern(geo, polar(angle, 17.8, height), size);
    }
}
