//! Rendering preferences and a bounded, framework-neutral opaque RGBA primitive.
//!
//! The policy is a request, not proof of a physical GPU or a presented frame.

/// Application-selected rendering policy. Existing Rune defaults remain automatic.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum RenderPolicy {
    /// Prefer the CPU painter; desktop effects may force a handover to wgpu.
    Cpu,
    /// Request the wgpu path without CPU-first startup.
    Gpu,
    /// Request wgpu composition with an explicit, CPU-generated pixel surface.
    Hybrid,
    /// Let the engine choose its startup and handover path.
    #[default]
    Auto,
}

/// Which GPU class a plan asks for. The core only records the request; it applies nothing.
/// `sync_labs_ui_rune::bridge::render_policy` forwards [`GpuPower::HighPerformance`] to Rune's
/// `App::gpu_power_preference` and does nothing for [`GpuPower::Default`]. It is a request: Rune
/// lets the user's `WGPU_ADAPTER_NAME` and `WGPU_POWER_PREF` win, and the platform decides what
/// is available. Without that bridge call the value has no effect.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum GpuPower {
    /// The engine's own choice (unchanged behaviour). On Windows Rune takes the GPU driving the
    /// primary display, which on a hybrid laptop is usually the integrated, low-power one.
    #[default]
    Default,
    /// Ask for the high-performance GPU (usually the discrete card on a hybrid laptop).
    HighPerformance,
}

/// The actual host/surface the application intends to use, not a simulated capability probe.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum RenderTarget {
    /// Visible opaque Windows window.
    WindowsOpaque,
    /// Transparent Windows window (ordinary window, not an opt-in overlay).
    WindowsTransparent,
    /// Visible opaque Linux window.
    LinuxOpaque,
    /// Visible transparent Linux window.
    LinuxTransparent,
    /// Web application occupying the whole window.
    WebFullWindow,
    /// Web document or inline canvas.
    WebEmbedded,
    /// macOS window.
    MacOs,
    /// iOS window; this is not a mobile qualification claim.
    Ios,
    /// Offscreen/headless run; no claim about the live renderer.
    Headless,
    /// Unqualified platform or surface (including Android).
    Other,
}

/// Startup instruction for the current engine adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderStartup {
    /// Prefer the native CPU painter or full-window 2D canvas.
    CpuFirst,
    /// Skip CPU-first startup; request wgpu (hardware or software).
    WgpuFirst,
    /// Engine-managed startup (existing default).
    Automatic,
}

/// Known platform constraint/fallback contract. Not a runtime capability query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderFallback {
    /// Opaque desktop CPU may hand over if an effect requires wgpu or a GPU already exists.
    DesktopMayHandover,
    /// Transparent Linux starts on wgpu, with conditional pre-swapchain CPU fallback.
    LinuxTransparentConditional,
    /// Full-window Web CPU preference uses the 2D canvas only.
    WebCanvasOnly,
    /// The requested CPU-first preference does not apply to this target.
    CpuPreferenceUnavailable,
    /// wgpu requested; CPU-first startup is off and GPU startup failure may prevent launch.
    /// A software wgpu device is also possible; runtime recovery is engine/platform dependent.
    WgpuRequested,
    /// Engine-managed startup/transition, not simultaneous CPU/GPU composition.
    EngineManaged,
    /// Target not qualified by this contract.
    Unqualified,
}

/// Renderer reported by a *live* host context where supported. Not a scanout or hardware probe.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RendererObservation {
    /// No reliable observation for the supplied target.
    #[default]
    Unknown,
    /// The host reports Rune's CPU painter.
    CpuPainter,
    /// The host reports wgpu; physical GPU vs software adapter remains unknown.
    Wgpu,
}

