//! egui's pictures drawn by the processor into a buffer, for a build that takes a picture and not
//! drawing commands (PengVIn's overlay). The buffer is opaque; colours blend as egui's own
//! renderers do (premultiplied, in gamma space).

use std::collections::HashMap;

use egui::epaint::{ClippedPrimitive, ImageData, Mesh, Primitive, Vertex};
use egui::{Color32, TextureFilter, TextureId, TexturesDelta};

struct Texture {
    w: usize,
    h: usize,
    px: Vec<[u8; 4]>,
    smooth: bool,
}

impl Texture {
    fn texel(&self, x: i32, y: i32) -> [u8; 4] {
        let x = x.clamp(0, self.w as i32 - 1) as usize;
        let y = y.clamp(0, self.h as i32 - 1) as usize;
        self.px[y * self.w + x]
    }

    /// The colour at `(u, v)`, 0 to 1 over the picture, mixed from the four texels around it.
    fn at(&self, u: f32, v: f32) -> [u8; 4] {
        let (x, y) = (u * self.w as f32, v * self.h as f32);
        if !self.smooth {
            return self.texel(x.floor() as i32, y.floor() as i32);
        }
        let (x, y) = (x - 0.5, y - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (((x - x0) * 256.0) as u32, ((y - y0) * 256.0) as u32);
        let (x0, y0) = (x0 as i32, y0 as i32);
        let four = [self.texel(x0, y0), self.texel(x0 + 1, y0), self.texel(x0, y0 + 1), self.texel(x0 + 1, y0 + 1)];
        let part = [(256 - fx) * (256 - fy), fx * (256 - fy), (256 - fx) * fy, fx * fy];
        std::array::from_fn(|i| ((0..4).map(|k| u32::from(four[k][i]) * part[k]).sum::<u32>() + 0x8000 >> 16) as u8)
    }
}

#[derive(Default)]
pub struct Raster {
    textures: HashMap<TextureId, Texture>,
}

fn mul(a: u8, b: u8) -> u8 {
    let t = u32::from(a) * u32::from(b) + 128;
    ((t + (t >> 8)) >> 8) as u8
}

fn blend(to: &mut [u8], c: [u8; 4]) {
    if c[3] == 255 {
        to.copy_from_slice(&c);
    } else if c != [0; 4] {
        let keep = 255 - c[3];
        for i in 0..3 {
            to[i] = c[i].saturating_add(mul(to[i], keep));
        }
    }
}

impl Raster {
    /// Takes the pictures egui made or changed.
    pub fn take(&mut self, delta: &TexturesDelta) {
        for (id, images) in &delta.set {
            for d in images {
                let ImageData::Color(image) = &d.image;
                let [w, h] = image.resolution();
                let px = image.pixels().iter().map(Color32::to_array);
                match (d.pos, self.textures.get_mut(id)) {
                    (Some([x, y]), Some(t)) if x + w <= t.w && y + h <= t.h => {
                        for (i, p) in px.enumerate() {
                            t.px[(y + i / w) * t.w + x + i % w] = p;
                        }
                    }
                    (Some(_), _) => {}
                    (None, _) => {
                        let smooth = d.options.magnification == TextureFilter::Linear;
                        if w > 0 && h > 0 {
                            self.textures.insert(*id, Texture { w, h, px: px.collect(), smooth });
                        }
                    }
                }
            }
        }
    }

    /// Lets go of the pictures egui no longer uses, after the drawing.
    pub fn free(&mut self, mut delta: TexturesDelta) {
        for id in &delta.free {
            self.textures.remove(id);
        }
        delta.clear();
    }

    /// Draws into `out` (RGBA, `w` by `h`), all of it, over `ground`.
    pub fn draw(&self, out: &mut [u8], w: usize, h: usize, scale: f32, ground: Color32, shapes: &[ClippedPrimitive]) {
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6);
        let rows = h.div_ceil(cores).max(1);
        std::thread::scope(|s| {
            for (i, band) in out.chunks_mut(rows * w * 4).enumerate() {
                s.spawn(move || {
                    for p in band.chunks_exact_mut(4) {
                        p.copy_from_slice(&[ground.r(), ground.g(), ground.b(), 255]);
                    }
                    let mut band = Band { top: i * rows, bottom: i * rows + band.len() / (w * 4), px: band, w };
                    for shape in shapes {
                        let Primitive::Mesh(mesh) = &shape.primitive else { continue };
                        let c = shape.clip_rect;
                        let edge = |v: f32, most: usize| (v * scale).round().clamp(0.0, most as f32) as usize;
                        let clip = [edge(c.min.x, w), edge(c.min.y, h).max(band.top), edge(c.max.x, w), edge(c.max.y, h).min(band.bottom)];
                        if clip[0] < clip[2] && clip[1] < clip[3] && let Some(texture) = self.textures.get(&mesh.texture_id) {
                            band.mesh(mesh, texture, clip, scale);
                        }
                    }
                });
            }
        });
    }
}

