use sync_labs_ui_core::render_policy::{
    GpuPower, OpaqueRect, PreferenceStatus, RenderFallback, RenderPolicy, RenderStartup,
    RenderTarget, RendererObservation, SurfaceError, raster_opaque,
};

#[test]
fn default_and_explicit_desktop_preferences() {
    let target = RenderTarget::WindowsOpaque;
    assert_eq!(RenderPolicy::default(), RenderPolicy::Auto);
    let distinct = [
        RenderPolicy::Cpu,
        RenderPolicy::Gpu,
        RenderPolicy::Hybrid,
        RenderPolicy::Auto,
    ]
    .map(|policy| policy.plan(target));
    assert_eq!(distinct[0].startup(), RenderStartup::CpuFirst);
    assert_eq!(distinct[0].fallback(), RenderFallback::DesktopMayHandover);
    assert_eq!(distinct[1].startup(), RenderStartup::WgpuFirst);
    assert_eq!(distinct[1].fallback(), RenderFallback::WgpuRequested);
    assert_eq!(distinct[2].startup(), RenderStartup::WgpuFirst);
    assert!(distinct[2].requires_cpu_surface());
    assert!(!distinct[1].requires_cpu_surface());
    assert_eq!(distinct[3].startup(), RenderStartup::Automatic);
    assert_eq!(distinct[3].fallback(), RenderFallback::EngineManaged);
}

#[test]
fn platform_limits_are_explicit() {
    for target in [
        RenderTarget::WindowsTransparent,
        RenderTarget::WebEmbedded,
        RenderTarget::MacOs,
        RenderTarget::Ios,
        RenderTarget::Headless,
    ] {
        assert_eq!(
            RenderPolicy::Cpu.plan(target).fallback(),
            RenderFallback::CpuPreferenceUnavailable
        );
    }
    assert_eq!(
        RenderPolicy::Cpu
            .plan(RenderTarget::LinuxTransparent)
            .fallback(),
        RenderFallback::LinuxTransparentConditional
    );
    assert_eq!(
        RenderPolicy::Cpu
            .plan(RenderTarget::WebFullWindow)
            .fallback(),
        RenderFallback::WebCanvasOnly
    );
    assert_eq!(
        RenderPolicy::Cpu.plan(RenderTarget::LinuxOpaque).fallback(),
        RenderFallback::DesktopMayHandover
    );
    assert_eq!(
        RenderPolicy::Hybrid.plan(RenderTarget::Other).fallback(),
        RenderFallback::Unqualified
    );
}

#[test]
fn observation_never_guesses_hardware_or_hybrid_composition() {
    let p = RenderPolicy::Cpu.plan(RenderTarget::WindowsOpaque);
    assert_eq!(
        p.status(RendererObservation::Unknown),
        PreferenceStatus::Unknown
    );
    assert_eq!(
        p.status(RendererObservation::CpuPainter),
        PreferenceStatus::RequestedPath
    );
    assert_eq!(
        p.status(RendererObservation::Wgpu),
        PreferenceStatus::DifferentPath
    );
    let p = RenderPolicy::Hybrid.plan(RenderTarget::WindowsOpaque);
    assert_eq!(
        p.status(RendererObservation::Wgpu),
        PreferenceStatus::HybridSurfaceEvidenceNeeded
    );
    assert_eq!(
        p.status(RendererObservation::CpuPainter),
        PreferenceStatus::DifferentPath
    );
    let p = RenderPolicy::Auto.plan(RenderTarget::WindowsOpaque);
    assert_eq!(
        p.status(RendererObservation::Wgpu),
        PreferenceStatus::AutomaticPath
    );
}

#[test]
fn opaque_rgba_clips_and_paints_in_order() {
    let mut rgba = vec![99];
    let rects = [
        OpaqueRect::new(-1, -1, 3, 3, [9, 8, 7]),
        OpaqueRect::new(1, 1, 8, 1, [4, 5, 6]),
        OpaqueRect::new(i32::MAX, i32::MIN, u32::MAX, 2, [1, 1, 1]),
        OpaqueRect::new(0, 0, 0, 2, [2, 2, 2]),
    ];
    raster_opaque(3, 2, [1, 2, 3], &rects, &mut rgba).unwrap();
    assert_eq!(
        rgba,
        [
            9, 8, 7, 255, 9, 8, 7, 255, 1, 2, 3, 255, 9, 8, 7, 255, 4, 5, 6, 255, 4, 5, 6, 255
        ]
    );
    raster_opaque(3, 2, [1, 2, 3], &[], &mut rgba).unwrap();
    assert_eq!(rgba, [1, 2, 3, 255].repeat(6));
}

#[test]
fn rejects_invalid_and_oversize_without_touching_output() {
    let mut rgba = vec![1, 2, 3];
    for (w, h) in [(0, 1), (1, 0), (u32::MAX, u32::MAX), (4096, 4096)] {
        assert_eq!(
            raster_opaque(w, h, [0; 3], &[], &mut rgba),
            Err(SurfaceError::InvalidSize)
        );
        assert_eq!(rgba, [1, 2, 3]);
    }
}

#[test]
fn gpu_power_defaults_to_engine_choice_and_is_opt_in() {
    for policy in [
        RenderPolicy::Cpu,
        RenderPolicy::Gpu,
        RenderPolicy::Hybrid,
        RenderPolicy::Auto,
    ] {
        let plan = policy.plan(RenderTarget::WindowsOpaque);
        assert_eq!(plan.gpu_power(), GpuPower::Default);
        let high = plan.with_gpu_power(GpuPower::HighPerformance);
        assert_eq!(high.gpu_power(), GpuPower::HighPerformance);
        assert_eq!(
            (high.policy(), high.startup(), high.fallback()),
            (plan.policy(), plan.startup(), plan.fallback())
        );
    }
    assert_eq!(GpuPower::default(), GpuPower::Default);
}