/// Browser GPU failure stage, reported only if the current engine delivers a fallback event.
/// The event does not prove that a viable CPU frame was presented.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WebGpuFailureStage {
    /// Adapter/device/surface/pipeline initialization failed.
    Init,
    /// Primary renderer shader or pipeline rejected.
    Shader,
    /// GPU handover deadline exceeded.
    HandoverTimeout,
    /// Device loss/recovery exhausted.
    DeviceLost,
    /// A new engine failure stage that this adapter does not know.
    Other,
}

/// Whether an actual renderer observation matches the requested policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreferenceStatus {
    /// No reliable observation.
    Unknown,
    /// Observed the requested painter/compositor path, not hardware or scanout proof.
    RequestedPath,
    /// Observed a different path (fallback, override, handover or unsupported preference).
    DifferentPath,
    /// Automatic selection observed; this alone is not hybrid evidence.
    AutomaticPath,
    /// Observed wgpu, but still need evidence of the explicit CPU surface being composited.
    HybridSurfaceEvidenceNeeded,
}

/// A startup request with the known target-specific fallback contract.
///
/// ```
/// use sync_labs_ui_core::render_policy::{RenderPolicy, RenderTarget, RendererObservation, PreferenceStatus};
/// let plan = RenderPolicy::Cpu.plan(RenderTarget::WindowsOpaque);
/// assert_eq!(plan.status(RendererObservation::Unknown), PreferenceStatus::Unknown);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RenderPlan {
    policy: RenderPolicy,
    target: RenderTarget,
    startup: RenderStartup,
    fallback: RenderFallback,
    gpu_power: GpuPower,
}

impl RenderPolicy {
    /// Plan an implementation on the current Rune adapter for the specified target.
    /// The caller must identify its actual surface (including headless) honestly.
    /// Engine environment overrides can change the resulting path; observe rather than infer it.
    pub const fn plan(self, target: RenderTarget) -> RenderPlan {
        let startup = match self {
            Self::Cpu => RenderStartup::CpuFirst,
            Self::Gpu | Self::Hybrid => RenderStartup::WgpuFirst,
            Self::Auto => RenderStartup::Automatic,
        };
        let fallback = match (self, target) {
            (_, RenderTarget::Other) => RenderFallback::Unqualified,
            (Self::Cpu, RenderTarget::WindowsOpaque | RenderTarget::LinuxOpaque) => {
                RenderFallback::DesktopMayHandover
            }
            (Self::Cpu, RenderTarget::LinuxTransparent) => {
                RenderFallback::LinuxTransparentConditional
            }
            (Self::Cpu, RenderTarget::WebFullWindow) => RenderFallback::WebCanvasOnly,
            (Self::Cpu, _) => RenderFallback::CpuPreferenceUnavailable,
            (Self::Gpu | Self::Hybrid, _) => RenderFallback::WgpuRequested,
            (Self::Auto, _) => RenderFallback::EngineManaged,
        };
        RenderPlan {
            policy: self,
            target,
            startup,
            fallback,
            gpu_power: GpuPower::Default,
        }
    }
}

impl RenderPlan {
    /// Original request.
    pub const fn policy(self) -> RenderPolicy {
        self.policy
    }
    /// Declared target.
    pub const fn target(self) -> RenderTarget {
        self.target
    }
    /// Engine startup request.
    pub const fn startup(self) -> RenderStartup {
        self.startup
    }
    /// Known constraint/fallback behavior for this request.
    pub const fn fallback(self) -> RenderFallback {
        self.fallback
    }
    /// Requested GPU power preference; [`GpuPower::Default`] unless set.
    pub const fn gpu_power(self) -> GpuPower {
        self.gpu_power
    }
    /// The same plan with `gpu_power` recorded. It takes effect only through the shell's
    /// `bridge::render_policy`; the core does not apply it.
    pub const fn with_gpu_power(mut self, gpu_power: GpuPower) -> Self {
        self.gpu_power = gpu_power;
        self
    }
    /// Hybrid is opt-in per CPU-generated pixel surface, not an alias for a wgpu window.
    pub const fn requires_cpu_surface(self) -> bool {
        matches!(self.policy, RenderPolicy::Hybrid)
    }
    /// Compare the observed host path to the request. Unknown remains unknown.
    pub const fn status(self, observation: RendererObservation) -> PreferenceStatus {
        match (self.policy, observation) {
            (_, RendererObservation::Unknown) => PreferenceStatus::Unknown,
            (RenderPolicy::Auto, _) => PreferenceStatus::AutomaticPath,
            (RenderPolicy::Cpu, RendererObservation::CpuPainter)
            | (RenderPolicy::Gpu, RendererObservation::Wgpu) => PreferenceStatus::RequestedPath,
            (RenderPolicy::Hybrid, RendererObservation::Wgpu) => {
                PreferenceStatus::HybridSurfaceEvidenceNeeded
            }
            _ => PreferenceStatus::DifferentPath,
        }
    }
}

