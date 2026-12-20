#![forbid(unsafe_code)]

//! The Rune shell. Apps consume the neutral facade, not framework types.

mod fonts;
#[rustfmt::skip]
mod icon_catalog;
pub mod icons;
mod theme;

pub use fonts::FONTS;
pub use icons::{Ic, Icon, IconCategory, IconRole, IconSize, IconState};
pub use theme::{
    Accent, Appearance, ColorTheme, Preset, SystemAppearance, Theme, ThemeMode, ThemeSlot, Tone,
    avatar_color,
};

#[cfg(test)]
mod tests_appearance;
#[cfg(test)]
mod tests_icons;
#[cfg(test)]
mod tests_theme;

pub mod bridge;
mod edit;
mod layout;
mod node;
mod root;
pub mod testing;
#[cfg(test)]
mod tests_layout;
mod tx;
pub use edit::TextEdit;
pub use layout::{Align, Drag, Enter, LayoutDirection, Phase, Rect, Role, Side};
pub use node::{Node, col, icon, layers, row, spacer, text};
pub use root::root;
pub use tx::Tx;

mod button;
mod button_group;
mod check;
mod segmented;
mod switch;
#[cfg(test)]
mod tests_button_group;
#[cfg(test)]
mod tests_controls;
#[cfg(test)]
mod tests_group_composition;
#[cfg(test)]
mod tests_l1_v2;
#[cfg(test)]
mod tests_message_bubble;
#[cfg(test)]
mod tests_message_scroller;
#[cfg(test)]
mod tests_virtual_list;
mod toggle_group;
pub use button::Button;
pub use button_group::{ButtonGroup, GroupButton};
pub use check::{CheckBox, CheckCircle};
pub use segmented::Segmented;
pub use switch::Switch;
pub use toggle_group::{ToggleGroup, ToggleItem};

mod avatar;
mod live;
mod surface;
#[cfg(test)]
mod tests_identity;
pub use avatar::{Avatar, AvatarKind, kind_tag};
pub use live::{live_dot, live_dot_with_motion, live_strip, live_strip_with_motion};
pub use surface::Surface;

mod chip_menu;
mod editable_text;
mod input_group;
#[cfg(test)]
mod tests_fields;
#[cfg(test)]
mod tests_input_group;
#[cfg(test)]
mod tests_rune_proofs;
mod text_field;
pub use chip_menu::ChipMenu;
pub use editable_text::EditableText;
pub use input_group::InputGroup;
pub use text_field::TextField;

mod fit_grid;
mod sidebar;
#[cfg(test)]
mod tests_frame;
mod top_bar;
pub use fit_grid::FitGrid;
pub use sidebar::{Sidebar, SidebarRow, SidebarSection};
pub use top_bar::TopBar;

mod count_up;
pub(crate) mod ring;
mod roll_clock;
#[cfg(test)]
mod tests_p2_v2;
#[cfg(test)]
mod tests_today;
mod toast;
pub use count_up::CountUp;
pub use ring::{Ring, RingSize};
pub use roll_clock::{ClockSize, RollClock};
pub use toast::{Toast, toast_stack};

mod context_menu;
mod drop_zone;
mod menu_tree;
mod popover;
mod progress_bar;
#[cfg(test)]
mod tests_board;
#[cfg(test)]
mod tests_menu_tree;
pub use context_menu::{ContextMenu, MenuItem, MenuStatus};
pub use drop_zone::{DropZone, drag_copy};
pub use menu_tree::{MenuTreeItem, Menubar};
pub use popover::Popover;
pub use progress_bar::{BarSize, ProgressBar};

mod banner;
mod code_block;
mod command_palette;
mod markdown;
mod message_bubble;
mod overlay;
mod sheet;
#[cfg(test)]
mod tests_panel;
pub use banner::{Banner, BannerKind};
pub use code_block::{CodeBlock, LineMark};
pub use command_palette::{CommandPalette, PaletteRow, fold_matches};
pub use markdown::Markdown;
pub use message_bubble::{MessageBubble, MessageDelivery};
pub use sheet::Sheet;

/// The system context a screen sees. `#[non_exhaustive]`: apps read the fields and build one with
/// `Ctx::default()` and the `with_*` setters, so a new field never breaks them again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ctx {
    pub system_dark: bool,
    pub reduced_motion: bool,
    /// The system asks for less transparency (Windows without transparency effects, macOS
    /// Reduce Transparency, or `RUNE_REDUCE_TRANSPARENCY=1`): Rune drops backdrop blur.
    pub reduced_transparency: bool,
    /// The system asks for more contrast (macOS Increase Contrast, a Windows contrast theme,
    /// the Linux portal's contrast setting, or the browser's `prefers-contrast: more` /
    /// `forced-colors: active`).
    pub increased_contrast: bool,
}

