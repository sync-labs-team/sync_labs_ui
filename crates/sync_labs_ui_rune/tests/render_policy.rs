use sync_labs_ui_rune::{
    CpuPixelSurface, OpaqueRect, RenderPolicy, RenderTarget, RendererObservation, bridge,
    testing::Harness,
};

#[test]
fn surface_replaces_real_pixels_and_preserves_semantic_identity() {
    let mut surface = CpuPixelSurface::new(4, 2).unwrap();
    surface
        .draw([3, 4, 5], &[OpaqueRect::new(1, 0, 2, 2, [9, 8, 7])])
        .unwrap();
    assert_eq!(surface.size(), (4, 2));
    let expected = [3, 4, 5, 255, 9, 8, 7, 255, 9, 8, 7, 255, 3, 4, 5, 255].repeat(2);
    assert_eq!(
        surface.with_rgba(|w, h, bytes| (w, h, bytes.to_vec())),
        Some((4, 2, expected))
    );
    let mut harness = Harness::new(
        surface,
        |s, _| s.node("surface", "Sample preview"),
        (200., 100.),
        false,
    );
    let first = harness.find("surface").unwrap();
    assert_eq!(first.role, "img");
    assert_eq!(first.label, "Sample preview");
    harness.update(|s, _| s.draw([6, 7, 8], &[]).unwrap());
    assert_eq!(
        harness.state().with_rgba(|_, _, bytes| bytes.to_vec()),
        Some([6, 7, 8, 255].repeat(8))
    );
    let next = harness.find("surface").unwrap();
    assert_eq!(next.key, first.key);
    assert_eq!(next.role, first.role);
    assert_eq!(next.label, first.label);
    assert_eq!(next.rect, first.rect);
    assert!(!next.focused);
}

#[test]
fn unsupported_or_headless_observations_remain_unknown() {
    let mut rt = rune::Runtime::new(
        (),
        |_, cx| {
            for target in [
                RenderTarget::Headless,
                RenderTarget::WebFullWindow,
                RenderTarget::WebEmbedded,
                RenderTarget::Other,
            ] {
                assert_eq!(
                    bridge::renderer_observation(cx, RenderPolicy::Cpu.plan(target)),
                    RendererObservation::Unknown
                );
            }
            rune::el()
        },
        (100., 100.),
        rune::Env::default(),
    );
    rt.set_renderer_kind(rune::RendererKind::Gpu);
    rt.frame(0.);
    rt.set_renderer_kind(rune::RendererKind::Cpu);
    rt.frame(0.);
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
fn actual_context_signal_maps_and_invalidates_view() {
    // Synthetic runtime signal only: this tests the bridge, not a live backend.
    let mut rt = rune::Runtime::new(
        (),
        |_, cx| {
            let target = if cfg!(target_os = "windows") {
                RenderTarget::WindowsOpaque
            } else {
                RenderTarget::LinuxOpaque
            };
            let observed = bridge::renderer_observation(cx, RenderPolicy::Cpu.plan(target));
            rune::text(format!("{observed:?}")).key("observed")
        },
        (100., 100.),
        rune::Env::default(),
    );
    rt.set_renderer_kind(rune::RendererKind::Cpu);
    rt.frame(0.);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("CpuPainter"))
    );
    rt.set_renderer_kind(rune::RendererKind::Gpu);
    rt.frame(0.);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("Wgpu"))
    );
}

#[test]
fn fallback_hook_is_opt_in_in_the_application_shell() {
    use sync_labs_ui_rune::WebGpuFailureStage;
    let plan = RenderPolicy::Auto.plan(RenderTarget::WebFullWindow);
    let spec = rune::AppSpec::new("Demo", (100., 100.), || (), |_, _| rune::el());
    let app = bridge::render_policy(rune::App::new(spec), plan);
    // Hook installation compiles on all hosts; this does not simulate a browser failure.
    let _app = bridge::on_web_gpu_fallback(app, |stage: WebGpuFailureStage, reason: &str| {
        let _ = (stage, reason);
    });
}
