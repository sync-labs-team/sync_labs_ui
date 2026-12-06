# Rendering policies (Rune adapter)

The policy API is an opt-in startup preference for the current Rune adapter, not a new windowing engine. The default remains Rune's automatic behavior. It does not change existing screen or component APIs. Recreate/restart the app to change the startup request; it cannot switch a running window's renderer on demand.

## Request and observe separately

```rust,no_run
use sync_labs_ui::{RenderPolicy, RenderTarget, bridge};

let plan = RenderPolicy::Cpu.plan(RenderTarget::WindowsOpaque);
let spec = rune::AppSpec::new("Example", (320., 200.), || (), |_, _| rune::el());
bridge::render_policy(rune::App::new(spec), plan).run();
```

`RenderPlan` retains `policy()`, `target()`, `startup()`, `fallback()` and `requires_cpu_surface()`. In the shell's view, query `bridge::renderer_observation(cx, plan)` and report the `RendererObservation` and `plan.status(observation)` separately from the request. The pinned Rune exposes `Cx::renderer_kind()` on Windows/Linux live windows; view invalidation follows changes in that context. `CpuPainter` means the native CPU painter; `Wgpu` may be hardware **or software**. Neither value is a scanout or frame-rate measurement. The caller must supply the actual target; for headless/checker runs supply `RenderTarget::Headless`. Rune tooling process CLI headless flags (`--snap`, `--tree`, etc.) are also detected. Explicit `App::args` or programmatic runtimes still require the actual target (do not pass a live target for a synthetic runtime).

The bridge reports `Unknown` on Web, macOS, iOS, other targets, headless and mismatched hosts rather than guessing from the preference. `bridge::on_web_gpu_fallback(app, callback)` can optionally receive a typed Web GPU failure stage and diagnostic reason. This replaces the app's existing Rune fallback callback, is ignored on native and under the Web CPU-only preference, and does not prove successful CPU rendering or presentation.

| Preference | Builder mapping | Known limitations |
|---|---|---|
| `Cpu` | `CpuFirst::Only` | Visible opaque Windows/Linux can use the CPU painter, but GPU-only effects can force handover; shared/transparent surfaces have further restrictions. Transparent Linux may use CPU only if pre-swapchain wgpu initialization fails under automatic adapter selection. Full-window Web uses Canvas2D; embedded/document pages do not honor this preference. macOS, iOS and headless ignore CPU-first. |
| `Gpu` | `CpuFirst::Off` | Requests wgpu without CPU-first. An adapter may be software, and GPU startup can fail instead of opening a CPU window. Runtime recovery is engine/platform dependent. |
| `Hybrid` | `CpuFirst::Off` plus a CPU-produced `CpuPixelSurface` in the view | CPU raster + wgpu composition is explicit and local to the surface. A wgpu observation without surface composition evidence is not a hybrid result. |
| `Auto` | `CpuFirst::Auto` | Current engine-managed startup/transition; this is not concurrent CPU/GPU composition. |

`RUNE_CPU_FIRST` or the corresponding browser global can override requested startup; the API does not mutate global settings. GPU backend/adapter selection remains Rune's responsibility. Android and other unqualified targets must be validated separately. Platform capability in this table describes the pinned engine, not a guarantee that every component/effect works on every path.

## CPU-produced pixel surface

```rust
use sync_labs_ui::{CpuPixelSurface, OpaqueRect};

let mut surface = CpuPixelSurface::new(96, 16).unwrap();
surface.draw([21, 25, 31], &[
    OpaqueRect::new(0, 4, 3, 12, [68, 181, 170]),
]).unwrap();
let preview = surface.node("sample", "Illustrative preview: one rectangle");
```

Keep the surface in application state. The existing opaque RGB core raster is framework-independent and uses integer clipping and ordered overwrite. `draw` fully repaints RGBA and publishes it through a stable Rune `Pixels::replace` handle, reusing the previous buffer when Rune can reclaim it. It does not wait for GPU upload/present. `with_rgba` reads the actual published CPU bytes, not the composited framebuffer. A new surface has a black frame; first `draw` replaces it. Dimensions are fixed, nonzero, at most 4096 per side and 4,194,304 pixels in total. Resize by creating another surface. The application's key/label gives the read-only image semantic identity; expose underlying data and interactive actions in semantic nodes, not image pixels alone.

The opt-in `draw_commands([r,g,b,a], commands)` accepts `DrawCommand::FillRect`, `PushClip` and `PopClip` with integer `PixelRect` bounds. The core validates the full list before altering the scratch bytes (balanced clip stack, maximum depth 64); malformed input leaves the published frame and generation unchanged. It uses straight RGBA8 source-over in sRGB-encoded byte-channel space, not linear-light blending or numerical parity with GPU painters. Both paths publish the same fixed-size image handle.

```rust
use sync_labs_ui::{CpuPixelSurface, DrawCommand, PixelRect};
let mut surface = CpuPixelSurface::new(8, 6).unwrap();
surface.draw_commands([0, 0, 0, 0], &[
    DrawCommand::PushClip(PixelRect::new(1, 1, 4, 3)),
    DrawCommand::FillRect {
        rect: PixelRect::new(0, 0, 8, 6),
        rgba: [255, 0, 0, 128],
    },
    DrawCommand::PopClip,
]).unwrap();
let preview = surface.node("sample", "Clipped translucent rectangle");
```

This bounded command list is not a general DisplayList or a second UI engine. It implements neither text, paths, transforms, effects nor damage tracking. The core and existing component APIs remain available in all modes; no CPUI code or dependency is used. Live-window, browser, platform and hardware qualifications require separate scene and device evidence. Source references: pinned Rune `window/cpu_first.rs`, `runtime/cx.rs`, `render/renderer_kind.rs`, `app/web.rs`, `rune-image/src/pixels.rs`.