impl Ctx {
    pub const fn with_system_dark(mut self, on: bool) -> Self {
        self.system_dark = on;
        self
    }
    pub const fn with_reduced_motion(mut self, on: bool) -> Self {
        self.reduced_motion = on;
        self
    }
    pub const fn with_reduced_transparency(mut self, on: bool) -> Self {
        self.reduced_transparency = on;
        self
    }
    pub const fn with_increased_contrast(mut self, on: bool) -> Self {
        self.increased_contrast = on;
        self
    }
    /// What [`Appearance::resolve`] needs from the system: its light/dark mode and contrast.
    /// ```
    /// use sync_labs_ui_rune::{Appearance, Ctx};
    /// let ctx = Ctx::default().with_system_dark(true).with_increased_contrast(true);
    /// let theme = Appearance::default().resolve(ctx.system_appearance());
    /// assert!(theme.dark());
    /// ```
    pub const fn system_appearance(&self) -> SystemAppearance {
        SystemAppearance {
            dark: self.system_dark,
            increased_contrast: self.increased_contrast,
        }
    }
}

mod swatches;
pub use swatches::Swatches;
mod tree_branch;
pub use tree_branch::{TreeBranch, tree_group};
mod dialog;
pub use dialog::Dialog;
mod navigation;
#[cfg(test)]
mod tests_navigation;
#[cfg(test)]
mod tests_p2_new;

mod date_picker;
mod field;
mod input_otp;
mod masked_field;
mod number_field;
mod select;
mod suggestion_search;
mod time_picker;
pub use date_picker::{CivilDate, DatePicker};
pub use field::{Field, Form};
pub use input_otp::{InputOtp, OtpEdit};
pub use masked_field::{Mask, MaskedField};
pub use number_field::NumberField;
pub use select::Select;
pub use suggestion_search::{ComboChoice, Combobox, SuggestionSearch};
pub use time_picker::{CivilTime, TimePicker};
mod radio_group;
mod rating;
mod slider;
mod tags;
pub use radio_group::RadioGroup;
pub use rating::Rating;
pub use slider::Slider;
pub use tags::{Tag, Tags};
#[cfg(test)]
mod tests_forms_v2;
pub use navigation::NavItem;
mod tabs;
pub use tabs::Tabs;
mod bottom_nav;
pub use bottom_nav::BottomNav;
mod stepper;
pub use stepper::{StepItem, StepStatus, Stepper};
mod org_connector;
pub use org_connector::OrgConnector;
mod pagination;
#[cfg(test)]
mod tests_org;
pub use pagination::Pagination;
mod link;
pub use link::Link;
mod breadcrumbs;
pub use breadcrumbs::{Breadcrumbs, Crumb};
mod tree;
pub use tree::{Tree, TreeLoadState, TreeNode};
mod status_pill;
#[cfg(test)]
mod tests_data_v2;
pub use status_pill::{Badge, Freshness, StatusKind, StatusPill};
mod stat;
pub use stat::{Kpi, Stat, Trend, TrendDirection};
mod chip;
pub use chip::Chip;
mod timeline;
pub use timeline::{Timeline, TimelineItem};
mod avatar_group;
pub use avatar_group::{AvatarGroup, AvatarMember};
mod divider;
pub use divider::{Divider, DividerOrientation};
mod table_controls;
pub use table_controls::{CellAddress, CellEditAction, TableCellEdit, TableFilter};
mod data_table;
pub use data_table::{
    CellAlign, Column, ColumnLayout, ColumnLayoutEdit, ColumnLayoutError, ColumnSpec, ColumnView,
    DataTable, Density, PresentationEdit, PresentationError, Row, Sort, SortDirection, TableFont,
    TablePresentation, TableState,
};
mod card_list;
pub use card_list::{CardListItem, Group, GroupedCardList};
mod board;
pub use board::{Board, BoardCard, BoardColumn, BoardInteraction};
mod graph;
pub use graph::{GraphEdge, GraphNode, GraphPan, GraphView, Viewport};
mod accordion;
#[cfg(test)]
mod tests_feedback_v2;
pub use accordion::{Accordion, Collapsible};
mod empty_state;
pub use empty_state::{EmptyState, EmptyStateKind};
mod skeleton;
pub use skeleton::{Skeleton, SkeletonVariant};
mod spinner;
pub use spinner::Spinner;
mod inline_alert;
pub use inline_alert::{InlineAlert, InlineAlertKind};
mod agenda_calendar;
pub use agenda_calendar::{AgendaCalendar, AgendaEvent, WeekStart};
mod bottom_sheet;
pub use bottom_sheet::BottomSheet;
mod confirm;
pub use confirm::ConfirmDestructive;
mod preview_wiring;
mod tooltip;
pub use tooltip::Tooltip;
mod hover_card;
pub use hover_card::HoverCard;
pub use preview_wiring::{PreviewEvent, PreviewState};
mod audio_recorder;
mod charts;
mod gauge;
mod upload;
mod virtual_list;
pub use audio_recorder::{AudioRecorder, RecorderState};
pub use charts::{
    BarChart, BarOrientation, ChartPoint, ChartSeries, DonutChart, FunnelChart, Heatmap, LineChart,
    RadarChart, RadialChart, RadialMode, SankeyChart, SankeyEdge, SankeyNode, ScatterChart,
    ScatterPoint, Sparkline,
};
pub use gauge::Gauge;
pub use upload::{Upload, UploadFile, UploadStatus};
pub use virtual_list::{VirtualList, VirtualListItem};
#[cfg(test)]
mod tests_charts_media;
#[cfg(test)]
mod tests_gauge;
#[cfg(test)]
mod tests_l3_v2;
#[cfg(test)]
mod tests_radar;
#[cfg(test)]
mod tests_scatter;

