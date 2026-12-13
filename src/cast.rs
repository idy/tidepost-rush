use crate::mesh::Geo;
use std::f32::consts::TAU;

type Point = [f32; 3];
type Ring = (Point, f32, f32, u32);

const INK: u32 = 0x15223e;
const NAVY: u32 = 0x254266;
const STEEL: u32 = 0x527a96;
const MILK: u32 = 0xfff4d9;
const ICE: u32 = 0xc3e6ec;
const WHITE: u32 = 0xfffef8;
const MINT: u32 = 0x74fff0;
const SURF: u32 = 0x13d6ce;
const TEAL: u32 = 0x0796a6;
const DEEP: u32 = 0x09607b;
const RED: u32 = 0xe63242;
const CORAL: u32 = 0xff5837;
const ORANGE: u32 = 0xff8025;
const GOLD: u32 = 0xffb52e;
const LEMON: u32 = 0xfff737;
const GLOW: u32 = 0xffffb2;
const TOAST: u32 = 0xb96b3a;
const HONEY: u32 = 0xea9b55;
const COCOA: u32 = 0x763d32;
const CREAM: u32 = 0xffdfa4;
const SIDES: [f32; 2] = [-1., 1.];
const BEVEL: [[f32; 2]; 8] = [
    [1., 0.48],
    [0.73, 1.],
    [-0.73, 1.],
    [-1., 0.48],
    [-1., -0.48],
    [-0.73, -1.],
    [0.73, -1.],
    [1., -0.48],
];

fn oval<const N: usize>() -> [[f32; 2]; N] {
    std::array::from_fn(|index| {
        let angle = index as f32 * TAU / N as f32;
        [angle.cos(), angle.sin()]
    })
}

fn between(start: Point, end: Point, t: f32) -> Point {
    std::array::from_fn(|axis| start[axis] + (end[axis] - start[axis]) * t)
}

fn sweep<const N: usize>(geo: &mut Geo, rows: impl Iterator<Item = ([Point; N], u32)>, top: u32) {
    let mut prev = [[0.; 3]; N];
    for (index, (row, tint)) in rows.enumerate() {
        if index == 0 {
            for edge in 1..N - 1 {
                geo.tri(row[0], row[edge + 1], row[edge], tint);
            }
        } else {
            for edge in 0..N {
                let next = (edge + 1) % N;
                geo.quad(prev[edge], prev[next], row[next], row[edge], tint);
            }
        }
        prev = row;
    }
    for edge in 1..N - 1 {
        geo.tri(prev[0], prev[edge], prev[edge + 1], top);
    }
}

fn stack<const N: usize>(geo: &mut Geo, rings: &[Ring], top: u32) {
    let profile = oval::<N>();
    sweep(
        geo,
        rings.iter().map(|&([cx, cy, cz], width, depth, tint)| {
            (
                profile.map(|[across, along]| [cx + across * width, cy, cz - along * depth]),
                tint,
            )
        }),
        top,
    );
}

fn shell<const N: usize>(geo: &mut Geo, profile: [[f32; 2]; N], rings: &[Ring], front: u32) {
    sweep(
        geo,
        rings.iter().map(|&([cx, cy, cz], width, height, tint)| {
            (
                profile.map(|[across, up]| [cx + across * width, cy + up * height, cz]),
                tint,
            )
        }),
        front,
    );
}

fn curl<const N: usize>(geo: &mut Geo, path: &[(Point, f32, u32)], tip: u32) {
    let profile = oval::<N>();
    let rows = path
        .iter()
        .enumerate()
        .map(|(index, &([cx, cy, cz], radius, tint))| {
            let from = path[index.saturating_sub(1)].0;
            let to = path[(index + 1).min(path.len() - 1)].0;
            let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
            let span = delta[0].hypot(delta[1]);
            let length = span.hypot(delta[2]);
            let (along, up) = (delta[0] / span, delta[1] / span);
            let row = profile.map(|[edge, depth]| {
                let tilt = depth * delta[2] / length;
                [
                    cx - radius * (edge * up + tilt * along),
                    cy + radius * (edge * along - tilt * up),
                    cz + radius * depth * span / length,
                ]
            });
            (row, tint)
        });
    sweep(geo, rows, tip);
}

fn mark<const N: usize>(
    geo: &mut Geo,
    [cx, cy, cz]: Point,
    width: f32,
    height: f32,
    profile: [[f32; 2]; N],
    tint: u32,
) {
    let mut points = profile.map(|[across, up]| [cx + width * across, cy + height * up, cz]);
    if width * height < 0. {
        points.reverse();
    }
    for edge in 1..N - 1 {
        geo.tri(points[0], points[edge], points[edge + 1], tint);
    }
}

fn dot(geo: &mut Geo, at: Point, width: f32, height: f32, tint: u32) {
    mark(geo, at, width, height, oval::<10>(), tint);
}

fn postie_eye(geo: &mut Geo, side: f32, wink: bool) {
    let eye = 0.195 * side;
    let brow = |offset: f32, rise: f32| [eye + side * offset, 1.463 + rise, 0.36 - offset * 0.49];
    geo.tube(
        brow(-0.061, -0.008),
        brow(-0.008, 0.015),
        0.015,
        0.02,
        6,
        COCOA,
    );
    geo.tube(
        brow(-0.008, 0.015),
        brow(0.052, 0.001),
        0.02,
        0.007,
        6,
        COCOA,
    );
    if wink {
        let corner = [eye - 0.059, 1.317, 0.399];
        geo.tube(corner, [eye + 0.086, 1.389, 0.343], 0.024, 0.012, 7, INK);
        geo.tube(corner, [eye + 0.072, 1.296, 0.348], 0.022, 0.009, 7, INK);
        geo.tube(
            [eye + 0.03, 1.36, 0.366],
            [eye + 0.04, 1.397, 0.355],
            0.013,
            0.006,
            5,
            INK,
        );
    } else {
        shell(
            geo,
            oval::<16>(),
            &[
                ([eye, 1.331, 0.292], 0.084, 0.092, COCOA),
                ([eye, 1.332, 0.358], 0.093, 0.117, COCOA),
                ([eye, 1.332, 0.393], 0.083, 0.11, INK),
                ([eye, 1.332, 0.403], 0.071, 0.095, 0x281c32),
            ],
            0x281c32,
        );
        let iris = eye - side * 0.006;
        mark(
            geo,
            [iris, 1.315, 0.405],
            0.064,
            0.083,
            oval::<16>(),
            0xa5582a,
        );
        dot(geo, [iris, 1.279, 0.407], 0.053, 0.043, GOLD);
        mark(
            geo,
            [iris, 1.34, 0.409],
            0.06,
            0.078,
            oval::<16>(),
            0x171a34,
        );
        dot(geo, [iris - 0.027, 1.372, 0.411], 0.031, 0.031, WHITE);
        dot(geo, [iris + 0.032, 1.306, 0.413], 0.013, 0.015, WHITE);
        dot(geo, [iris + 0.006, 1.25, 0.411], 0.017, 0.007, MILK);
    }
    let cheek = [0.331 * side, 1.221, 0.29];
    geo.ell(cheek, [0.069, 0.035, 0.027], 9, 4, 0xff9377);
    for offset in [-0.016, 0.011] {
        geo.tube(
            [cheek[0] + offset, 1.21, 0.316],
            [cheek[0] + offset + 0.011, 1.232, 0.316],
            0.005,
            0.004,
            4,
            CREAM,
        );
    }
}

