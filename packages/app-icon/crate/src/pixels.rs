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
