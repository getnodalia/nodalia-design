// SPDX-License-Identifier: MIT
//! A square picture in memory, and making it smaller without jagged edges.

/// A square RGBA picture, not premultiplied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    pub side: usize,
    pub rgba: Vec<u8>,
}

impl Pixels {
    /// Reads a square 8-bit RGBA PNG, which is what this crate carries. Anything else is `None`.
    pub(crate) fn decode(png: &[u8]) -> Option<Self> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(png))
            .read_info()
            .ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut rgba).ok()?;
        let square = info.width == info.height;
        let rgba8 =
            info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight;
        (square && rgba8).then_some(Self {
            side: info.width as usize,
            rgba,
        })
    }

    /// The same picture at `side` pixels: each new pixel is the average of the area it covers,
    /// weighted by opacity so clear pixels do not darken the edge.
    pub(crate) fn resized(&self, side: usize) -> Self {
        let side = side.clamp(1, 1024);
        if side == self.side {
            return self.clone();
        }
        let scale = self.side as f64 / side as f64;
        // For each new row or column, the old ones it covers and how much of each.
        let spans: Vec<Vec<(usize, f64)>> = (0..side)
            .map(|at| {
                let (from, to) = (at as f64 * scale, (at + 1) as f64 * scale);
                (from as usize..self.side.min(to.ceil() as usize))
                    .map(|old| (old, to.min(old as f64 + 1.0) - from.max(old as f64)))
                    .filter(|(_, weight)| *weight > 1e-9)
                    .collect()
            })
            .collect();
        let mut rgba = Vec::with_capacity(side * side * 4);
        for rows in &spans {
            for columns in &spans {
                let (mut sum, mut opacity, mut area) = ([0.0; 3], 0.0, 0.0);
                for (y, tall) in rows {
                    for (x, wide) in columns {
                        let at = (y * self.side + x) * 4;
                        let Some([r, g, b, a]) = self.rgba.get(at..at + 4) else {
                            continue;
                        };
                        let weight = tall * wide;
                        let shown = weight * f64::from(*a);
                        for (sum, channel) in sum.iter_mut().zip([r, g, b]) {
                            *sum += shown * f64::from(*channel);
                        }
                        opacity += shown;
                        area += weight;
                    }
                }
                let colour = sum.map(|sum| {
                    if opacity > 0.0 {
                        (sum / opacity).round() as u8
                    } else {
                        0
                    }
                });
                rgba.extend(colour);
                rgba.push(if area > 0.0 {
                    (opacity / area).round() as u8
                } else {
                    0
                });
            }
        }
        Self { side, rgba }
    }

    /// A 448 px tile on the 512 px canvas of a Linux icon, over the shadow `tools/app-icon` gives
    /// the installed ones.
    pub(crate) fn on_the_desktop(&self) -> Self {
        const SIDE: usize = 512;
        const MARGIN: usize = (SIDE - 448) / 2;
        let mut rgba = Vec::with_capacity(SIDE * SIDE * 4);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let tile = |at: usize| at.checked_sub(MARGIN).filter(|at| *at < self.side);
                let pixel = tile(y).zip(tile(x)).and_then(|(y, x)| {
                    let at = (y * self.side + x) * 4;
                    self.rgba.get(at..at + 4)
                });
                let (colour, alpha) = match pixel {
                    Some(&[r, g, b, a]) => ([r, g, b], f64::from(a) / 255.0),
                    _ => ([0; 3], 0.0),
                };
                // The shadow is black, so it only darkens where the tile is not solid.
                let below = if alpha < 1.0 { shadow(x, y) } else { 0.0 };
                let all = alpha + below * (1.0 - alpha);
                let shown = if all > 0.0 { alpha / all } else { 0.0 };
                rgba.extend(colour.map(|c| (f64::from(c) * shown).round() as u8));
                rgba.push((all * 255.0).round() as u8);
            }
        }
        Self { side: SIDE, rgba }
    }

    /// The picture as a PNG file.
    pub(crate) fn encoded(&self) -> Option<Vec<u8>> {
        let side = u32::try_from(self.side).ok()?;
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, side, side);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&self.rgba).ok()?;
        writer.finish().ok()?;
        Some(file)
    }

    /// The picture centred on a clear square of `side` pixels, premultiplied: what macOS draws in
    /// the Dock, where icons keep a margin.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn framed(&self, side: usize) -> Vec<u8> {
        let side = side.max(self.side);
        let margin = (side - self.side) / 2;
        let mut out = vec![0; side * side * 4];
        for (y, row) in self.rgba.chunks_exact((self.side * 4).max(1)).enumerate() {
            let start = ((y + margin) * side + margin) * 4;
            let Some(target) = out.get_mut(start..start + row.len()) else {
                continue;
            };
            for (new, old) in target.chunks_exact_mut(4).zip(row.chunks_exact(4)) {
                if let (&[r, g, b, a], [nr, ng, nb, na]) = (old, new) {
                    let faded = |c: u8| (u16::from(c) * u16::from(a) / 255) as u8;
                    (*nr, *ng, *nb, *na) = (faded(r), faded(g), faded(b), a);
                }
            }
        }
        out
    }
}