fn postie_face(geo: &mut Geo, excited: bool) {
    stack::<20>(
        geo,
        &[
            ([0., 0.963, 0.035], 0.191, 0.159, TOAST),
            ([0., 1.003, 0.021], 0.325, 0.274, CREAM),
            ([0., 1.092, 0.006], 0.451, 0.361, CREAM),
            ([0., 1.174, 0.], 0.493, 0.386, CREAM),
            ([0., 1.236, 0.], 0.504, 0.39, HONEY),
            ([0., 1.393, 0.], 0.49, 0.399, 0xd88a48),
            ([0., 1.518, 0.], 0.455, 0.365, TOAST),
            ([0., 1.638, 0.], 0.332, 0.31, TOAST),
        ],
        COCOA,
    );
    for side in SIDES {
        postie_eye(geo, side, excited && side > 0.);
        geo.ell(
            [0.11 * side, 1.161, 0.35],
            [0.17, 0.103, 0.107],
            12,
            6,
            MILK,
        );
        for (dx, dy) in [(0.143, 1.163), (0.177, 1.142), (0.193, 1.18)] {
            dot(
                geo,
                [side * dx, dy, 0.458 - (dx - 0.143) * 0.23],
                0.009,
                0.009,
                0xbe7942,
            );
        }
        for (rise, reach) in [(0.045, 0.57), (-0.047, 0.537)] {
            geo.tube(
                [side * 0.245, 1.14, 0.37],
                [side * reach, 1.14 + rise, 0.292],
                0.013,
                0.003,
                5,
                MILK,
            );
        }
        let lip = [0.066 * side, 1.098, 0.434];
        geo.tube([0., 1.128, 0.449], lip, 0.011, 0.011, 7, COCOA);
        geo.tube(lip, [side * 0.115, 1.116, 0.45], 0.011, 0.008, 6, COCOA);
    }
    if excited {
        geo.ell([0., 1.072, 0.391], [0.085, 0.073, 0.043], 12, 5, 0x612536);
        geo.ell([0., 1.048, 0.418], [0.058, 0.032, 0.016], 10, 4, 0xff7983);
    }
    geo.tube([0., 1.18, 0.46], [0., 1.127, 0.449], 0.013, 0.011, 6, COCOA);
    shell(
        geo,
        [
            [1., 0.37],
            [0.75, 0.89],
            [0., 1.],
            [-0.75, 0.89],
            [-1., 0.37],
            [-0.75, -0.36],
            [0., -1.],
            [0.75, -0.36],
        ],
        &[
            ([0., 1.206, 0.412], 0.088, 0.05, COCOA),
            ([0., 1.204, 0.464], 0.088, 0.055, 0x482939),
            ([0., 1.204, 0.49], 0.067, 0.043, INK),
        ],
        0x302138,
    );
    dot(geo, [-0.022, 1.224, 0.492], 0.025, 0.009, 0xffdabe);
}

fn headset(geo: &mut Geo) {
    for side in SIDES {
        let ear = 0.44 * side;
        shell(
            geo,
            oval::<14>(),
            &[
                ([ear, 1.548, -0.113], 0.074, 0.092, COCOA),
                ([ear, 1.552, -0.061], 0.148, 0.15, TOAST),
                ([ear, 1.552, 0.043], 0.148, 0.15, TOAST),
                ([ear, 1.552, 0.092], 0.117, 0.119, HONEY),
                ([ear, 1.555, 0.096], 0.089, 0.086, CREAM),
                ([ear, 1.555, 0.071], 0.082, 0.079, COCOA),
            ],
            0x914339,
        );
        dot(geo, [ear, 1.529, 0.074], 0.063, 0.048, 0xf08167);
        let cup = |distance: f32| [distance * side, 1.316, 0.026];
        curl::<14>(
            geo,
            &[
                (cup(0.412), 0.184, INK),
                (cup(0.494), 0.194, INK),
                (cup(0.499), 0.181, INK),
                (cup(0.558), 0.177, TEAL),
                (cup(0.59), 0.144, SURF),
                (cup(0.592), 0.118, TEAL),
                (cup(0.603), 0.107, MILK),
                (cup(0.605), 0.091, MILK),
                (cup(0.616), 0.078, DEEP),
                (cup(0.618), 0.055, INK),
                (cup(0.622), 0.05, MINT),
            ],
            MINT,
        );
        geo.block(
            [side * 0.533, 1.317, 0.205],
            [0.033, 0.079, 0.017],
            [0.; 3],
            MINT,
        );
    }
    geo.tube(
        [-0.52, 1.242, 0.158],
        [-0.477, 1.083, 0.282],
        0.024,
        0.019,
        7,
        NAVY,
    );
    geo.tube(
        [-0.477, 1.083, 0.282],
        [-0.311, 1.044, 0.396],
        0.019,
        0.021,
        7,
        NAVY,
    );
    geo.tube(
        [-0.352, 1.051, 0.367],
        [-0.284, 1.044, 0.41],
        0.047,
        0.045,
        9,
        INK,
    );
    geo.tube(
        [-0.321, 1.048, 0.387],
        [-0.301, 1.046, 0.4],
        0.048,
        0.048,
        9,
        SURF,
    );
}

fn post_cap(geo: &mut Geo) {
    stack::<20>(
        geo,
        &[
            ([0., 1.519, 0.], 0.445, 0.357, INK),
            ([0., 1.545, 0.], 0.466, 0.374, DEEP),
            ([0., 1.612, 0.], 0.46, 0.374, TEAL),
            ([0., 1.632, 0.], 0.468, 0.381, GOLD),
            ([-0.015, 1.686, 0.024], 0.508, 0.413, 0xdb421e),
            ([-0.028, 1.747, 0.032], 0.495, 0.403, CORAL),
            ([-0.04, 1.813, 0.012], 0.416, 0.353, ORANGE),
            ([-0.052, 1.867, -0.02], 0.254, 0.237, ORANGE),
            ([-0.052, 1.885, -0.02], 0.091, 0.092, 0xff9632),
        ],
        ORANGE,
    );
    geo.ell([-0.052, 1.89, -0.02], [0.069, 0.032, 0.066], 10, 4, GOLD);
    stack::<20>(
        geo,
        &[
            ([0., 1.517, 0.309], 0.394, 0.232, DEEP),
            ([0., 1.537, 0.309], 0.423, 0.256, INK),
            ([0., 1.555, 0.303], 0.424, 0.261, ORANGE),
            ([0., 1.581, 0.275], 0.39, 0.238, CORAL),
        ],
        CORAL,
    );
    for side in SIDES {
        geo.ell(
            [side * 0.399, 1.579, 0.212],
            [0.03, 0.032, 0.025],
            8,
            3,
            GOLD,
        );
        for index in 0..3 {
            let rise = index as f32 * 0.045;
            let width = 0.141 + index as f32 * 0.036;
            mark(
                geo,
                [0., 1.639 + rise, 0.454],
                side * width,
                0.04,
                [[1., 1.], [0.25, 0.51], [0.22, -0.32], [0.84, 0.]],
                MILK,
            );
        }
    }
    shell(
        geo,
        oval::<12>(),
        &[
            ([0., 1.698, 0.409], 0.105, 0.105, 0xaf4320),
            ([0., 1.698, 0.464], 0.09, 0.09, 0xaf4320),
            ([0., 1.698, 0.473], 0.082, 0.082, GOLD),
        ],
        GOLD,
    );
    dot(geo, [0., 1.698, 0.475], 0.068, 0.068, TEAL);
    envelope(geo, [0., 1.698, 0.478], 0.05, 0.033, ICE, WHITE);
}

fn envelope(geo: &mut Geo, [cx, cy, cz]: Point, width: f32, height: f32, paper: u32, flap: u32) {
    let left = [cx - width, cy + height, cz];
    let right = [cx + width, cy + height, cz];
    geo.quad(
        [cx - width, cy - height, cz],
        [cx + width, cy - height, cz],
        right,
        left,
        paper,
    );
    geo.tri(left, [cx, cy - height * 0.52, cz + 0.002], right, DEEP);
    geo.tri(
        [cx - width, cy + height, cz + 0.003],
        [cx, cy - height * 0.24, cz + 0.004],
        [cx + width, cy + height, cz + 0.003],
        flap,
    );
}

