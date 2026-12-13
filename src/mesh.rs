use glam::{EulerRot, Mat3, Vec3};
use raylib_sys as rl;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

type Point = [f32; 3];

#[derive(Default)]
pub struct Geo {
    data: Vec<[f32; 9]>,
}

impl Geo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.data.len() / 3
    }

    fn face(&mut self, points: &[Vec3], color: u32) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        let rgb = channels(color);
        for index in 2..points.len() {
            for point in [points[0], points[index - 1], points[index]] {
                self.data.push([
                    point.x, point.y, point.z, normal.x, normal.y, normal.z, rgb[0], rgb[1], rgb[2],
                ]);
            }
        }
    }

    pub fn tri(&mut self, first: Point, second: Point, third: Point, rgb: u32) {
        self.face(&[first.into(), second.into(), third.into()], rgb);
    }

    pub fn quad(&mut self, first: Point, second: Point, third: Point, last: Point, rgb: u32) {
        self.face(
            &[first.into(), second.into(), third.into(), last.into()],
            rgb,
        );
    }

    pub fn box3(&mut self, center: Point, size: Point, rgb: u32) {
        self.block(center, size, [0.0; 3], rgb);
    }

    pub fn block(&mut self, center: Point, size: Point, rotation: Point, rgb: u32) {
        let matrix = Mat3::from_euler(EulerRot::ZYX, rotation[2], rotation[1], rotation[0]);
        let half = (matrix * Mat3::from_diagonal(Vec3::from(size) * 0.5))
            .to_cols_array_2d()
            .map(Vec3::from);
        for axis in 0..3 {
            for side in [-1., 1.] {
                let mid = Vec3::from(center) + half[axis] * side;
                let right = half[(axis + 1) % 3] * side;
                let up = half[(axis + 2) % 3];
                self.face(
                    &[
                        mid - right - up,
                        mid + right - up,
                        mid + right + up,
                        mid - right + up,
                    ],
                    rgb,
                );
            }
        }
    }

    pub fn ell(&mut self, center: Point, radii: Point, sides: usize, rings: usize, rgb: u32) {
        let point = |side: usize, ring: usize| {
            let (sine, cosine) = (TAU * (side % sides) as f32 / sides as f32).sin_cos();
            let (elevation, radial) = (PI * ring as f32 / rings as f32 - FRAC_PI_2).sin_cos();
            let radial = radial.max(0.);
            Vec3::from(center)
                + Vec3::from(radii) * Vec3::new(cosine * radial, elevation, sine * radial)
        };
        for side in 0..sides {
            for ring in 0..rings {
                let face = [
                    point(side, ring),
                    point(side, ring + 1),
                    point(side + 1, ring + 1),
                    point(side + 1, ring),
                ];
                if ring == 0 {
                    self.face(&face[..3], rgb);
                } else if ring + 1 == rings {
                    self.face(&[face[0], face[1], face[3]], rgb);
                } else {
                    self.face(&face, rgb);
                }
            }
        }
    }

    pub fn tube(&mut self, from: Point, to: Point, base: f32, top: f32, sides: usize, rgb: u32) {
        let (from, to) = (Vec3::from(from), Vec3::from(to));
        let Some(axis) = (to - from).try_normalize() else {
            return;
        };
        let right = axis
            .cross(if axis.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y })
            .normalize();
        let up = axis.cross(right);
        let spoke = |index: usize| {
            let (sine, cosine) = (TAU * (index % sides) as f32 / sides as f32).sin_cos();
            right * cosine + up * sine
        };
        for side in 0..sides {
            let (start, end) = (spoke(side), spoke(side + 1));
            let (first, second, last, third) = (
                from + start * base,
                from + end * base,
                to + start * top,
                to + end * top,
            );
            if base > 0. {
                self.face(&[first, second, third], rgb);
            }
            if top > 0. {
                self.face(&[first, third, last], rgb);
            }
            if side > 0 && side + 1 < sides {
                if base > 0. {
                    self.face(&[from + right * base, second, first], rgb);
                }
                if top > 0. {
                    self.face(&[to + right * top, last, third], rgb);
                }
            }
        }
    }
}

pub fn channels(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 255u32) as f32 / 255.)
}

pub struct Shape {
    array: u32,
    buffer: u32,
    vertices: i32,
}

impl Shape {
    pub unsafe fn upload(geo: Geo) -> Self {
        let array = rl::rlLoadVertexArray();
        let vertices = geo.count() as i32 * 3;
        rl::rlEnableVertexArray(array);
        let buffer = rl::rlLoadVertexBuffer(geo.data.as_ptr().cast(), vertices * 36, false);
        Self::attributes();
        rl::rlDisableVertexArray();
        rl::rlDisableVertexBuffer();
        Self {
            array,
            buffer,
            vertices,
        }
    }

    unsafe fn attributes() {
        for (attr, offset) in [(0, 0), (2, 12), (3, 24)] {
            rl::rlSetVertexAttribute(attr, 3, rl::RL_FLOAT as i32, false, 36, offset);
            rl::rlEnableVertexAttribute(attr);
        }
    }

    pub unsafe fn draw(&self) -> usize {
        if !rl::rlEnableVertexArray(self.array) {
            rl::rlEnableVertexBuffer(self.buffer);
            Self::attributes();
        }
        rl::rlDrawVertexArray(0, self.vertices);
        self.vertices as usize / 3
    }
}

impl Drop for Shape {
    fn drop(&mut self) {
        unsafe {
            rl::rlUnloadVertexArray(self.array);
            rl::rlUnloadVertexBuffer(self.buffer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_surfaces_face_outward() {
        let mut geometry = Geo::new();
        geometry.block([0.; 3], [1.; 3], [0.3, 0.6, 0.1], 0);
        geometry.ell([0.; 3], [0.8, 1., 1.5], 8, 5, 0);
        geometry.tube([0., 0., -1.], [0., 0., 1.], 0.7, 0.6, 8, 0);
        for vertex in geometry.data {
            assert!(vertex[0] * vertex[3] + vertex[1] * vertex[4] + vertex[2] * vertex[5] > 0.);
        }
    }
}
