use crate::{Result, ring};
use image_webp::WebPDecoder;
use std::{collections::HashMap, f64::consts::PI, io::Cursor, time::Duration};

const TILE: i64 = 512;
const ENDPOINT: &str = "https://tiles.mapterhorn.com";

pub fn sample(lat: f64, lon: f64, zoom: f64, rotation: f64) -> Result<Vec<f64>> {
    // Zoom 12 is the top of Mapterhorn's global pyramid.
    let level = (zoom.ceil() as u32).min(12);
    let mut terrain = Terrain::new(level);
    let world = (terrain.side * TILE) as f64;
    let center_x = (lon / 360.0 + 0.5) * world;
    let center_y = (1.0 - lat.to_radians().tan().asinh() / PI) * 0.5 * world;

    let (sin, cos) = rotation.rem_euclid(360.0).to_radians().sin_cos();
    let width = world * 2.0_f64.powf(-zoom);
    let height = width * ring::BAND_WIDTH / ring::FACE_WIDTH;
    let half_span_y = (width * sin.abs() + height * cos.abs()) / 2.0;
    if center_y - half_span_y < 0.0 || center_y + half_span_y > world {
        return Err("the crop crosses the edge of Web Mercator; move it away from the pole".into());
    }

    let mut elevations = Vec::with_capacity(ring::COLUMNS * ring::ROWS);
    for col in 0..ring::COLUMNS {
        let x = width * (col as f64 / (ring::COLUMNS - 1) as f64 - 0.5);
        for row in 0..ring::ROWS {
            let y = height * (0.5 - row as f64 / (ring::ROWS - 1) as f64);
            // XYZ pixels are measured from the corner; sample at pixel centres.
            let px = center_x + x * cos - y * sin - 0.5;
            let py = center_y + x * sin + y * cos - 0.5;
            elevations.push(terrain.bilinear(px, py)?);
        }
    }
    Ok(elevations)
}

struct Terrain {
    level: u32,
    side: i64,
    agent: ureq::Agent,
    tiles: HashMap<(i64, i64), Vec<f64>>,
}

impl Terrain {
    fn new(level: u32) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into();
        Self {
            level,
            side: 1 << level,
            agent,
            tiles: HashMap::new(),
        }
    }

    fn bilinear(&mut self, x: f64, y: f64) -> Result<f64> {
        let px = x.floor() as i64;
        let py = y.floor() as i64;
        let (dx, dy) = (x - px as f64, y - py as f64);
        let top = self.pixel(px, py)? * (1.0 - dx) + self.pixel(px + 1, py)? * dx;
        let bottom = self.pixel(px, py + 1)? * (1.0 - dx) + self.pixel(px + 1, py + 1)? * dx;
        Ok(top * (1.0 - dy) + bottom * dy)
    }

    fn pixel(&mut self, x: i64, y: i64) -> Result<f64> {
        let world = self.side * TILE;
        let x = x.rem_euclid(world);
        let y = y.clamp(0, world - 1);
        let (tx, ty) = (x / TILE, y / TILE);
        let tile = match self.tiles.entry((tx, ty)) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let url = format!("{}/{}/{tx}/{ty}.webp", ENDPOINT, self.level);
                let pixels = download(&self.agent, &url)
                    .map_err(|error| format!("could not read Mapterhorn tile {url} ({error})"))?;
                entry.insert(pixels)
            }
        };
        Ok(tile[((y % TILE) * TILE + x % TILE) as usize])
    }
}

fn download(agent: &ureq::Agent, url: &str) -> Result<Vec<f64>> {
    let bytes = agent.get(url).call()?.body_mut().read_to_vec()?;
    let mut decoder = WebPDecoder::new(Cursor::new(bytes))?;
    if decoder.dimensions() != (TILE as u32, TILE as u32) {
        return Err("expected a 512 × 512 elevation tile".into());
    }

    let channels = if decoder.has_alpha() { 4 } else { 3 };
    let mut pixels = vec![0; TILE as usize * TILE as usize * channels];
    decoder.read_image(&mut pixels)?;

    // Terrarium stores metres as RGB, with a 32768 m offset.
    Ok(pixels
        .chunks_exact(channels)
        .map(|p| f64::from(p[0]) * 256.0 + f64::from(p[1]) + f64::from(p[2]) / 256.0 - 32768.0)
        .collect())
}