fn facet(geo: &mut Geo, outline: [Point; 4], depth: f32, base: u32, shine: u32) {
    let mut front = between(
        between(outline[0], outline[2], 0.5),
        between(outline[1], outline[3], 0.5),
        0.5,
    );
    let mut back = front;
    front[2] += depth;
    back[2] -= depth;
    for edge in 0..4 {
        let next = (edge + 1) % 4;
        let color = if edge < 2 { base } else { shine };
        geo.tri(outline[edge], outline[next], front, color);
        geo.tri(outline[next], outline[edge], back, base);
    }
}

fn postal_bag(geo: &mut Geo) {
    geo.block(
        [0., 0.683, 0.228],
        [0.095, 0.638, 0.043],
        [0., 0., -0.811],
        COCOA,
    );
    geo.block(
        [0., 0.683, 0.251],
        [0.07, 0.637, 0.014],
        [0., 0., -0.811],
        0xbb622d,
    );
    geo.block(
        [0.077, 0.757, 0.265],
        [0.115, 0.06, 0.028],
        [0., 0., -0.811],
        GOLD,
    );
    shell(
        geo,
        BEVEL,
        &[
            ([-0.239, 0.477, 0.082], 0.192, 0.13, COCOA),
            ([-0.239, 0.477, 0.141], 0.215, 0.154, 0x93472c),
            ([-0.239, 0.477, 0.32], 0.215, 0.154, TOAST),
            ([-0.239, 0.477, 0.349], 0.187, 0.13, 0x8b392a),
        ],
        ORANGE,
    );
    geo.block(
        [-0.248, 0.626, 0.242],
        [0.305, 0.131, 0.045],
        [0., 0., -0.109],
        MILK,
    );
    geo.block(
        [-0.134, 0.651, 0.268],
        [0.041, 0.039, 0.011],
        [0., 0., -0.109],
        RED,
    );
    shell(
        geo,
        BEVEL,
        &[
            ([-0.239, 0.546, 0.266], 0.22, 0.087, COCOA),
            ([-0.239, 0.546, 0.363], 0.216, 0.086, 0xdb6027),
            ([-0.239, 0.546, 0.378], 0.198, 0.069, GOLD),
        ],
        TOAST,
    );
    envelope(geo, [-0.239, 0.551, 0.38], 0.121, 0.057, CREAM, WHITE);
    geo.tube(
        [-0.239, 0.479, 0.349],
        [-0.239, 0.479, 0.401],
        0.042,
        0.034,
        8,
        GOLD,
    );
    dot(geo, [-0.239, 0.479, 0.404], 0.021, 0.021, RED);
}

fn postie_body(geo: &mut Geo, excited: bool) {
    stack::<12>(
        geo,
        &[
            ([0., 0.291, 0.], 0.175, 0.14, INK),
            ([0., 0.37, 0.], 0.265, 0.205, NAVY),
            ([0., 0.421, 0.], 0.302, 0.23, DEEP),
            ([0., 0.451, 0.], 0.305, 0.233, SURF),
            ([0., 0.641, 0.], 0.281, 0.217, TEAL),
            ([0., 0.803, 0.], 0.307, 0.204, TEAL),
            ([0., 0.878, 0.], 0.251, 0.179, SURF),
            ([0., 0.965, 0.], 0.173, 0.145, DEEP),
        ],
        INK,
    );
    shell(
        geo,
        oval::<12>(),
        &[
            ([0., 0.63, 0.126], 0.196, 0.232, ICE),
            ([0., 0.63, 0.222], 0.132, 0.206, MILK),
        ],
        MILK,
    );
    for height in [0.488, 0.602] {
        geo.tube(
            [0.105, height, 0.184],
            [0.105, height, 0.229],
            0.026,
            0.023,
            7,
            GOLD,
        );
    }
    postal_bag(geo);
    let flutter = if excited { 0.112 } else { 0. };
    facet(
        geo,
        [
            [-0.727, 0.709 + flutter, 0.],
            [-0.481, 0.727, -0.022],
            [-0.195, 0.96, 0.],
            [-0.535, 0.883 + flutter, -0.018],
        ],
        0.055,
        0xaf2034,
        RED,
    );
    facet(
        geo,
        [
            [-0.824, 0.988 + flutter, -0.048],
            [-0.482, 0.886, -0.028],
            [-0.202, 0.951, 0.],
            [-0.563, 1.047 + flutter, -0.052],
        ],
        0.051,
        RED,
        CORAL,
    );
    stack::<14>(
        geo,
        &[
            ([0., 0.81, 0.], 0.225, 0.243, 0x9d2137),
            ([0.038, 0.865, 0.], 0.31, 0.281, RED),
            ([0.01, 0.901, 0.], 0.319, 0.266, CORAL),
            ([-0.024, 0.942, 0.], 0.331, 0.277, RED),
            ([0., 1.015, 0.], 0.264, 0.24, 0xc3223b),
        ],
        RED,
    );
    geo.ell([-0.283, 0.916, 0.089], [0.113, 0.106, 0.116], 9, 4, RED);
    geo.tube(
        [0.184, 0.893, 0.171],
        [0.184, 0.893, 0.265],
        0.068,
        0.059,
        10,
        GOLD,
    );
    mark(geo, [0.184, 0.893, 0.267], 0.038, 0.044, oval::<4>(), MILK);
}

fn postie_boot(geo: &mut Geo, side: f32) {
    let ankle = side * 0.167;
    let toe = side * 0.182;
    geo.tube(
        [ankle, 0.156, 0.],
        [side * 0.133, 0.381, 0.],
        0.096,
        0.116,
        9,
        INK,
    );
    geo.tube(
        [ankle, 0.224, 0.],
        [ankle, 0.26, 0.],
        0.112,
        0.108,
        8,
        HONEY,
    );
    stack::<10>(
        geo,
        &[
            ([toe, 0., 0.057], 0.132, 0.182, INK),
            ([toe, 0.034, 0.057], 0.157, 0.202, NAVY),
            ([toe, 0.066, 0.057], 0.157, 0.202, TEAL),
            ([toe, 0.097, 0.069], 0.152, 0.199, MILK),
            ([toe, 0.144, 0.056], 0.143, 0.171, MILK),
            ([ankle, 0.18, 0.007], 0.13, 0.139, DEEP),
            ([ankle, 0.217, 0.], 0.129, 0.132, SURF),
        ],
        TEAL,
    );
    geo.block(
        [toe, 0.174, 0.151],
        [0.124, 0.042, 0.036],
        [-0.61, 0., 0.],
        GOLD,
    );
}

fn postie_arm(geo: &mut Geo, side: f32, raised: bool, excited: bool) {
    let shoulder = [side * 0.293, 0.766, 0.];
    let (elbow, wrist, paw) = if excited {
        (
            [side * 0.535, 0.827, 0.105],
            [side * 0.703, 0.975, 0.202],
            [side * 0.779, 1.045, 0.257],
        )
    } else if raised {
        (
            [side * 0.577, 0.771, 0.059],
            [side * 0.68, 1.038, 0.184],
            [side * 0.711, 1.139, 0.245],
        )
    } else {
        (
            [side * 0.437, 0.611, 0.013],
            [side * 0.499, 0.44, 0.162],
            [side * 0.5, 0.376, 0.241],
        )
    };
    geo.tube(shoulder, elbow, 0.109, 0.086, 8, NAVY);
    geo.ell(shoulder, [0.131, 0.136, 0.146], 9, 4, TEAL);
    geo.tube(
        between(shoulder, elbow, 0.38),
        between(shoulder, elbow, 0.55),
        0.123,
        0.114,
        8,
        SURF,
    );
    geo.ell(elbow, [0.093, 0.099, 0.093], 8, 3, INK);
    geo.tube(elbow, between(elbow, wrist, 0.71), 0.098, 0.119, 9, MILK);
    geo.tube(
        between(elbow, wrist, 0.71),
        between(elbow, wrist, 0.86),
        0.12,
        0.122,
        9,
        GOLD,
    );
    geo.tube(between(elbow, wrist, 0.86), wrist, 0.122, 0.108, 9, DEEP);
    geo.ell(paw, [0.111, 0.118, 0.099], 9, 4, TOAST);
    let up = if raised { 1. } else { -1. };
    for digit in [-1., 0., 1.] {
        let offset = if excited { 0.045 } else { 0.014 };
        let finger = [
            paw[0] + side * (digit * 0.072 + offset),
            paw[1] + up * (0.104 - digit * digit * 0.022),
            paw[2] + 0.019,
        ];
        geo.ell(finger, [0.046, 0.067, 0.051], 7, 3, HONEY);
    }
    geo.ell(
        [paw[0] - side * 0.099, paw[1] + up * 0.026, paw[2] + 0.038],
        [0.052, 0.058, 0.056],
        7,
        3,
        HONEY,
    );
    if raised {
        geo.ell(
            [paw[0], paw[1] - 0.002, paw[2] + 0.087],
            [0.064, 0.062, 0.023],
            8,
            3,
            0xffac85,
        );
    }
}

