use sync_labs_ui_core::display_list::{
    DisplayListError, DrawCommand, MAX_CLIP_DEPTH, PixelRect, raster_commands,
};
use sync_labs_ui_core::render_policy::{OpaqueRect, SurfaceError, raster_opaque};

fn rect(x: i32, y: i32, w: u32, h: u32) -> PixelRect {
    PixelRect::new(x, y, w, h)
}
fn fill(rect: PixelRect, rgba: [u8; 4]) -> DrawCommand {
    DrawCommand::FillRect { rect, rgba }
}

#[test]
fn ordered_straight_rgba_source_over_and_transparent_noop() {
    let mut out = Vec::new();
    raster_commands(
        2,
        1,
        [0, 0, 255, 255],
        &[
            fill(rect(0, 0, 2, 1), [255, 0, 0, 128]),
            fill(rect(1, 0, 1, 1), [9, 8, 7, 0]),
        ],
        &mut out,
    )
    .unwrap();
    assert_eq!(out, [128, 0, 127, 255].repeat(2));
    raster_commands(
        1,
        1,
        [17, 23, 31, 0],
        &[
            fill(rect(0, 0, 1, 1), [255, 0, 0, 128]),
            fill(rect(0, 0, 1, 1), [0, 0, 255, 128]),
        ],
        &mut out,
    )
    .unwrap();
    assert_eq!(out, [85, 0, 170, 192]);
    raster_commands(
        1,
        1,
        [7, 8, 9, 0],
        &[fill(rect(0, 0, 1, 1), [25, 1, 4, 0])],
        &mut out,
    )
    .unwrap();
    assert_eq!(out, [7, 8, 9, 0]);
    raster_commands(
        1,
        1,
        [1, 2, 3, 0],
        &[fill(rect(0, 0, 1, 1), [4, 5, 6, 255])],
        &mut out,
    )
    .unwrap();
    assert_eq!(out, [4, 5, 6, 255]);
}

#[test]
fn nested_clips_intersect_then_restore_and_extreme_bounds() {
    let mut out = Vec::new();
    let a = [10, 20, 30, 255];
    let b = [40, 50, 60, 255];
    let c = [70, 80, 90, 255];
    raster_commands(
        3,
        2,
        [0; 4],
        &[
            DrawCommand::PushClip(rect(-1, 0, 3, 2)),
            fill(rect(i32::MIN, i32::MIN, u32::MAX, u32::MAX), a),
            DrawCommand::PushClip(rect(1, -2, 9, 3)),
            fill(rect(0, 0, 3, 2), b),
            DrawCommand::PushClip(rect(i32::MAX, 0, u32::MAX, 2)),
            fill(rect(0, 0, 3, 2), c),
            DrawCommand::PopClip,
            DrawCommand::PopClip,
            fill(rect(0, 1, u32::MAX, 1), c),
            DrawCommand::PopClip,
            fill(rect(2, 1, 1, 1), b),
            fill(rect(0, 0, 0, 2), c),
        ],
        &mut out,
    )
    .unwrap();
    assert_eq!(out, [a, b, [0; 4], c, c, b].concat());
}

#[test]
fn malformed_clip_or_size_never_modifies_previous_frame() {
    let previous = vec![99, 98, 97, 96, 95];
    let mut out = previous.clone();
    let useful = fill(rect(0, 0, 1, 1), [255; 4]);
    for (commands, expected) in [
        (
            vec![useful, DrawCommand::PopClip],
            DisplayListError::ClipUnderflow,
        ),
        (
            vec![useful, DrawCommand::PushClip(rect(0, 0, 1, 1))],
            DisplayListError::ClipUnbalanced,
        ),
        (
            vec![DrawCommand::PushClip(rect(0, 0, 1, 1)); MAX_CLIP_DEPTH + 1],
            DisplayListError::ClipDepthExceeded,
        ),
    ] {
        assert_eq!(
            raster_commands(1, 1, [0; 4], &commands, &mut out),
            Err(expected)
        );
        assert_eq!(out, previous);
    }
    assert_eq!(
        raster_commands(u32::MAX, 1, [0; 4], &[], &mut out),
        Err(DisplayListError::Surface(SurfaceError::InvalidSize))
    );
    assert_eq!(out, previous);
}

#[test]
fn opaque_path_bytes_and_order_stay_exact() {
    let rects = [
        OpaqueRect::new(-1, -1, 3, 3, [9, 8, 7]),
        OpaqueRect::new(1, 1, 8, 1, [4, 5, 6]),
        OpaqueRect::new(i32::MAX, i32::MIN, u32::MAX, 2, [1, 1, 1]),
        OpaqueRect::new(0, 0, 0, 2, [2, 2, 2]),
    ];
    let commands = rects.map(|r| {
        fill(
            rect(r.x, r.y, r.width, r.height),
            [r.rgb[0], r.rgb[1], r.rgb[2], 255],
        )
    });
    let mut old = Vec::new();
    let mut new = Vec::new();
    raster_opaque(3, 2, [1, 2, 3], &rects, &mut old).unwrap();
    raster_commands(3, 2, [1, 2, 3, 255], &commands, &mut new).unwrap();
    assert_eq!(new, old);
    let capacity = new.capacity();
    raster_commands(3, 2, [0; 4], &[], &mut new).unwrap();
    assert_eq!(new, [0; 4].repeat(6));
    assert_eq!(new.capacity(), capacity);
}

#[test]
fn mixed_alpha_nested_clips_do_not_bleed() {
    let mut out = Vec::new();
    let blue = [0, 0, 255, 255];
    let red_over_blue = [128, 0, 127, 255];
    let green_over_red = [64, 128, 63, 255];
    raster_commands(
        4,
        2,
        blue,
        &[
            DrawCommand::PushClip(rect(0, 0, 3, 2)),
            fill(rect(-5, -5, 20, 20), [255, 0, 0, 128]),
            DrawCommand::PushClip(rect(1, 1, 3, 1)),
            fill(rect(0, 0, 4, 2), [0, 255, 0, 128]),
            DrawCommand::PopClip,
            DrawCommand::PopClip,
        ],
        &mut out,
    )
    .unwrap();
    assert_eq!(
        out,
        [
            red_over_blue,
            red_over_blue,
            red_over_blue,
            blue,
            red_over_blue,
            green_over_red,
            green_over_red,
            blue,
        ]
        .concat()
    );
}

#[test]
fn maximum_balanced_clip_depth_is_accepted() {
    let mut commands = vec![DrawCommand::PushClip(rect(0, 0, 1, 1)); MAX_CLIP_DEPTH];
    commands.push(fill(rect(0, 0, 2, 1), [255; 4]));
    commands.extend(std::iter::repeat_n(DrawCommand::PopClip, MAX_CLIP_DEPTH));
    let mut out = Vec::new();
    raster_commands(2, 1, [0; 4], &commands, &mut out).unwrap();
    assert_eq!(out, [255, 255, 255, 255, 0, 0, 0, 0]);
}