/// How dark the shadow of the tile is at a pixel of the 512 px canvas: rounded squares stacked 10 px
/// below it, the same ones as `document` in `tools/app-icon/apply.py`, at twice their size there.
fn shadow(x: usize, y: usize) -> f64 {
    const STACK: [(f64, f64); 7] = [
        (12.0, 0.008),
        (8.4, 0.016),
        (5.2, 0.022),
        (2.4, 0.026),
        (0.0, 0.026),
        (-2.8, 0.022),
        (-6.0, 0.02),
    ];
    // From the centre of the tile, 224 px to each side with corners of 103.
    let (dx, dy) = (
        (x as f64 + 0.5 - 256.0).abs() - 121.0,
        (y as f64 + 0.5 - 266.0).abs() - 121.0,
    );
    let outside = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 103.0;
    let light: f64 = STACK
        .iter()
        .map(|(grown, dark)| 1.0 - dark * (grown + 0.5 - outside).clamp(0.0, 1.0))
        .product();
    1.0 - light
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn picture(side: usize, pixel: impl Fn(usize, usize) -> [u8; 4]) -> Pixels {
        let rgba = (0..side * side).flat_map(|i| pixel(i % side, i / side));
        Pixels {
            side,
            rgba: rgba.collect(),
        }
    }

    #[test]
    fn a_flat_colour_stays_the_same_at_any_size() {
        let flat = picture(8, |_, _| [200, 100, 50, 255]);
        for side in [1, 3, 5, 8, 16] {
            let small = flat.resized(side);
            assert_eq!(small.side, side);
            assert_eq!(small.rgba.len(), side * side * 4);
            assert!(
                small.rgba.chunks(4).all(|p| p == [200, 100, 50, 255]),
                "{side}"
            );
        }
    }

    #[test]
    fn clear_pixels_soften_the_edge_without_darkening_it() {
        let half = picture(4, |x, _| {
            if x < 2 {
                [0, 0, 0, 0]
            } else {
                [240, 0, 0, 255]
            }
        });
        assert_eq!(half.resized(1).rgba, [240, 0, 0, 128]);
    }

    #[test]
    fn the_linux_picture_is_the_size_of_the_installed_icons() {
        let tile = crate::apps::BUZON.pixels(crate::Style::Work, 448).unwrap();
        let icon = tile.on_the_desktop();
        let alpha = |x: usize, y: usize| icon.rgba[(y * 512 + x) * 4 + 3];
        assert_eq!(icon.side, 512);
        // The tile fills 32 to 480; around it there is only the shadow, more of it below.
        assert_eq!((alpha(32, 256), alpha(479, 256)), (255, 255));
        assert!(alpha(31, 256) < 40 && alpha(480, 256) < 40);
        assert!(alpha(256, 31) < alpha(256, 480));
        assert_eq!((alpha(10, 256), alpha(256, 10), alpha(256, 505)), (0, 0, 0));
        assert_eq!(Pixels::decode(&icon.encoded().unwrap()).unwrap(), icon);
    }

    #[test]
    fn the_dock_picture_has_a_margin_and_is_premultiplied() {
        let dot = picture(2, |_, _| [200, 100, 0, 51]);
        let out = dot.framed(4);
        assert_eq!(out.len(), 64);
        assert_eq!(&out[..4], [0, 0, 0, 0]);
        assert_eq!(&out[(4 + 1) * 4..(4 + 2) * 4], [40, 20, 0, 51]);
    }

    #[test]
    fn a_file_that_is_not_one_of_ours_is_refused() {
        assert_eq!(Pixels::decode(b"not a picture"), None);
        assert_eq!(Pixels::decode(&[]), None);
    }
}