pub fn otter(pose: u8) -> Geo {
    let mut geo = Geo::new();
    let excited = pose == 2;
    let lift = if excited { 0.18 } else { 0. };
    shell(
        &mut geo,
        oval::<8>(),
        &[
            ([0.657, 0.248 + lift, -0.659], 0.039, 0.034, COCOA),
            ([0.563, 0.178 + lift, -0.591], 0.126, 0.077, COCOA),
            ([0.449, 0.127 + lift, -0.532], 0.187, 0.081, TOAST),
            ([0.337, 0.168 + lift * 0.5, -0.447], 0.195, 0.085, HONEY),
            ([0.303, 0.182 + lift * 0.45, -0.422], 0.198, 0.087, TEAL),
            ([0.161, 0.279, -0.29], 0.185, 0.127, TOAST),
            ([0., 0.416, -0.11], 0.139, 0.134, COCOA),
        ],
        COCOA,
    );
    postie_body(&mut geo, excited);
    for side in SIDES {
        postie_boot(&mut geo, side);
        postie_arm(&mut geo, side, excited || (pose == 1 && side > 0.), excited);
    }
    postie_face(&mut geo, excited);
    headset(&mut geo);
    post_cap(&mut geo);
    geo
}

fn core(geo: &mut Geo, [cx, cy, cz]: Point, radius: f32, trim: u32, charged: bool) {
    let rim = |offset: f32, size: f32, tint: u32| {
        (
            [cx, cy, cz + radius * offset],
            size * radius,
            size * radius,
            tint,
        )
    };
    shell(
        geo,
        oval::<10>(),
        &[
            rim(-0.46, 0.94, INK),
            rim(0., 1., trim),
            rim(0.14, 0.8, INK),
            rim(0.2, if charged { 0.79 } else { 0.62 }, GOLD),
        ],
        LEMON,
    );
    mark(
        geo,
        [cx, cy, cz + radius * 0.22],
        radius * 0.36,
        radius * 0.51,
        oval::<4>(),
        if charged { WHITE } else { GLOW },
    );
}

fn glare(geo: &mut Geo, at: Point, half_width: f32, height: f32, charged: bool) {
    let [cx, cy, cz] = at;
    let lens = [
        [1., 0.35],
        [0.87, 1.],
        [-1., 0.12],
        [-0.69, -0.69],
        [0.1, -1.],
        [0.78, -0.58],
    ];
    mark(
        geo,
        at,
        half_width,
        height,
        lens,
        if charged { GLOW } else { LEMON },
    );
    let pupil = if charged { 0.115 } else { 0.207 };
    mark(
        geo,
        [cx - half_width * 0.16, cy - height * 0.24, cz + 0.004],
        half_width * pupil,
        height * 0.52,
        oval::<6>(),
        INK,
    );
    dot(
        geo,
        [cx + half_width * 0.46, cy + height * 0.2, cz + 0.006],
        half_width * 0.22,
        height * 0.23,
        WHITE,
    );
}

fn stride(side: f32, pose: u8) -> f32 {
    match pose {
        0 => side,
        1 => -side,
        _ => 0.,
    }
}

fn crab(geo: &mut Geo, pose: u8) {
    let attack = pose == 2;
    stack::<10>(
        geo,
        &[
            ([0., -0.326, 0.], 0.257, 0.196, INK),
            ([0., -0.269, 0.], 0.411, 0.291, NAVY),
            ([0., -0.183, 0.], 0.462, 0.337, CREAM),
            ([0., -0.141, 0.], 0.483, 0.361, 0xaf1c35),
            ([0., 0.026, 0.], 0.46, 0.342, RED),
            ([0., 0.134, -0.02], 0.311, 0.25, CORAL),
        ],
        0xff7846,
    );
    core(geo, [0., -0.098, 0.376], 0.165, 0xae2739, attack);
    for side in SIDES {
        let step = stride(side, pose);
        for row in SIDES {
            let depth = row * 0.194;
            let reach = if row < 0. { 0.529 } else { 0.349 };
            let lift = (row * step).max(0.) * 0.098;
            let knee = [side * reach, -0.344 + lift, depth + 0.048 * step];
            let ankle = [side * (reach + 0.087), -0.54 + lift, depth + 0.091 * step];
            let toe = [side * (reach + 0.109), -0.65 + lift, ankle[2] + 0.047];
            geo.tube(
                [side * 0.203, -0.214, depth * 0.56],
                knee,
                0.068,
                0.087,
                6,
                INK,
            );
            geo.tube(knee, ankle, 0.106, 0.084, 6, CORAL);
            geo.tube(ankle, toe, 0.109, 0.071, 6, 0xb52738);
        }
        let stalk = side * 0.195;
        let eye = 0.243 + 0.019 * step;
        geo.tube(
            [stalk, 0.072, 0.099],
            [stalk, eye, 0.129],
            0.065,
            0.048,
            6,
            NAVY,
        );
        shell(
            geo,
            oval::<9>(),
            &[
                ([stalk, eye, 0.066], 0.106, 0.123, 0x952138),
                ([stalk, eye, 0.192], 0.158, 0.171, CORAL),
                ([stalk, eye, 0.239], 0.135, 0.138, 0xb62938),
            ],
            INK,
        );
        glare(geo, [stalk, eye, 0.243], side * 0.112, 0.099, attack);
        let claw = side * if attack { 0.51 } else { 0.602 };
        let rise = if attack { 0.253 } else { 0.073 + step * 0.086 };
        let forward = if attack { 0.373 } else { 0.106 };
        geo.tube(
            [side * 0.315, -0.159, 0.012],
            [claw, rise, forward],
            0.084,
            0.073,
            6,
            NAVY,
        );
        shell(
            geo,
            BEVEL,
            &[
                ([claw, rise, forward - 0.114], 0.129, 0.112, 0xab1c38),
                ([claw, rise + 0.012, forward + 0.066], 0.173, 0.18, RED),
                ([claw, rise + 0.004, forward + 0.134], 0.126, 0.123, CORAL),
            ],
            0xff7042,
        );
        for tine in SIDES {
            let outer = side * tine;
            let length = if tine > 0. { 0.38 } else { 0.307 };
            let hinge = [claw + outer * 0.092, rise + 0.106, forward];
            let knuckle = [claw + outer * 0.113, rise + length * 0.653, forward + 0.042];
            let tip = [
                claw + outer * if attack { 0.127 } else { 0.031 },
                rise + length,
                forward + 0.076,
            ];
            geo.tube(hinge, knuckle, 0.087, 0.071, 6, CORAL);
            geo.tube(knuckle, tip, 0.071, 0., 6, CREAM);
        }
        dot(geo, [claw, rise, forward + 0.136], 0.068, 0.068, INK);
        mark(
            geo,
            [claw, rise, forward + 0.138],
            0.04,
            0.04,
            oval::<6>(),
            GOLD,
        );
        for dash in 0..2 {
            let offset = dash as f32;
            geo.block(
                [
                    side * (0.239 + offset * 0.068),
                    -0.07,
                    0.299 - offset * 0.037,
                ],
                [0.035, 0.085, 0.025],
                [0., side * 0.61, -side * 0.25],
                0xffc076,
            );
        }
    }
}

