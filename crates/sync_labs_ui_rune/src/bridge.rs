use crate::{Ctx, Node, Tx};
use rune as r;
pub fn el(n: Node) -> r::El {
    n.el
}
/// Wrap an application-owned Rune element for composition in a facade container.
///
/// This is an explicit engine-coupled escape hatch, not a portable facade primitive.
/// The element retains its Rune state bindings, semantic properties and actions.
/// Configure any native-only text spans (including strike-through) before wrapping:
/// the facade does not infer its own text-length metadata from a raw Rune element.
///
/// ```
/// use sync_labs_ui_rune::{bridge, col};
/// let raw = rune::text("App-owned content").key("custom");
/// let _mixed = col().child(bridge::node(raw));
/// ```
pub fn node(el: r::El) -> Node {
    Node::from_el(el)
}

/// Convert a neutral sRGB design-token color for raw Rune composition.
///
/// Uses the same conversion as the facade, including alpha.
pub fn color(value: sync_labs_ui_tokens::Rgba) -> r::Color {
    crate::theme::colour(value)
}

/// Convert a neutral typography token for raw Rune composition.
pub fn text_style(value: sync_labs_ui_tokens::Text) -> r::TextStyle {
    crate::theme::text_style(value)
}

/// Convert a neutral motion token for raw Rune composition.
pub const fn spring(value: sync_labs_ui_tokens::SpringSpec) -> r::Spring {
    crate::theme::spring(value)
}

pub fn ctx<S>(cx: &r::Cx<S>) -> Ctx {
    Ctx {
        system_dark: cx.system_dark(),
        reduced_motion: cx.is_reduced_motion(),
        reduced_transparency: cx.system_reduced_transparency(),
        increased_contrast: cx.system_increased_contrast(),
    }
}
pub fn tx(tx: &mut r::Tx) -> Tx<'_> {
    Tx::new(tx)
}

/// Apply an explicit startup preference to a Rune application shell. This leaves existing app
/// configuration unchanged except `cpu_first`. The engine may override the preference via its
/// environment settings or platform restrictions, and GPU startup can fail. Observe the context
/// rather than treating the builder as evidence of the renderer. Choose the actual target when
/// constructing the plan, including headless mode when invoking the checker.
///
/// For [`crate::GpuPower::HighPerformance`] this also calls Rune's `App::gpu_power_preference`
/// (process-wide, applied when Rune next picks an adapter). Rune applies it after
/// `WGPU_ADAPTER_NAME` and `WGPU_POWER_PREF`, so a user's own variable wins, and a translucent
/// window may still move to a GPU that composites alpha. [`crate::GpuPower::Default`] makes no call.
///
/// ```no_run
/// use sync_labs_ui_rune::{RenderPolicy, RenderTarget, bridge};
/// let spec = rune::AppSpec::new("Demo", (320., 200.), || (), |_, _| rune::el());
/// let plan = RenderPolicy::Cpu.plan(RenderTarget::WindowsOpaque);
/// bridge::render_policy(rune::App::new(spec), plan).run();
/// ```
pub fn render_policy<S: 'static>(app: r::App<S>, plan: crate::RenderPlan) -> r::App<S> {
    use crate::RenderStartup;
    let app = app.cpu_first(match plan.startup() {
        RenderStartup::CpuFirst => r::CpuFirst::Only,
        RenderStartup::WgpuFirst => r::CpuFirst::Off,
        RenderStartup::Automatic => r::CpuFirst::Auto,
    });
    match gpu_power_preference(plan) {
        Some(preference) => app.gpu_power_preference(preference),
        None => app,
    }
}

/// The Rune power class `plan` asks for, or `None` for [`crate::GpuPower::Default`], which
/// leaves Rune's own choice untouched. [`render_policy`] passes `Some` to
/// `App::gpu_power_preference`.
const fn gpu_power_preference(plan: crate::RenderPlan) -> Option<r::wgpu::PowerPreference> {
    match plan.gpu_power() {
        crate::GpuPower::Default => None,
        crate::GpuPower::HighPerformance => Some(r::wgpu::PowerPreference::HighPerformance),
    }
}

