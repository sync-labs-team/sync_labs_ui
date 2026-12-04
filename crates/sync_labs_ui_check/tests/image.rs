use sync_labs_ui_check::{Image, crop_bounds, decode_png};

fn encode(
    w: u32,
    h: u32,
    color: png::ColorType,
    depth: png::BitDepth,
    data: &[u8],
    palette: Option<&[u8]>,
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(color);
    enc.set_depth(depth);
    if let Some(p) = palette {
        enc.set_palette(p.to_vec());
    }
    let mut wr = enc.write_header().unwrap();
    wr.write_image_data(data).unwrap();
    wr.finish().unwrap();
    out
}

#[test]
fn decodes_palette_gray_and_16bit() {
    let pal = encode(
        2,
        1,
        png::ColorType::Indexed,
        png::BitDepth::Eight,
        &[1, 0],
        Some(&[1, 2, 3, 10, 20, 30]),
    );
    assert_eq!(
        decode_png(&pal).unwrap().rgba,
        vec![10, 20, 30, 255, 1, 2, 3, 255]
    );
    let gray = encode(
        2,
        1,
        png::ColorType::Grayscale,
        png::BitDepth::Eight,
        &[7, 200],
        None,
    );
    assert_eq!(
        decode_png(&gray).unwrap().rgba,
        vec![7, 7, 7, 255, 200, 200, 200, 255]
    );
    let deep = encode(
        1,
        1,
        png::ColorType::Rgb,
        png::BitDepth::Sixteen,
        &[0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc],
        None,
    );
    let img = decode_png(&deep).unwrap();
    assert_eq!(
        (img.width, img.height, img.rgba),
        (1, 1, vec![0x12, 0x56, 0x9a, 255])
    );
    assert!(decode_png(b"not a png").is_err());
}

fn blank(w: u32, h: u32) -> Image {
    Image {
        width: w,
        height: h,
        rgba: vec![255; (w * h * 4) as usize],
    }
}

#[test]
fn crop_is_clamped_and_limited() {
    let img = blank(1280, 800);
    // x negative: clamped to the image (margin 8 pt added on every side, scale 1)
    assert_eq!(
        crop_bounds(&img, [-20.0, 10.0, 50.0, 20.0], 1.0, 8.0, 512),
        Some([0, 2, 38, 36])
    );
    assert_eq!(
        crop_bounds(&img, [2000.0, 10.0, 50.0, 20.0], 1.0, 8.0, 512),
        None
    );
    assert_eq!(
        crop_bounds(&img, [-900.0, 10.0, 50.0, 20.0], 1.0, 8.0, 512),
        None
    );
    // 2000 px rectangle: side 512 centred on it
    let big = blank(4000, 4000);
    let [x, y, w, h] = crop_bounds(&big, [1000.0, 1000.0, 2000.0, 2000.0], 1.0, 8.0, 512).unwrap();
    assert_eq!((w, h), (512, 512));
    assert_eq!((x, y), (1744, 1744));
    // scale 2 doubles the pixel size
    let [_, _, w, _] = crop_bounds(&big, [100.0, 100.0, 50.0, 20.0], 2.0, 0.0, 512).unwrap();
    assert_eq!(w, 100);
    let r = crop_bounds(&img, [-20.0, 10.0, 50.0, 20.0], 1.0, 8.0, 512).unwrap();
    let back = decode_png(&img.crop_png(r)).unwrap();
    assert_eq!((back.width, back.height), (r[2], r[3]));
    assert_eq!(back.rgba.len(), (r[2] * r[3] * 4) as usize);
}