const GRAPE: u32 = 0x682bae;
const PLUM: u32 = 0x432278;
const VIOLET: u32 = 0x9b55ed;
const LILAC: u32 = 0xe4a3ff;

fn puffer(geo: &mut Geo, pose: u8) {
    let attack = pose == 2;
    let flap = match pose {
        0 => 0.247,
        1 => -0.303,
        _ => 0.058,
    };
    let puff = if attack { 1.116 } else { 1. };
    stack::<12>(
        geo,
        &[
            ([0., -0.441 * puff, 0.], 0.149, 0.177, PLUM),
            ([0., -0.378 * puff, 0.], 0.342 * puff, 0.34, 0xefbeff),
            ([0., -0.241 * puff, 0.], 0.465 * puff, 0.44, LILAC),
            ([0., -0.172 * puff, 0.], 0.495 * puff, 0.47, PLUM),
            ([0., 0.051, 0.], 0.521 * puff, 0.501, GRAPE),
            ([0., 0.232 * puff, 0.], 0.456 * puff, 0.438, VIOLET),
            ([0., 0.397 * puff, 0.], 0.312, 0.326, 0xb775ff),
            ([0., 0.471 * puff, 0.], 0.112, 0.12, LILAC),
        ],
        GRAPE,
    );
    for index in 0..10 {
        let angle = TAU * (index as f32 + 0.5) / 10.;
        let spike = |reach: f32| [angle.cos() * reach, angle.sin() * reach * 0.935, -0.058];
        let collar = spike(0.53 * puff);
        geo.tube(spike(0.411), collar, 0.115, 0.082, 6, PLUM);
        geo.tube(
            collar,
            spike(0.68 * puff),
            0.081,
            0.,
            6,
            if attack { LEMON } else { 0xffb544 },
        );
    }
    for side in SIDES {
        let fin = |offset: f32, rise: f32, depth: f32| {
            [side * offset, rise + flap * (offset - 0.433) * 2.8, depth]
        };
        let mut blade = [
            fin(0.391, -0.121, 0.062),
            fin(0.716, -0.144, 0.019),
            fin(0.793, 0.152, -0.047),
            fin(0.483, 0.101, 0.039),
        ];
        if side < 0. {
            blade.reverse();
        }
        facet(geo, blade, 0.097, GRAPE, 0xe26dec);
        geo.tube(
            fin(0.45, 0.018, 0.066),
            fin(0.779, 0.139, -0.043),
            0.05,
            0.012,
            6,
            LILAC,
        );
        geo.tube(
            [side * 0.403, -0.037, 0.128],
            [side * 0.548, -0.037, 0.129],
            0.124,
            0.09,
            8,
            GOLD,
        );
        for height in [0.276, -0.279] {
            geo.tube(
                [side * 0.281, height, 0.269],
                [side * 0.422, height * 1.39, 0.419],
                0.073,
                0.,
                6,
                if attack { GLOW } else { LILAC },
            );
        }
        geo.tube(
            [0., 0.01, -0.379],
            [side * 0.108, side * 0.296, -0.719],
            0.143,
            0.027,
            6,
            VIOLET,
        );
    }
    shell(
        geo,
        BEVEL,
        &[
            ([0., 0.094, 0.203], 0.414, 0.165, GRAPE),
            ([0., 0.082, 0.373], 0.431, 0.175, PLUM),
            ([0., 0.078, 0.506], 0.345, 0.148, VIOLET),
        ],
        INK,
    );
    for side in SIDES {
        glare(geo, [side * 0.18, 0.085, 0.51], side * 0.134, 0.107, attack);
        geo.tube(
            [side * 0.231, -0.066, 0.456],
            [side * 0.196, -0.176, 0.49],
            0.038,
            0.,
            6,
            MILK,
        );
    }
    geo.tube(
        [0., -0.144, 0.401],
        [0., -0.144, if attack { 0.57 } else { 0.522 }],
        0.173,
        0.132,
        10,
        PLUM,
    );
    core(
        geo,
        [0., -0.144, if attack { 0.631 } else { 0.565 }],
        if attack { 0.19 } else { 0.146 },
        0xff77a9,
        attack,
    );
}

const BRONZE: u32 = 0xaa4525;
const BRASS: u32 = 0xe47b19;

fn hermit_shell(geo: &mut Geo) {
    shell(
        geo,
        oval::<12>(),
        &[
            ([0.062, 0.14, -0.617], 0.241, 0.26, BRONZE),
            ([0.062, 0.177, -0.495], 0.429, 0.407, ORANGE),
            ([0.047, 0.19, -0.424], 0.487, 0.468, CREAM),
            ([0.031, 0.189, -0.144], 0.544, 0.502, BRASS),
            ([0.027, 0.206, 0.022], 0.506, 0.469, GOLD),
            ([0.018, 0.245, 0.121], 0.427, 0.418, BRONZE),
            ([0.018, 0.245, 0.169], 0.394, 0.371, 0xffda54),
        ],
        GOLD,
    );
    let scroll = |index: usize, edge: f32| {
        let progress = index as f32 / 21.;
        let angle = progress * TAU * 1.68 - 0.83;
        let distance = 0.026 + 0.28 * progress + edge * (0.035 + 0.047 * progress);
        [
            0.02 + angle.cos() * distance,
            0.321 + angle.sin() * distance * 0.79,
            0.174,
        ]
    };
    for index in 0..21 {
        geo.quad(
            scroll(index, 0.),
            scroll(index, 1.),
            scroll(index + 1, 1.),
            scroll(index + 1, 0.),
            BRONZE,
        );
    }
    for side in SIDES {
        geo.tube(
            [side * 0.278, 0.436, -0.178],
            [side * 0.542, 0.596, -0.11],
            0.146,
            0.,
            7,
            CREAM,
        );
        geo.tube(
            [side * 0.437, 0.189, -0.163],
            [side * 0.657, 0.257, -0.139],
            0.109,
            0.,
            6,
            BRASS,
        );
    }
}