/// An opaque, integer, axis-aligned CPU drawing command. Coordinates are in pixels.
/// Negative origins clip to the surface; later rectangles overwrite earlier ones.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpaqueRect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width (zero draws nothing).
    pub width: u32,
    /// Height (zero draws nothing).
    pub height: u32,
    /// RGB bytes (alpha is always 255).
    pub rgb: [u8; 3],
}
impl OpaqueRect {
    /// Construct an opaque rectangle in pixel coordinates.
    pub const fn new(x: i32, y: i32, width: u32, height: u32, rgb: [u8; 3]) -> Self {
        Self {
            x,
            y,
            width,
            height,
            rgb,
        }
    }
}

/// Maximum width or height of this deliberately bounded CPU surface.
pub const MAX_SURFACE_DIMENSION: u32 = 4096;
/// Maximum pixel count (one 16 MiB RGBA buffer).
pub const MAX_SURFACE_PIXELS: usize = 4 * 1024 * 1024;

/// Failure before a new CPU pixel frame is committed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurfaceError {
    /// Zero, overflowing or larger than the documented surface bound.
    InvalidSize,
    /// Could not reserve the bounded buffer.
    Allocation,
}
impl std::fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize => f.write_str("invalid or oversized CPU pixel surface"),
            Self::Allocation => f.write_str("could not allocate CPU pixel surface"),
        }
    }
}
impl std::error::Error for SurfaceError {}

/// Validate a nonzero bounded surface and return its exact byte length.
pub fn surface_byte_len(width: u32, height: u32) -> Result<usize, SurfaceError> {
    if width == 0 || height == 0 || width > MAX_SURFACE_DIMENSION || height > MAX_SURFACE_DIMENSION
    {
        return Err(SurfaceError::InvalidSize);
    }
    let pixels = width as usize * height as usize;
    if pixels > MAX_SURFACE_PIXELS {
        return Err(SurfaceError::InvalidSize);
    }
    Ok(pixels * 4)
}

/// Fully repaint an opaque RGBA frame on the CPU, reusing `out`'s allocation when possible.
///
/// Bounds are clipped with widened arithmetic; zero-area/fully clipped commands draw nothing.
/// Invalid size/allocation failures leave the previous output bytes untouched. This is intentionally
/// limited to opaque rectangles: no alpha blending, paths, text, transforms, or partial damage.
pub fn raster_opaque(
    width: u32,
    height: u32,
    background: [u8; 3],
    rects: &[OpaqueRect],
    out: &mut Vec<u8>,
) -> Result<(), SurfaceError> {
    use crate::display_list::{Bounds, PixelRect, clear_frame, paint_rect};
    let len = surface_byte_len(width, height)?;
    let [r, g, b] = background;
    clear_frame(out, len, [r, g, b, 255])?;
    let stride = width as usize * 4;
    let surface = Bounds::surface(width, height);
    for rect in rects {
        let [r, g, b] = rect.rgb;
        let bounds = surface.intersect(PixelRect::new(rect.x, rect.y, rect.width, rect.height));
        paint_rect(out, stride, bounds, [r, g, b, 255]);
    }
    Ok(())
}
