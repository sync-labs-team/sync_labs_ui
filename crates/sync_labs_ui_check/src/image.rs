//! Decoded screenshot, PNG decoding and the failure crop.

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// 8-bit RGBA, row-major, `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImageError {
    Decode(String),
}

/// Any PNG to 8-bit RGBA (palette, gray, 16 bits and tRNS expanded).
pub fn decode_png(bytes: &[u8]) -> Result<Image, ImageError> {
    let err = |e: png::DecodingError| ImageError::Decode(e.to_string());
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(err)?;
    let mut buf = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or(ImageError::Decode("image too large".into()))?
    ];
    let info = reader.next_frame(&mut buf).map_err(err)?;
    let data = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .chunks(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => data
            .chunks(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Indexed => {
            return Err(ImageError::Decode("palette was not expanded".into()));
        }
    };
    Ok(Image {
        width: info.width,
        height: info.height,
        rgba,
    })
}

impl Image {
    /// PNG of the `[x, y, w, h]` pixel rectangle; it must lie inside the image (see `crop_bounds`).
    pub fn crop_png(&self, rect_px: [u32; 4]) -> Vec<u8> {
        let [x, y, w, h] = rect_px;
        let mut raw = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let start = ((row * self.width + x) * 4) as usize;
            raw.extend_from_slice(&self.rgba[start..start + (w * 4) as usize]);
        }
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().expect("header into a Vec");
        writer.write_image_data(&raw).expect("rows into a Vec");
        writer.finish().expect("finish into a Vec");
        out
    }
}

/// One axis: `[lo, hi)` in pixels, clamped to `0..limit`, at most `max` long and centred on the
/// rectangle (not on the clamped range) when it has to be cut.
fn axis(lo: f32, hi: f32, limit: u32, max: u32) -> Option<(u32, u32)> {
    let (a, b) = (
        (lo.floor().max(0.0)) as u32,
        (hi.ceil().min(limit as f32)) as u32,
    );
    if hi <= 0.0 || lo >= limit as f32 || b <= a {
        return None;
    }
    if b - a <= max {
        return Some((a, b));
    }
    let start = (((lo + hi) / 2.0) as i64 - i64::from(max / 2))
        .clamp(i64::from(a), i64::from(b - max)) as u32;
    Some((start, start + max))
}

/// The rectangle (in points) plus `margin_pt`, clamped to the image, side at most `max_px`
/// centred on the rectangle. `None` when the rectangle lies outside the image.
pub fn crop_bounds(
    img: &Image,
    rect_pt: [f32; 4],
    scale: f32,
    margin_pt: f32,
    max_px: u32,
) -> Option<[u32; 4]> {
    let [x, y, w, h] = rect_pt;
    let px = |v: f32| v * scale;
    let (x0, x1) = axis(px(x - margin_pt), px(x + w + margin_pt), img.width, max_px)?;
    let (y0, y1) = axis(px(y - margin_pt), px(y + h + margin_pt), img.height, max_px)?;
    Some([x0, y0, x1 - x0, y1 - y0])
}

/// Starting points (design section 8), kept in F2-7: none of the showcase false positives came from
/// background sampling (laudo provas/tela-f2).
pub const BG_MIN_SHARE: f32 = 0.60;
pub const CHANNEL_TOL: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Background {
    Flat { rgb: [u8; 3], share: f32 },
    Mixed { share: f32 },
}

/// Dominant colour of the rectangle (points; clipped to the image), or `None` when it misses the image.
/// Colours within `CHANNEL_TOL` per channel of a candidate count as one group; the largest group
/// wins, and it snaps to a tree fill colour within the same tolerance (D-7: GPU rounding).
pub fn background(
    img: &Image,
    rect_pt: [f32; 4],
    scale: f32,
    tree_colors: &[[u8; 3]],
) -> Option<Background> {
    let [x, y, w, h] = rect_pt;
    let (x0, x1) = axis(x * scale, (x + w) * scale, img.width, u32::MAX)?;
    let (y0, y1) = axis(y * scale, (y + h) * scale, img.height, u32::MAX)?;
    let mut counts: std::collections::HashMap<[u8; 3], u32> = std::collections::HashMap::new();
    for row in y0..y1 {
        for col in x0..x1 {
            let i = ((row * img.width + col) * 4) as usize;
            *counts
                .entry([img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]])
                .or_default() += 1;
        }
    }
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(p, q)| p.abs_diff(q) <= CHANNEL_TOL);
    let total = ((x1 - x0) * (y1 - y0)) as f32;
    let mut ranked: Vec<_> = counts.iter().map(|(c, n)| (*c, *n)).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    // shortcut: only the 32 most frequent colours are tried as group centres; text edges add many
    // rare ones, but a flat fill is always among the frequent ones. Revisit if F2-7 finds a miss.
    let (centre, members) = ranked
        .iter()
        .take(32)
        .map(|(c, _)| {
            (
                *c,
                ranked
                    .iter()
                    .filter(|(o, _)| near(*c, *o))
                    .map(|(_, n)| n)
                    .sum::<u32>(),
            )
        })
        .max_by_key(|(_, n)| *n)?;
    let share = members as f32 / total;
    if share < BG_MIN_SHARE {
        return Some(Background::Mixed { share });
    }
    let rgb = tree_colors
        .iter()
        .copied()
        .find(|t| near(centre, *t))
        .unwrap_or(centre);
    Some(Background::Flat { rgb, share })
}