fn hermit(geo: &mut Geo, pose: u8) {
    let attack = pose == 2;
    hermit_shell(geo);
    shell(
        geo,
        BEVEL,
        &[
            ([0., -0.193, -0.316], 0.346, 0.219, INK),
            ([0., -0.162, 0.022], 0.463, 0.293, BRONZE),
            ([0., -0.133, 0.281], 0.452, 0.273, BRASS),
            ([0., -0.113, 0.403], 0.404, 0.235, GOLD),
            ([0., -0.1, 0.419], 0.338, 0.186, NAVY),
        ],
        INK,
    );
    core(geo, [0., -0.284, 0.473], 0.144, BRASS, attack);
    for side in SIDES {
        let step = stride(side, pose);
        glare(
            geo,
            [side * 0.164, -0.069, 0.422],
            side * 0.143,
            0.083,
            attack,
        );
        geo.block(
            [side * 0.182, 0.083, 0.418],
            [0.338, 0.068, 0.094],
            [0., 0., side * 0.205],
            0xffcf44,
        );
        geo.tube(
            [side * 0.219, -0.247, 0.361],
            [side * 0.151, -0.38, 0.479],
            0.058,
            0.,
            6,
            MILK,
        );
        let lift = 0.093 * step.max(0.);
        let boot = |level: f32, depth: f32| [side * 0.249, level + lift, depth + step * 0.106];
        geo.tube(
            [side * 0.224, -0.319, 0.013],
            boot(-0.571, 0.042),
            0.132,
            0.117,
            7,
            INK,
        );
        stack::<8>(
            geo,
            &[
                (boot(-0.702, 0.083), 0.181, 0.247, INK),
                (boot(-0.641, 0.083), 0.197, 0.284, NAVY),
                (boot(-0.539, 0.081), 0.196, 0.277, BRASS),
                (boot(-0.481, 0.033), 0.137, 0.152, GOLD),
            ],
            BRONZE,
        );
        geo.tube(
            [side * 0.214, -0.242, -0.274],
            [
                side * 0.375,
                -0.617 + 0.075 * (-step).max(0.),
                -0.368 - step * 0.099,
            ],
            0.118,
            0.099,
            5,
            BRONZE,
        );
        let scale = if side > 0. { 1. } else { 0.782 };
        let claw = side * if attack { 0.406 } else { 0.536 };
        let rise = if attack { 0.102 } else { -0.214 + step * 0.075 };
        let depth = if attack { 0.423 } else { 0.173 };
        geo.tube(
            [side * 0.344, -0.177, 0.],
            [claw, rise, depth],
            0.094,
            0.129,
            6,
            NAVY,
        );
        let armor = |offset: f32, size: f32, tint: u32| {
            (
                [claw, rise, depth + offset * scale],
                size * 0.208 * scale,
                size * 0.25 * scale,
                tint,
            )
        };
        shell(
            geo,
            BEVEL,
            &[
                armor(-0.176, 0.71, BRONZE),
                armor(-0.079, 1., INK),
                armor(0.097, 1., BRASS),
                armor(0.131, 0.85, GOLD),
                armor(0.143, 0.71, BRONZE),
            ],
            ORANGE,
        );
        let front = depth + scale * 0.148;
        for ridge in SIDES {
            let high = rise + ridge * 0.069 * scale;
            geo.block(
                [claw, high, front],
                [0.229 * scale, 0.088 * scale, 0.052],
                [0., 0., 0.],
                GOLD,
            );
        }
        geo.tube(
            [claw, rise + scale * 0.193, depth],
            [claw - side * 0.096, rise + 0.368 * scale, depth + 0.052],
            0.093 * scale,
            0.,
            7,
            CREAM,
        );
    }
}

const BERRY: u32 = 0x92206f;
const ROSE: u32 = 0xef367d;
const PINK: u32 = 0xff7a9c;

fn crown(geo: &mut Geo) {
    stack::<14>(
        geo,
        &[
            ([0., 0.315, 0.], 0.274, 0.248, PLUM),
            ([0., 0.35, 0.], 0.317, 0.29, BRASS),
            ([0., 0.382, 0.], 0.31, 0.283, LEMON),
            ([0., 0.427, 0.], 0.32, 0.29, BRONZE),
            ([0., 0.475, 0.], 0.344, 0.31, GOLD),
        ],
        BRASS,
    );
    for index in 0..7 {
        let angle = TAU * index as f32 / 7.;
        let point =
            |distance: f32, rise: f32| [distance * angle.sin(), rise, distance * angle.cos()];
        let height = if index == 0 {
            0.675
        } else if index == 2 || index == 5 {
            0.604
        } else {
            0.552
        };
        let peak = point(0.403, height);
        geo.tube(point(0.272, 0.433), peak, 0.131, 0.022, 5, GOLD);
        geo.ell(peak, [0.047, 0.041, 0.045], 7, 3, 0xffeb62);
    }
    mark(geo, [0., 0.446, 0.383], 0.1, 0.118, oval::<4>(), BRONZE);
    facet(
        geo,
        [
            [-0.077, 0.446, 0.386],
            [0., 0.355, 0.386],
            [0.077, 0.446, 0.386],
            [0., 0.54, 0.386],
        ],
        0.045,
        TEAL,
        MINT,
    );
    for side in SIDES {
        geo.tube(
            [side * 0.204, 0.403, 0.186],
            [side * 0.222, 0.403, 0.232],
            0.03,
            0.026,
            6,
            MINT,
        );
    }
}

fn tentacles(geo: &mut Geo, side: f32, pose: u8) {
    let attack = pose == 2;
    let kick = stride(side, pose) * 0.063;
    let wave = if attack { 0.416 } else { 0.175 + kick };
    let reach = if attack { 0.211 } else { 0.026 };
    curl::<8>(
        geo,
        &[
            ([side * 0.201, -0.146, -0.098], 0.138, PLUM),
            ([side * 0.391, -0.233, -0.074], 0.119, BERRY),
            ([side * 0.584, -0.196, 0.], 0.115, ROSE),
            ([side * 0.683, -0.105, 0.074], 0.104, ROSE),
            ([side * 0.713, -0.02, 0.093], 0.099, GOLD),
            ([side * 0.707, wave * 0.55, 0.142], 0.07, ROSE),
            ([side * 0.632, wave, 0.197], 0.048, PINK),
            ([side * 0.559, wave - 0.043, 0.213], 0.022, CREAM),
        ],
        MILK,
    );
    if side < 0. {
        geo.box3([-0.601, wave + 0.028, 0.205], [0.276, 0.168, 0.032], BRASS);
        envelope(
            geo,
            [-0.601, wave + 0.028, 0.223],
            0.132,
            0.077,
            CREAM,
            WHITE,
        );
        dot(geo, [-0.601, wave + 0.001, 0.229], 0.029, 0.029, RED);
    }
    curl::<7>(
        geo,
        &[
            ([side * 0.139, -0.131, -0.128], 0.107, PLUM),
            ([side * 0.287, -0.384, -0.278], 0.113, PLUM),
            ([side * 0.451, -0.453 + kick, -0.289], 0.091, BERRY),
            ([side * 0.583, -0.429 + kick, -0.263], 0.065, ROSE),
            ([side * 0.666, -0.316 + kick, -0.209], 0.019, PINK),
        ],
        PINK,
    );
    curl::<8>(
        geo,
        &[
            ([side * 0.23, -0.144, 0.051], 0.141, BERRY),
            ([side * 0.293, -0.339, 0.117], 0.118, ROSE),
            ([side * 0.381, -0.486 + kick, 0.189], 0.096, ROSE),
            ([side * 0.434, -0.533 + kick, 0.221], 0.095, GOLD),
            ([side * 0.527, -0.546 + kick, 0.264], 0.079, ROSE),
            ([side * 0.605, -0.471 + kick, 0.316], 0.051, PINK),
            ([side * 0.578, -0.398 + kick, 0.344], 0.019, CREAM),
        ],
        MILK,
    );
    curl::<8>(
        geo,
        &[
            ([side * 0.089, -0.171, 0.123], 0.12, PLUM),
            ([side * 0.13, -0.363, 0.2 + reach], 0.102, BERRY),
            ([side * 0.118, -0.512 - kick, 0.265 + reach], 0.094, ROSE),
            ([side * 0.169, -0.589 - kick, 0.321 + reach], 0.069, PINK),
            ([side * 0.272, -0.594 - kick, 0.391 + reach], 0.046, CREAM),
            ([side * 0.314, -0.547 - kick, 0.429 + reach], 0.012, PINK),
        ],
        CREAM,
    );
    for height in [0., 0.073] {
        geo.ell(
            [
                side * (0.106 + height * 0.39),
                -0.466 - kick - height,
                0.352 + height * 0.57 + reach,
            ],
            [0.037, 0.036, 0.022],
            6,
            3,
            MILK,
        );
    }
}

