use std::f64::consts::PI;

pub const FACE_WIDTH: f64 = 17.2;
pub const BAND_WIDTH: f64 = 6.0;
pub const COLUMNS: usize = 173;
pub const ROWS: usize = 61;

const SHOULDER: usize = 32;
const BACK: usize = 96;
const BEVEL: f64 = 0.25;
const RELIEF: f64 = 2.15;

pub struct Mesh {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[usize; 3]>,
}

pub fn ridge(diameter: f64, elevations: &[f64]) -> Mesh {
    let bore = diameter / 2.0;
    let shank = bore + 1.9;
    let table = bore + 2.45;
    let half = FACE_WIDTH / 2.0;
    let table_angle = half.atan2(table);

    let (low, high) = elevations
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &z| {
            (lo.min(z), hi.max(z))
        });
    let scale = RELIEF / (high - low).max(1.0);

    // Trace the table, the right shoulder, the round shank and the left shoulder.
    let mut outline = Vec::new();
    outline.extend((0..COLUMNS).map(|i| {
        let x = FACE_WIDTH * i as f64 / (COLUMNS - 1) as f64 - half;
        (x, table, i, 1.0)
    }));
    let shoulder = |i: usize, sign: f64, column: usize| {
        let t = i as f64 / SHOULDER as f64;
        let u = 1.0 - t;
        let handle = ((shank - half) / 2.0).min(2.0);
        let x = half + 3.0 * u * u * t * handle + (shank - half) * t * t * (3.0 - 2.0 * t);
        let z = table * u * (u * (1.0 + 2.0 * t) + 1.6 * t * t);
        let fade = (1.0 - (x.atan2(z) - table_angle) / 0.25).clamp(0.0, 1.0);
        (sign * x, z, column, fade * fade * (3.0 - 2.0 * fade))
    };
    outline.extend((1..=SHOULDER).map(|i| shoulder(i, 1.0, COLUMNS - 1)));
    outline.extend((1..BACK).map(|i| {
        let (sin, cos) = (PI * i as f64 / BACK as f64).sin_cos();
        (shank * cos, -shank * sin, 0, 0.0)
    }));
    outline.extend((1..=SHOULDER).rev().map(|i| shoulder(i, -1.0, 0)));

    // At each point, walk across the outside and back along the bore.
    // The axial coordinate becomes Z so the ring lies flat in the 3MF.
    let section = ROWS + 4;
    let mut vertices = Vec::with_capacity(outline.len() * section);
    for &(x, z, col, fade) in &outline {
        let radius = x.hypot(z);
        let point = |r: f64, across: f64| [x * r / radius, -z * r / radius, across];
        for row in 0..ROWS {
            let across = BAND_WIDTH * row as f64 / (ROWS - 1) as f64;
            let edge = across.min(BAND_WIDTH - across);
            let round = (1.0 - edge / BEVEL).max(0.0);
            let inset = BEVEL * (1.0 - (1.0 - round * round).sqrt());
            let lift = (elevations[col * ROWS + row] - low) * scale * fade;
            vertices.push(point(radius + lift - inset, across));
        }
        vertices.extend([
            point(bore + BEVEL, BAND_WIDTH),
            point(bore, BAND_WIDTH - BEVEL),
            point(bore, BEVEL),
            point(bore + BEVEL, 0.0),
        ]);
    }

    // Close both loops using the same vertices on either side of each seam.
    let mut triangles = Vec::with_capacity(vertices.len() * 2);
    for i in 0..outline.len() {
        let next = (i + 1) % outline.len();
        for j in 0..section {
            let across = (j + 1) % section;
            let (a, b) = (i * section + j, next * section + j);
            let (c, d) = (i * section + across, next * section + across);
            triangles.extend([[a, b, d], [a, d, c]]);
        }
    }
    Mesh {
        vertices,
        triangles,
    }
}
