//! Explicit native offscreen GPU composition proof, not a window or presentation benchmark.
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
    use rune::{Color, Cx, El, Env, Runtime, el};
    use std::path::PathBuf;
    use sync_labs_ui_rune::{CpuPixelSurface, DisplayListError, DrawCommand, PixelRect, bridge};

    const W: u32 = 12;
    const H: u32 = 8;
    type State = (CpuPixelSurface, &'static str);
    fn view(s: &State, _: &mut Cx<State>) -> El {
        el().size(W as f32, H as f32)
            .fill(Color {
                r: 0.,
                g: 0.,
                b: 1.,
                a: 1.,
            })
            .child(bridge::el(s.0.node("surface", s.1)).absolute(2., 1.))
    }
    fn fill(rect: PixelRect, rgba: [u8; 4]) -> DrawCommand {
        DrawCommand::FillRect { rect, rgba }
    }
    fn commands(x: i32) -> [DrawCommand; 6] {
        [
            DrawCommand::PushClip(PixelRect::new(x, 1, 3, 3)),
            fill(PixelRect::new(0, 0, 8, 6), [255, 0, 0, 128]),
            DrawCommand::PushClip(PixelRect::new(x + 1, 2, 1, 1)),
            fill(PixelRect::new(0, 0, 8, 6), [0, 255, 0, 255]),
            DrawCommand::PopClip,
            DrawCommand::PopClip,
        ]
    }
    fn expected(x: usize, y: usize, clip_x: usize) -> [u8; 4] {
        // Absolute image origin (2,1) + independent clip geometry.
        if x == clip_x + 3 && y == 3 {
            [0, 255, 0, 255]
        } else if (clip_x + 2..clip_x + 5).contains(&x) && (2..5).contains(&y) {
            [128, 0, 127, 255]
        } else {
            [0, 0, 255, 255]
        }
    }
    fn assert_pixels(pixels: &[u8], clip_x: usize) {
        assert_eq!(pixels.len(), (W * H * 4) as usize);
        for (i, px) in pixels.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (i % W as usize, i / W as usize);
            let want = expected(x, y, clip_x);
            assert!(
                px.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1),
                "pixel at ({x},{y}) = {px:?}; expected {want:?}"
            );
        }
    }
    let mut args = std::env::args_os().skip(1);
    let out = PathBuf::from(args.next().expect("provide a new output directory"));
    assert!(args.next().is_none());
    std::fs::create_dir(&out).expect("output directory must be new");
    let mut surface = CpuPixelSurface::new(8, 6).unwrap();
    surface
        .draw_commands([17, 23, 31, 0], &commands(1))
        .unwrap();
    let mut rt = Runtime::new(
        (surface, "Initial preview"),
        view,
        (W as f32, H as f32),
        Env::new(true, 1.),
    );
    let gpu = Gpu::headless(); // Fail closed if no adapter, never skip.
    println!("adapter {:?}", gpu.adapter.get_info());
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, W, H);
    let mut capture = |rt: &mut Runtime<State>, file: &str| {
        rt.frame(0.);
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, rt);
        let pixels = target.read(&gpu.device);
        write_png(&out.join(format!("{file}.png")), W, H, &pixels).unwrap();
        std::fs::write(out.join(format!("{file}.rgba")), &pixels).unwrap();
        std::fs::write(
            out.join(format!("{file}.json")),
            serde_json::to_vec_pretty(&rt.accessibility_json()).unwrap(),
        )
        .unwrap();
        pixels
    };
    let initial = capture(&mut rt, "initial");
    assert_pixels(&initial, 1);
    rt.update(|s, _| {
        s.0.draw_commands([17, 23, 31, 0], &commands(4)).unwrap();
        s.1 = "Updated preview";
    });
    let updated = capture(&mut rt, "updated");
    assert_pixels(&updated, 4);
    assert_ne!(initial, updated);
    let bytes = rt.state.0.with_rgba(|_, _, p| p.to_vec()).unwrap();
    let before = rt.accessibility_json();
    rt.update(|s, _| {
        assert_eq!(
            s.0.draw_commands(
                [255; 4],
                &[
                    fill(PixelRect::new(0, 0, 8, 6), [255; 4]),
                    DrawCommand::PopClip,
                ]
            ),
            Err(DisplayListError::ClipUnderflow)
        );
    });
    assert_eq!(rt.state.0.with_rgba(|_, _, p| p.to_vec()), Some(bytes));
    let unchanged = capture(&mut rt, "invalid");
    assert_eq!(updated, unchanged);
    assert_eq!(rt.accessibility_json(), before);
    println!("PASS 3 frames, 96 pixels each, independent RGBA oracle, invalid unchanged");
}

#[cfg(target_arch = "wasm32")]
fn main() {}