fn squid(geo: &mut Geo, pose: u8) {
    let attack = pose == 2;
    stack::<16>(
        geo,
        &[
            ([0., -0.303, 0.], 0.229, 0.172, PLUM),
            ([0., -0.244, 0.], 0.354, 0.276, BERRY),
            ([0., -0.192, 0.], 0.384, 0.315, BRASS),
            ([0., -0.12, 0.], 0.397, 0.342, PLUM),
            ([0., 0.061, 0.], 0.421, 0.361, BERRY),
            ([0., 0.163, 0.], 0.412, 0.347, ROSE),
            ([0., 0.278, 0.], 0.328, 0.298, 0xff558b),
            ([0., 0.364, 0.], 0.233, 0.186, PINK),
        ],
        BERRY,
    );
    shell(
        geo,
        BEVEL,
        &[
            ([0., 0.048, 0.173], 0.414, 0.178, PLUM),
            ([0., 0.041, 0.277], 0.405, 0.163, BERRY),
            ([0., 0.028, 0.374], 0.367, 0.144, 0x452154),
        ],
        INK,
    );
    for side in SIDES {
        tentacles(geo, side, pose);
        let mut fin = [
            [side * 0.216, 0.047, 0.],
            [side * 0.586, 0.126, -0.107],
            [side * 0.352, 0.309, -0.086],
            [side * 0.164, 0.381, 0.],
        ];
        if side < 0. {
            fin.reverse();
        }
        facet(geo, fin, 0.113, BERRY, PINK);
        glare(
            geo,
            [side * 0.178, 0.025, 0.38],
            side * 0.145,
            0.111,
            attack,
        );
        let start = [side * 0.041, 0.109, 0.388];
        geo.tube(start, [side * 0.411, 0.242, 0.321], 0.027, 0.061, 7, GOLD);
        geo.tube(
            [side * 0.392, 0.236, 0.319],
            [side * 0.503, 0.303, 0.283],
            0.063,
            0.,
            6,
            LEMON,
        );
        geo.tube(
            [side * 0.251, -0.068, 0.322],
            [side * 0.176, -0.216, 0.391],
            0.045,
            0.,
            7,
            CREAM,
        );
        mark(
            geo,
            [side * 0.119, 0.243, 0.317],
            0.026,
            0.042,
            oval::<4>(),
            PINK,
        );
    }
    mark(geo, [0., 0.245, 0.337], 0.056, 0.072, oval::<4>(), GOLD);
    core(
        geo,
        [0., -0.184, 0.377],
        if attack { 0.178 } else { 0.146 },
        GOLD,
        attack,
    );
    crown(geo);
}

pub fn enemy(kind: usize, pose: u8) -> Geo {
    let mut geo = Geo::new();
    match kind {
        0 => crab(&mut geo, pose),
        1 => puffer(&mut geo, pose),
        2 => hermit(&mut geo, pose),
        _ => squid(&mut geo, pose),
    }
    geo
}

const FAIRING: [[f32; 2]; 12] = [
    [1., 0.35],
    [0.82, 0.766],
    [0.49, 1.],
    [-0.49, 1.],
    [-0.82, 0.766],
    [-1., 0.35],
    [-1., -0.43],
    [-0.79, -0.827],
    [-0.41, -1.],
    [0.41, -1.],
    [0.79, -0.827],
    [1., -0.43],
];

fn pulse_point(depth: f32, offset: f32, rise: f32) -> Point {
    let along = depth + 0.97;
    [
        0.14 + along * 0.131 + offset,
        -0.176 - along * 0.103 + rise,
        depth,
    ]
}

fn pulse_ring(depth: f32, width: f32, height: f32, tint: u32) -> Ring {
    (pulse_point(depth, 0., 0.), width, height, tint)
}

fn pulse_bell(geo: &mut Geo) {
    shell(
        geo,
        oval::<12>(),
        &[
            pulse_ring(-0.97, 0.054, 0.054, TEAL),
            pulse_ring(-0.959, 0.069, 0.069, GOLD),
            pulse_ring(-0.927, 0.07, 0.07, CORAL),
            pulse_ring(-0.918, 0.066, 0.066, 0xc43925),
            pulse_ring(-0.914, 0.054, 0.054, INK),
            pulse_ring(-0.899, 0.052, 0.052, STEEL),
            pulse_ring(-0.892, 0.053, 0.053, MINT),
            pulse_ring(-0.837, 0.053, 0.053, DEEP),
            pulse_ring(-0.825, 0.065, 0.065, NAVY),
        ],
        INK,
    );
    shell(
        geo,
        FAIRING,
        &[
            pulse_ring(-0.847, 0.058, 0.061, NAVY),
            pulse_ring(-0.834, 0.077, 0.074, TEAL),
            pulse_ring(-0.819, 0.077, 0.074, SURF),
            pulse_ring(-0.809, 0.085, 0.083, ICE),
            pulse_ring(-0.704, 0.085, 0.083, WHITE),
            pulse_ring(-0.691, 0.084, 0.081, CORAL),
            pulse_ring(-0.682, 0.082, 0.078, ORANGE),
            pulse_ring(-0.673, 0.072, 0.07, INK),
        ],
        NAVY,
    );
    for index in 0..3 {
        let depth = -0.786 + index as f32 * 0.031;
        geo.block(
            pulse_point(depth, -0.055, 0.072),
            [0.039, 0.008, 0.014],
            [0.123, 0.32, 0.56],
            NAVY,
        );
        geo.block(
            pulse_point(depth, -0.056, 0.074),
            [0.021, 0.008, 0.006],
            [0.123, 0.32, 0.56],
            MINT,
        );
    }
    shell(
        geo,
        BEVEL,
        &[
            (pulse_point(-0.926, 0., 0.066), 0.013, 0.012, RED),
            (pulse_point(-0.858, 0., 0.068), 0.018, 0.019, CORAL),
            (pulse_point(-0.827, 0., 0.067), 0.021, 0.014, ORANGE),
        ],
        INK,
    );
    geo.block(
        pulse_point(-0.873, 0., 0.086),
        [0.012, 0.005, 0.038],
        [0.05, 0., 0.],
        LEMON,
    );
}

fn tide_chamber(geo: &mut Geo) {
    shell(
        geo,
        BEVEL,
        &[
            pulse_ring(-0.697, 0.076, 0.063, INK),
            (pulse_point(-0.663, 0., -0.014), 0.096, 0.064, NAVY),
            (pulse_point(-0.63, 0., -0.02), 0.097, 0.068, INK),
            (pulse_point(-0.544, 0., -0.021), 0.102, 0.073, DEEP),
            (pulse_point(-0.495, 0., -0.012), 0.104, 0.081, NAVY),
            (pulse_point(-0.442, 0., -0.006), 0.103, 0.092, INK),
        ],
        NAVY,
    );
    let glass = |depth: f32, radius: f32, tint: u32| {
        (pulse_point(depth, -0.018, 0.057), radius, radius, tint)
    };
    shell(
        geo,
        oval::<12>(),
        &[
            glass(-0.71, 0.036, NAVY),
            glass(-0.679, 0.049, TEAL),
            glass(-0.662, 0.053, INK),
            glass(-0.651, 0.053, GOLD),
            glass(-0.645, 0.049, TEAL),
            glass(-0.628, 0.05, 0x04c5e6),
            glass(-0.538, 0.05, SURF),
            glass(-0.514, 0.047, 0x00b3cd),
            glass(-0.503, 0.053, INK),
            glass(-0.488, 0.055, ORANGE),
        ],
        NAVY,
    );
    geo.tube(
        pulse_point(-0.638, -0.051, 0.088),
        pulse_point(-0.528, -0.051, 0.088),
        0.008,
        0.009,
        7,
        MINT,
    );
    geo.tube(
        pulse_point(-0.63, -0.027, 0.106),
        pulse_point(-0.557, -0.027, 0.106),
        0.005,
        0.003,
        6,
        WHITE,
    );
    geo.tube(
        pulse_point(-0.649, -0.067, 0.065),
        pulse_point(-0.514, -0.067, 0.065),
        0.003,
        0.004,
        6,
        DEEP,
    );
    for step in 0..3 {
        let depth = -0.589 + step as f32 * 0.022;
        geo.ell(
            pulse_point(depth, -0.04, 0.1),
            [0.006, 0.005, 0.007],
            5,
            3,
            if step == 2 { WHITE } else { MINT },
        );
    }
    for side in SIDES {
        let rail = |depth: f32, reach: f32, up: f32| pulse_point(depth, side * reach, up);
        shell(
            geo,
            BEVEL,
            &[
                (rail(-0.681, 0.071, 0.003), 0.018, 0.034, TEAL),
                (rail(-0.652, 0.081, 0.006), 0.026, 0.043, ICE),
                (rail(-0.561, 0.087, 0.006), 0.027, 0.044, WHITE),
                (rail(-0.521, 0.089, 0.014), 0.03, 0.051, ICE),
                (rail(-0.497, 0.087, 0.01), 0.027, 0.047, NAVY),
            ],
            INK,
        );
        geo.tube(
            rail(-0.662, 0.087, 0.045),
            rail(-0.515, 0.093, 0.056),
            0.01,
            0.012,
            6,
            CORAL,
        );
        if side < 0. {
            geo.tube(
                rail(-0.632, 0.082, 0.049),
                rail(-0.541, 0.087, 0.056),
                0.009,
                0.009,
                6,
                ORANGE,
            );
        }
    }
}

