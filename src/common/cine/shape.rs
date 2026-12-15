//! Geometry for effects: points along the shapes a boss draws with particles. Pure maths, so
//! it's tested here and costs no host calls. Angles in radians; "flat" vectors are `[x, z]`.
use std::f64::consts::TAU;

use crate::common::rng::Rng;

pub type P = [f64; 3];

pub fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn lerp(a: P, b: P, t: f64) -> P {
    add(a, scale(sub(b, a), t))
}

pub fn len(a: P) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

pub fn norm(a: P) -> P {
    let l = len(a);
    if l < 1e-9 { [0.0, 0.0, 0.0] } else { scale(a, 1.0 / l) }
}

pub fn up(at: P, dy: f64) -> P {
    [at[0], at[1] + dy, at[2]]
}

/// Flat distance (ignoring height).
pub fn flat_distance(a: P, b: P) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The flat unit direction from `a` to `b` (`[0, 1]` when they're on top of each other).
pub fn flat_dir(a: P, b: P) -> [f64; 2] {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let l = (dx * dx + dz * dz).sqrt();
    if l < 1e-6 { [0.0, 1.0] } else { [dx / l, dz / l] }
}

/// `dir` turned by `angle` (counter-clockwise seen from above).
pub fn turn(dir: [f64; 2], angle: f64) -> [f64; 2] {
    let (s, c) = angle.sin_cos();
    [dir[0] * c - dir[1] * s, dir[0] * s + dir[1] * c]
}

/// `at` moved `d` blocks along flat `dir`.
pub fn ahead(at: P, dir: [f64; 2], d: f64) -> P {
    [at[0] + dir[0] * d, at[1], at[2] + dir[1] * d]
}

/// Minecraft yaw (degrees) facing along flat `dir`.
pub fn yaw_of(dir: [f64; 2]) -> f32 {
    (-dir[0]).atan2(dir[1]).to_degrees() as f32
}

/// `n` points on a flat circle.
pub fn ring(center: P, radius: f64, n: usize, phase: f64) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = phase + i as f64 / n.max(1) as f64 * TAU;
            [center[0] + radius * a.cos(), center[1], center[2] + radius * a.sin()]
        })
        .collect()
}

/// `n` points on a flat arc around `center` of `radius`, centred on flat `dir`, `width`
/// radians wide.
pub fn arc(center: P, radius: f64, dir: [f64; 2], width: f64, n: usize) -> Vec<P> {
    let base = dir[1].atan2(dir[0]);
    let steps = n.max(2) - 1;
    (0..=steps)
        .map(|i| {
            let a = base - width / 2.0 + width * i as f64 / steps as f64;
            [center[0] + radius * a.cos(), center[1], center[2] + radius * a.sin()]
        })
        .collect()
}

/// `n` points on the segment, ends included.
pub fn line(from: P, to: P, n: usize) -> Vec<P> {
    let steps = n.max(2) - 1;
    (0..=steps).map(|i| lerp(from, to, i as f64 / steps as f64)).collect()
}

/// The outline of a flat rectangle from `from` along `dir`, `length` long and `half` wide each
/// side: `per_side` points on each long side, `per_end` on each end.
pub fn strip(from: P, dir: [f64; 2], length: f64, half: f64, per_side: usize, per_end: usize) -> Vec<P> {
    let side = [-dir[1] * half, dir[0] * half];
    let shift = |p: P, k: f64| [p[0] + side[0] * k, p[1], p[2] + side[1] * k];
    let tip = ahead(from, dir, length);
    let mut points = line(shift(from, 1.0), shift(tip, 1.0), per_side);
    points.extend(line(shift(from, -1.0), shift(tip, -1.0), per_side));
    points.extend(line(shift(from, 1.0), shift(from, -1.0), per_end));
    points.extend(line(shift(tip, 1.0), shift(tip, -1.0), per_end));
    points
}

/// The outline of a flat cone (a wedge) from `apex` along `dir`: two edges and the far arc.
pub fn wedge(apex: P, dir: [f64; 2], reach: f64, width: f64, n: usize) -> Vec<P> {
    let left = turn(dir, width / 2.0);
    let right = turn(dir, -width / 2.0);
    let mut points = line(apex, ahead(apex, left, reach), n / 3 + 2);
    points.extend(line(apex, ahead(apex, right, reach), n / 3 + 2));
    points.extend(arc(apex, reach, dir, width, n / 3 + 3));
    points
}

/// A rising helix around `center`: `turns` turns over `height`, `n` points.
pub fn helix(center: P, radius: f64, height: f64, turns: f64, phase: f64, n: usize) -> Vec<P> {
    let steps = n.max(2) - 1;
    (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            let a = phase + t * turns * TAU;
            [center[0] + radius * a.cos(), center[1] + t * height, center[2] + radius * a.sin()]
        })
        .collect()
}