/// Query Rune's per-window renderer kind during a live native Windows/Linux view.
/// Reading the context subscribes the view to renderer-kind changes (such as desktop handover).
/// The wgpu path can be backed by a hardware or software adapter; this is not scanout evidence.
///
/// The caller must supply a plan for the **actual live surface**; for checker/headless runs use
/// `RenderTarget::Headless`. Rune tooling process CLI headless flags are also detected, but
/// explicit `App::args` or programmatic runtimes still require the actual target. The pinned Rune
/// defaults the context to Gpu in headless and does
/// not update that field for web Canvas2D startup, so other targets or a mismatched host return
/// Unknown. No process-global one-shot launch marks, warmup, or requested mode are used.
pub fn renderer_observation<S>(
    cx: &r::Cx<S>,
    plan: crate::RenderPlan,
) -> crate::RendererObservation {
    observation_from_kind(plan, r::tooling::is_headless(), cx.renderer_kind())
}

fn observation_from_kind(
    plan: crate::RenderPlan,
    cli_headless: bool,
    kind: r::RendererKind,
) -> crate::RendererObservation {
    use crate::{RenderTarget, RendererObservation};
    if cli_headless {
        return RendererObservation::Unknown;
    }
    let target_matches = match plan.target() {
        RenderTarget::WindowsOpaque | RenderTarget::WindowsTransparent => {
            cfg!(target_os = "windows")
        }
        RenderTarget::LinuxOpaque | RenderTarget::LinuxTransparent => cfg!(target_os = "linux"),
        _ => false,
    };
    if !target_matches {
        return RendererObservation::Unknown;
    }
    if kind.is_cpu() {
        RendererObservation::CpuPainter
    } else if kind.is_gpu() {
        RendererObservation::Wgpu
    } else {
        RendererObservation::Unknown
    }
}

/// Install an optional browser GPU-fallback notification on the Rune app shell. It replaces
/// any prior `on_gpu_fallback` callback on this app. Native hosts do not emit this event.
/// The callback is failure diagnostics, not a successful CPU presentation or backend probe.
/// The engine owns the reason text; callers decide whether it is appropriate to display/log.
pub fn on_web_gpu_fallback<S: 'static>(
    app: r::App<S>,
    mut notify: impl FnMut(crate::WebGpuFailureStage, &str) + 'static,
) -> r::App<S> {
    app.on_gpu_fallback(move |event| notify(web_failure_stage(event.stage()), event.reason()))
}

fn web_failure_stage(stage: r::GpuFallbackStage) -> crate::WebGpuFailureStage {
    use crate::WebGpuFailureStage as Stage;
    match stage {
        r::GpuFallbackStage::Init => Stage::Init,
        r::GpuFallbackStage::Shader => Stage::Shader,
        r::GpuFallbackStage::HandoverTimeout => Stage::HandoverTimeout,
        r::GpuFallbackStage::DeviceLost => Stage::DeviceLost,
        _ => Stage::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_policy_headless_cli_guard() {
        use crate::{RenderPolicy, RenderTarget, RendererObservation};
        let target = if cfg!(target_os = "windows") {
            RenderTarget::WindowsOpaque
        } else {
            RenderTarget::LinuxOpaque
        };
        let plan = RenderPolicy::Cpu.plan(target);
        for kind in [r::RendererKind::Cpu, r::RendererKind::Gpu] {
            assert_eq!(
                observation_from_kind(plan, true, kind),
                RendererObservation::Unknown
            );
        }
    }

    #[test]
    fn gpu_power_reaches_rune_only_when_requested() {
        use crate::{GpuPower, RenderPolicy, RenderTarget};
        let plan = RenderPolicy::Gpu.plan(RenderTarget::WindowsOpaque);
        assert_eq!(gpu_power_preference(plan), None);
        assert_eq!(
            gpu_power_preference(plan.with_gpu_power(GpuPower::HighPerformance)),
            Some(r::wgpu::PowerPreference::HighPerformance)
        );
    }

    #[test]
    fn render_policy_web_fallback_stage_mapping() {
        use crate::WebGpuFailureStage as Stage;
        assert_eq!(web_failure_stage(r::GpuFallbackStage::Init), Stage::Init);
        assert_eq!(
            web_failure_stage(r::GpuFallbackStage::Shader),
            Stage::Shader
        );
        assert_eq!(
            web_failure_stage(r::GpuFallbackStage::HandoverTimeout),
            Stage::HandoverTimeout
        );
        assert_eq!(
            web_failure_stage(r::GpuFallbackStage::DeviceLost),
            Stage::DeviceLost
        );
    }
}