mod depth_ladder;
mod dockable_workspace;
mod event_tape;
mod interactive_series_chart;
mod quote_strip;
pub use depth_ladder::{CenterLabel, DepthLadder, DepthLevel, DepthSide, depth_columns};
pub use dockable_workspace::{
    DockTarget, DockableWorkspace, LayoutError, PanelFrame, PresetAction, ResizeHandle,
    RestoreFrame, TabMeta, WorkspaceEdit, WorkspaceLabels, WorkspaceLayout, WorkspacePreset,
    WorkspaceRect, apply_layout_edit, separate_group_member, split_adjacent, validate_layout,
    validate_preset,
};
pub use event_tape::{EventItem, EventStatus, EventTape, event_columns};
pub use interactive_series_chart::{
    ChartData, ChartLayer, ChartWindow, InteractiveSeriesChart, IntervalOption, LayerEdit,
    LayerKind, OhlcBar, PlotGesture, PlotGestureState, SeriesPoint, SupportedView, ValueScale,
    sample_at_plot_x, valid_anchors, valid_layer_anchors, valid_volume, validate_ohlc,
};
pub use quote_strip::{InstrumentCard, QuoteItem, QuoteStrip};
#[cfg(test)]
mod tests_market_ui;

#[cfg(test)]
mod tests_l2_v2;

mod render_policy;
pub use render_policy::{
    CpuPixelSurface, DisplayListError, DrawCommand, GpuPower, MAX_CLIP_DEPTH,
    MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, OpaqueRect, PixelRect, PreferenceStatus,
    RenderFallback, RenderPlan, RenderPolicy, RenderStartup, RenderTarget, RendererObservation,
    SurfaceError, WebGpuFailureStage,
};

#[cfg(test)]
mod tests_replay_gaps;

#[cfg(test)]
mod tests_datatable_virtual;

#[cfg(test)]
mod tests_datatable_filter_edit;

#[cfg(test)]
mod tests_tree_virtual_lazy;

#[cfg(test)]
mod tests_combobox_groups;

#[cfg(test)]
mod tests_column_window_probe;

#[cfg(test)]
mod tests_code_block;

#[cfg(test)]
mod tests_transfer_list;

mod transfer_list;
pub use transfer_list::{TransferItem, TransferList, TransferSide};

mod image_list;
#[cfg(test)]
mod tests_image_list;
pub use image_list::{ImageItem, ImageList};

mod carousel;
#[cfg(test)]
mod tests_carousel;
pub use carousel::{Carousel, CarouselSlide};

mod masonry;
#[cfg(test)]
mod tests_masonry;
pub use masonry::{Masonry, MasonryItem};

mod split_pane;
#[cfg(test)]
mod tests_split_pane;
pub use split_pane::{SplitAxis, SplitPane};

mod agenda_schedule;
#[cfg(test)]
mod tests_agenda_schedule;
pub use agenda_schedule::{AgendaSchedule, AgendaView, ScheduledEvent};

#[cfg(test)]
mod tests_sankey;

#[cfg(test)]
mod tests_radial;