/// `n` points spread evenly over a sphere (a Fibonacci lattice).
pub fn sphere(center: P, radius: f64, n: usize) -> Vec<P> {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    (0..n)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / n.max(1) as f64;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let a = golden * i as f64;
            [center[0] + radius * r * a.cos(), center[1] + radius * y, center[2] + radius * r * a.sin()]
        })
        .collect()
}

/// A jagged crack from `from` to `to`: `n` points, each knocked sideways by up to `jag`.
pub fn crack(from: P, to: P, n: usize, jag: f64, rng: &mut Rng) -> Vec<P> {
    let dir = flat_dir(from, to);
    let side = [-dir[1], dir[0]];
    let steps = n.max(2) - 1;
    (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            let p = lerp(from, to, t);
            let k = if i == 0 || i == steps { 0.0 } else { rng.range(-jag, jag) };
            [p[0] + side[0] * k, p[1], p[2] + side[1] * k]
        })
        .collect()
}

/// A random point in a flat disc (uniform over its area).
pub fn in_disc(center: P, radius: f64, rng: &mut Rng) -> P {
    let r = radius * rng.unit().sqrt();
    let a = rng.unit() * TAU;
    [center[0] + r * a.cos(), center[1], center[2] + r * a.sin()]
}

/// A quaternion turning by `angle` around the unit `axis`, as display entities take it
/// (`[x, y, z, w]`).
pub fn quat(axis: [f32; 3], angle: f32) -> [f32; 4] {
    let (s, c) = (angle / 2.0).sin_cos();
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}

/// `a` then `b` (Hamilton product `b * a`).
pub fn quat_then(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        bw * ax + bx * aw + by * az - bz * ay,
        bw * ay - bx * az + by * aw + bz * ax,
        bw * az + bx * ay - by * ax + bz * aw,
        bw * aw - bx * ax - by * ay - bz * az,
    ]
}

/// Smooth start and stop, 0 to 1.
pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Slow start, sudden end: a strike's fall.
pub fn ease_in(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t
}

/// Sudden start, slow end: a blast's spread.
pub fn ease_out(t: f64) -> f64 {
    let t = 1.0 - t.clamp(0.0, 1.0);
    1.0 - t * t * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn rings_and_arcs_sit_on_their_radius() {
        for p in ring([1.0, 64.0, -2.0], 3.0, 12, 0.3) {
            assert!(near(flat_distance(p, [1.0, 64.0, -2.0]), 3.0));
        }
        let pts = arc([0.0; 3], 5.0, [1.0, 0.0], 1.0, 9);
        assert_eq!(pts.len(), 9);
        assert!(near(pts[4][0], 5.0) && near(pts[4][2], 0.0), "centred on its direction");
    }

    #[test]
    fn turning_and_yaw_agree_with_minecraft() {
        let d = turn([1.0, 0.0], std::f64::consts::FRAC_PI_2);
        assert!(near(d[0], 0.0) && near(d[1], 1.0));
        // Minecraft: yaw 0 faces +z, yaw 90 faces -x.
        assert!((yaw_of([0.0, 1.0]) - 0.0).abs() < 1e-4);
        assert!((yaw_of([-1.0, 0.0]) - 90.0).abs() < 1e-4);
    }

    #[test]
    fn spheres_and_helices_stay_on_their_surface() {
        for p in sphere([0.0; 3], 2.0, 40) {
            assert!(near(len(p), 2.0));
        }
        let h = helix([0.0; 3], 1.0, 4.0, 2.0, 0.0, 9);
        assert!(near(h[0][1], 0.0) && near(h[8][1], 4.0));
    }

    #[test]
    fn a_crack_keeps_its_ends() {
        let mut rng = Rng::new(3);
        let c = crack([0.0; 3], [10.0, 0.0, 0.0], 8, 1.0, &mut rng);
        assert_eq!(c[0], [0.0; 3]);
        assert_eq!(c[7], [10.0, 0.0, 0.0]);
    }

    #[test]
    fn quaternions_compose() {
        let a = quat([0.0, 1.0, 0.0], 1.0);
        let b = quat([0.0, 1.0, 0.0], 0.5);
        let ab = quat_then(a, b);
        let whole = quat([0.0, 1.0, 0.0], 1.5);
        for i in 0..4 {
            assert!((ab[i] - whole[i]).abs() < 1e-5);
        }
    }

    #[test]
    fn easing_runs_zero_to_one() {
        for f in [ease, ease_in, ease_out] {
            assert!(near(f(0.0), 0.0) && near(f(1.0), 1.0));
        }
    }
}