fn pip_stamp(geo: &mut Geo, [cx, cy, cz]: Point) {
    let stamp = |offset: f32, rise: f32, layer: f32| [cx + offset, cy + rise, cz + layer * 0.0006];
    for side in SIDES {
        dot(geo, stamp(0.026 * side, 0.015, 1.), 0.011, 0.011, COCOA);
        dot(geo, stamp(0.026 * side, 0.015, 2.), 0.007, 0.007, CREAM);
    }
    mark(
        geo,
        stamp(0., -0.002, 3.),
        0.033,
        0.028,
        oval::<16>(),
        COCOA,
    );
    mark(
        geo,
        stamp(0., -0.002, 4.),
        0.031,
        0.026,
        oval::<16>(),
        HONEY,
    );
    for side in SIDES {
        dot(geo, stamp(side * 0.013, 0.002, 5.), 0.0044, 0.0065, INK);
        dot(
            geo,
            stamp(side * 0.013 - 0.001, 0.004, 6.),
            0.0016,
            0.0018,
            WHITE,
        );
        dot(geo, stamp(side * 0.009, -0.012, 7.), 0.014, 0.011, MILK);
        dot(geo, stamp(side * 0.024, -0.005, 8.), 0.004, 0.0025, CORAL);
    }
    mark(geo, stamp(0., -0.008, 9.), 0.006, 0.005, oval::<6>(), INK);
    mark(geo, stamp(0., 0.02, 10.), 0.024, 0.013, BEVEL, RED);
    mark(geo, stamp(-0.006, 0.014, 11.), 0.031, 0.003, BEVEL, ORANGE);
    mark(geo, stamp(0., 0.024, 12.), 0.004, 0.005, oval::<4>(), MILK);
}

fn pulse_case(geo: &mut Geo) {
    shell(
        geo,
        FAIRING,
        &[
            pulse_ring(-0.533, 0.101, 0.077, INK),
            pulse_ring(-0.509, 0.113, 0.099, TEAL),
            pulse_ring(-0.498, 0.119, 0.108, SURF),
            pulse_ring(-0.481, 0.121, 0.111, NAVY),
            pulse_ring(-0.467, 0.126, 0.113, ICE),
            pulse_ring(-0.418, 0.122, 0.108, WHITE),
            pulse_ring(-0.399, 0.111, 0.093, ICE),
            pulse_ring(-0.387, 0.096, 0.08, NAVY),
        ],
        INK,
    );
    let plate = |depth: f32, radius: f32, tint: u32| {
        (pulse_point(depth, -0.013, 0.058), radius, radius, tint)
    };
    shell(
        geo,
        oval::<14>(),
        &[
            plate(-0.433, 0.065, NAVY),
            plate(-0.403, 0.069, TEAL),
            plate(-0.387, 0.066, INK),
            plate(-0.378, 0.06, CORAL),
            plate(-0.375, 0.055, ORANGE),
            plate(-0.372, 0.048, MILK),
        ],
        TEAL,
    );
    pip_stamp(geo, pulse_point(-0.372, -0.013, 0.058));
    for side in SIDES {
        shell(
            geo,
            BEVEL,
            &[
                (pulse_point(-0.563, side * 0.089, 0.011), 0.021, 0.03, RED),
                (
                    pulse_point(-0.496, side * 0.113, 0.013),
                    0.023,
                    0.044,
                    CORAL,
                ),
                (
                    pulse_point(-0.446, side * 0.118, 0.015),
                    0.022,
                    0.044,
                    ORANGE,
                ),
                (pulse_point(-0.424, side * 0.109, 0.011), 0.018, 0.031, RED),
            ],
            INK,
        );
    }
    let pin = |radius: f32| pulse_point(-0.465, -radius, 0.017);
    geo.tube(pin(0.134), pin(0.142), 0.022, 0.021, 8, INK);
    geo.tube(pin(0.142), pin(0.145), 0.014, 0.012, 6, STEEL);
    for index in 0..3 {
        let offset = -0.041 + index as f32 * 0.031;
        geo.block(
            pulse_point(-0.451, offset, 0.112),
            [0.024, 0.007, 0.029],
            [0.18, 0., 0.],
            INK,
        );
        geo.block(
            pulse_point(-0.451, offset, 0.116),
            [0.016, 0.004, 0.021],
            [0.18, 0., 0.],
            if index == 0 { LEMON } else { MINT },
        );
    }
}

fn gloves(geo: &mut Geo) {
    curl::<9>(
        geo,
        &[
            ([-0.022, -0.449, -0.424], 0.092, DEEP),
            ([0.009, -0.361, -0.553], 0.082, TEAL),
            ([0.016, -0.35, -0.569], 0.085, SURF),
            ([0.02, -0.341, -0.583], 0.086, ORANGE),
            ([0.025, -0.33, -0.601], 0.08, MILK),
            ([0.031, -0.317, -0.613], 0.069, ICE),
            ([0.045, -0.297, -0.642], 0.06, INK),
            ([0.067, -0.277, -0.681], 0.07, NAVY),
            ([0.112, -0.249, -0.704], 0.063, INK),
        ],
        INK,
    );
    curl::<8>(
        geo,
        &[
            ([0.049, -0.292, -0.661], 0.042, NAVY),
            ([0.048, -0.256, -0.663], 0.037, NAVY),
            ([0.052, -0.232, -0.689], 0.035, ICE),
            ([0.058, -0.221, -0.712], 0.033, WHITE),
            ([0.069, -0.209, -0.751], 0.031, NAVY),
            ([0.083, -0.204, -0.76], 0.023, INK),
        ],
        INK,
    );
    for index in 0..3 {
        let depth = -0.743 + index as f32 * 0.043;
        geo.tube(
            [0.064, -0.253, depth],
            [0.123, -0.283, depth],
            0.026,
            0.022,
            6,
            NAVY,
        );
    }
    geo.block(
        [0.035, -0.208, -0.676],
        [0.026, 0.008, 0.026],
        [0.57, 0., 0.41],
        GOLD,
    );
    curl::<8>(
        geo,
        &[
            ([0.476, -0.314, -0.326], 0.083, TEAL),
            ([0.408, -0.235, -0.463], 0.079, TEAL),
            ([0.397, -0.226, -0.479], 0.077, ORANGE),
            ([0.384, -0.209, -0.488], 0.075, MILK),
            ([0.357, -0.195, -0.498], 0.062, INK),
            ([0.309, -0.179, -0.502], 0.05, NAVY),
        ],
        INK,
    );
    geo.ell([0.323, -0.177, -0.515], [0.031, 0.043, 0.049], 7, 3, STEEL);
}

pub fn blaster() -> Geo {
    let mut geo = Geo::new();
    pulse_bell(&mut geo);
    tide_chamber(&mut geo);
    pulse_case(&mut geo);
    gloves(&mut geo);
    geo
}