struct Band<'a> {
    px: &'a mut [u8],
    w: usize,
    top: usize,
    bottom: usize,
}

impl Band<'_> {
    fn mesh(&mut self, mesh: &Mesh, texture: &Texture, clip: [usize; 4], scale: f32) {
        for t in mesh.indices.as_chunks::<3>().0 {
            let v = t.map(|i| mesh.vertices.get(i as usize));
            if let [Some(a), Some(b), Some(c)] = v {
                self.triangle([a, b, c], texture, clip, scale);
            }
        }
    }

    /// One triangle. A point on an edge two triangles share belongs to one of them only, so that
    /// see-through shapes show no seams.
    fn triangle(&mut self, v: [&Vertex; 3], texture: &Texture, clip: [usize; 4], scale: f32) {
        // Corners on a grid of 1/256 of a pixel, where the edges are exact.
        let grid = |p: f32| (f64::from(p * scale) * 256.0).round().clamp(-1e9, 1e9) as i64;
        let mut v = v;
        let mut p = v.map(|v| [grid(v.pos.x), grid(v.pos.y)]);
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
        if area == 0 {
            return;
        }
        if area < 0 {
            v.swap(1, 2);
            p.swap(1, 2);
        }
        let lowest = p.iter().map(|p| p[1]).min().unwrap_or(0);
        let highest = p.iter().map(|p| p[1]).max().unwrap_or(0);
        let from = lowest.div_euclid(256).max(clip[1] as i64);
        let to = (highest.div_euclid(256) + 1).min(clip[3] as i64);
        if from >= to {
            return;
        }
        // Each edge is `dx * x + dy * y + c`, 0 or more inside, over the pixels' middles.
        let edges: [[i64; 3]; 3] = std::array::from_fn(|i| {
            let (a, b) = (p[(i + 1) % 3], p[(i + 2) % 3]);
            let (dx, dy) = (a[1] - b[1], b[0] - a[0]);
            let owned = dx > 0 || (dx == 0 && dy > 0);
            let c = -(dx * a[0] + dy * a[1]) + (dx + dy) * 128 - i64::from(!owned);
            [dx * 256, dy * 256, c]
        });
        let area = area.abs() as f32;
        let flat = v[0].color == v[1].color && v[0].color == v[2].color;
        let same = v[0].uv == v[1].uv && v[0].uv == v[2].uv;
        let tint = |c: [u8; 4], t: [u8; 4]| -> [u8; 4] { std::array::from_fn(|i| mul(c[i], t[i])) };
        let whole = (flat && same).then(|| tint(v[0].color.to_array(), texture.at(v[0].uv.x, v[0].uv.y)));
        if whole == Some([0; 4]) {
            return;
        }
        let corner = v.map(|v| v.color.to_array().map(f32::from));
        for y in from..to {
            let (mut l, mut r) = (clip[0] as i64, clip[2] as i64);
            for [dx, dy, c] in edges {
                let rest = dy * y + c;
                match dx.signum() {
                    1 => l = l.max(-rest.div_euclid(dx)),
                    -1 => r = r.min(rest.div_euclid(-dx) + 1),
                    _ if rest < 0 => r = l,
                    _ => {}
                }
            }
            if l >= r {
                continue;
            }
            let at = ((y as usize - self.top) * self.w + l as usize) * 4;
            let row = &mut self.px[at..at + (r - l) as usize * 4];
            if let Some(c) = whole {
                for px in row.chunks_exact_mut(4) {
                    blend(px, c);
                }
                continue;
            }
            // How near each corner is (they add to 1), and how that changes from pixel to pixel.
            let near: [f32; 3] = std::array::from_fn(|i| (edges[i][0] * l + edges[i][1] * y + edges[i][2]) as f32 / area);
            let step: [f32; 3] = std::array::from_fn(|i| edges[i][0] as f32 / area);
            for (n, px) in row.chunks_exact_mut(4).enumerate() {
                let k: [f32; 3] = std::array::from_fn(|i| near[i] + step[i] * n as f32);
                let mix = |f: [f32; 3]| f[0] * k[0] + f[1] * k[1] + f[2] * k[2];
                let c = if flat { v[0].color.to_array() } else { std::array::from_fn(|i| (mix(corner.map(|c| c[i])) + 0.5) as u8) };
                let t = texture.at(mix(v.map(|v| v.uv.x)), mix(v.map(|v| v.uv.y)));
                blend(px, tint(c, t));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::epaint::ImageDelta;
    use egui::{ColorImage, Rect, TextureOptions, pos2};

    fn one(color: Color32, rect: Rect) -> ClippedPrimitive {
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(rect, color);
        ClippedPrimitive { clip_rect: Rect::EVERYTHING, primitive: Primitive::Mesh(mesh) }
    }

    #[test]
    fn a_box_fills_its_pixels_once_and_only_them() {
        let mut r = Raster::default();
        let mut d = TexturesDelta::default();
        d.set.entry(TextureId::default()).or_default().push(ImageDelta::full(ColorImage::filled([1, 1], Color32::WHITE), TextureOptions::LINEAR));
        r.take(&d);
        d.clear();
        let mut out = vec![0; 16 * 16 * 4];
        // Half see-through: a point drawn by both triangles would be brighter.
        let half = Color32::from_rgba_premultiplied(100, 0, 0, 128);
        r.draw(&mut out, 16, 16, 1.0, Color32::BLACK, &[one(half, Rect::from_min_max(pos2(2.0, 3.0), pos2(13.0, 11.0)))]);
        for y in 0..16 {
            for x in 0..16 {
                let inside = (2..13).contains(&x) && (3..11).contains(&y);
                assert_eq!(out[(y * 16 + x) * 4..][..4], [if inside { 100 } else { 0 }, 0, 0, 255], "{x} {y}");
            }
        }
    }

    #[test]
    fn a_picture_lands_the_right_way_up() {
        let mut r = Raster::default();
        let mut d = TexturesDelta::default();
        let four = [Color32::RED, Color32::GREEN, Color32::BLUE, Color32::WHITE];
        d.set.entry(TextureId::Managed(7)).or_default().push(ImageDelta::full(ColorImage::new([2, 2], four.to_vec()), TextureOptions::NEAREST));
        r.take(&d);
        d.clear();
        let mut mesh = Mesh::with_texture(TextureId::Managed(7));
        mesh.add_rect_with_uv(Rect::from_min_max(pos2(0.0, 0.0), pos2(8.0, 8.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        let mut out = vec![0; 8 * 8 * 4];
        r.draw(&mut out, 8, 8, 1.0, Color32::BLACK, &[ClippedPrimitive { clip_rect: Rect::EVERYTHING, primitive: Primitive::Mesh(mesh) }]);
        for (x, y, c) in [(1, 1, four[0]), (6, 1, four[1]), (1, 6, four[2]), (6, 6, four[3])] {
            assert_eq!(out[(y * 8 + x) * 4..][..4], c.to_array());
        }
    }

    #[test]
    fn the_maps_signs_have_a_drawing() {
        let ctx = egui::Context::default();
        crate::theme::fonts(&ctx, false);
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
        let mut missing = String::new();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut signs = std::collections::BTreeSet::new();
            for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/mapa")).unwrap().flatten() {
                let text = std::fs::read_to_string(file.path()).unwrap();
                let text = text.split("#[cfg(test)]").next().unwrap();
                let code = text.lines().map(|l| l.split("//").next().unwrap());
                signs.extend(code.flat_map(str::chars).filter(|c| *c > '\u{2010}' && *c != '\u{fe0f}'));
            }
            assert!(signs.len() > 10);
            for c in signs {
                let g = ui.ctx().fonts_mut(|f| f.layout_no_wrap(c.to_string(), egui::FontId::proportional(20.0), Color32::WHITE));
                if g.rows[0].glyphs[0].uv_rect.size.x == 0.0 {
                    missing.push(c);
                }
            }
        })
        .textures_delta
        .clear();
        assert_eq!(missing, "");
    }
}
