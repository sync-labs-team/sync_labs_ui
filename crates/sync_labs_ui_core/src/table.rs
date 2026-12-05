//! Per-instance table presentation.
use std::collections::HashSet;
/// Row spacing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// Generous spacing.
    #[default]
    Comfortable,
    /// Compact spacing.
    Compact,
    /// Desktop dense spacing.
    Dense,
}
/// Text family choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableFont {
    /// System UI family.
    #[default]
    System,
    /// Monospace family.
    Mono,
}
/// Cell alignment; numeric columns typically end-aligned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellAlign {
    /// Leading alignment.
    #[default]
    Start,
    /// Trailing alignment.
    End,
}
/// Host schema; mandatory visibility cannot be edited away.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnSpec {
    /// Stable ID.
    pub id: String,
    /// Is visibility mandatory?
    pub mandatory: bool,
    /// Initial width.
    pub width: f32,
    /// Initial alignment.
    pub align: CellAlign,
}
impl ColumnSpec {
    /// Create a default-width column.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            mandatory: false,
            width: 120.,
            align: CellAlign::Start,
        }
    }
    /// Mark required column.
    pub fn mandatory(mut self, on: bool) -> Self {
        self.mandatory = on;
        self
    }
    /// Set default width.
    pub fn width(mut self, v: f32) -> Self {
        self.width = v;
        self
    }
    /// Set default alignment.
    pub fn align(mut self, v: CellAlign) -> Self {
        self.align = v;
        self
    }
}
/// A single instance's presentation.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnView {
    /// Column ID.
    pub id: String,
    /// Visible in this instance.
    pub visible: bool,
    /// Width in logical points.
    pub width: f32,
    /// Alignment.
    pub align: CellAlign,
}
/// Validated settings, never persisted by the library.
#[derive(Clone, Debug, PartialEq)]
pub struct TablePresentation {
    /// Row density.
    pub density: Density,
    /// Font selection.
    pub font: TableFont,
    /// Unscaled base size (10..16).
    pub base_size: u8,
    /// Percent scale (75..200).
    pub scale_pct: u16,
    /// Per-ID presentation.
    pub columns: Vec<ColumnView>,
}
impl Default for TablePresentation {
    fn default() -> Self {
        Self {
            density: Density::Comfortable,
            font: TableFont::System,
            base_size: 13,
            scale_pct: 100,
            columns: Vec::new(),
        }
    }
}
/// Request from an instance's presentation controls. Host owns the draft transaction.
#[derive(Clone, Debug, PartialEq)]
pub enum PresentationEdit {
    /// Select density.
    Density(Density),
    /// Select font family.
    Font(TableFont),
    /// Set unscaled type size.
    BaseSize(u8),
    /// Set percent scale.
    Scale(u16),
    /// Set column visibility.
    Visibility(String, bool),
    /// Set logical width.
    Width(String, f32),
    /// Set alignment.
    Align(String, CellAlign),
    /// Host commits its draft.
    Apply,
    /// Host restores applied settings.
    Cancel,
    /// Host restores defaults.
    Reset,
}
/// Invalid schema or edit; input stays unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentationError {
    /// Empty or duplicate schema/settings key.
    Duplicate,
    /// Settings refer to no schema column.
    Unknown,
    /// Required column cannot be hidden.
    Mandatory,
    /// Non-finite width.
    NonFinite,
    /// Base size outside 10..16.
    BaseSize,
    /// Scale outside 75..200.
    Scale,
    /// At least one column must remain visible in a nonempty schema.
    NoVisibleColumns,
}
impl TablePresentation {
    /// Compute effective size from base, never from the previously scaled size.
    pub fn font_size(&self) -> f32 {
        f32::from(self.base_size) * f32::from(self.scale_pct) / 100.
    }
    /// Validate atomically; widths clamp 48..640, returned columns always follow schema order.
    pub fn validated(&self, schema: &[ColumnSpec]) -> Result<Self, PresentationError> {
        let mut seen = HashSet::new();
        for c in schema {
            if c.id.is_empty() || !seen.insert(c.id.as_str()) {
                return Err(PresentationError::Duplicate);
            }
        }
        let mut views = HashSet::new();
        for c in &self.columns {
            if !views.insert(c.id.as_str()) {
                return Err(PresentationError::Duplicate);
            }
            if !seen.contains(c.id.as_str()) {
                return Err(PresentationError::Unknown);
            }
        }
        if !(10..=16).contains(&self.base_size) {
            return Err(PresentationError::BaseSize);
        }
        if !(75..=200).contains(&self.scale_pct) {
            return Err(PresentationError::Scale);
        }
        let mut result = self.clone();
        result.columns = Vec::with_capacity(schema.len());
        for spec in schema {
            let c = self
                .columns
                .iter()
                .find(|c| c.id == spec.id)
                .cloned()
                .unwrap_or(ColumnView {
                    id: spec.id.clone(),
                    visible: true,
                    width: spec.width,
                    align: spec.align,
                });
            if spec.mandatory && !c.visible {
                return Err(PresentationError::Mandatory);
            }
            if !c.width.is_finite() {
                return Err(PresentationError::NonFinite);
            }
            result.columns.push(ColumnView {
                width: c.width.clamp(48., 640.),
                ..c
            });
        }
        if !schema.is_empty() && !result.columns.iter().any(|c| c.visible) {
            return Err(PresentationError::NoVisibleColumns);
        }
        Ok(result)
    }
    /// Produce a new validated preview; apply/cancel remain host transaction decisions.
    pub fn edited(
        self,
        edit: PresentationEdit,
        schema: &[ColumnSpec],
    ) -> Result<Self, PresentationError> {
        let mut p = self.validated(schema)?;
        match edit {
            PresentationEdit::Density(v) => p.density = v,
            PresentationEdit::Font(v) => p.font = v,
            PresentationEdit::BaseSize(v) => p.base_size = v,
            PresentationEdit::Scale(v) => p.scale_pct = v,
            PresentationEdit::Visibility(id, v) => {
                p.columns
                    .iter_mut()
                    .find(|c| c.id == id)
                    .ok_or(PresentationError::Unknown)?
                    .visible = v
            }
            PresentationEdit::Width(id, v) => {
                p.columns
                    .iter_mut()
                    .find(|c| c.id == id)
                    .ok_or(PresentationError::Unknown)?
                    .width = v
            }
            PresentationEdit::Align(id, v) => {
                p.columns
                    .iter_mut()
                    .find(|c| c.id == id)
                    .ok_or(PresentationError::Unknown)?
                    .align = v
            }
            PresentationEdit::Reset => p = Self::default(),
            PresentationEdit::Apply | PresentationEdit::Cancel => {}
        }
        p.validated(schema)
    }
}
/// Optional presentation order and one leading pinned column, owned by the host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnLayout {
    /// Complete permutation of schema IDs (empty means schema order).
    pub order: Vec<String>,
    /// Leading visible column ID, if pinned.
    pub pinned_left: Option<String>,
}
/// Host-owned column layout intent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnLayoutEdit {
    /// Exchange adjacent IDs without displacing a pin.
    SwapAdjacent {
        /// Column to move.
        id: String,
        /// Immediate neighbour.
        other: String,
    },
    /// Move a visible column to the front and pin it.
    Pin(String),
    /// Remove the pin without reordering.
    Unpin,
}
/// Invalid column layout or incompatible presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnLayoutError {
    /// Presentation itself was invalid.
    Presentation(PresentationError),
    /// ID not in schema.
    Unknown,
    /// Repeated ID.
    Duplicate,
    /// Incomplete permutation.
    Missing,
    /// Pin would be hidden.
    NotVisible,
    /// Pin must remain first.
    PinNotLeading,
    /// Swap must be between adjacent IDs.
    NotAdjacent,
}
impl ColumnLayout {
    /// Validate the complete order against canonical schema and presentation.
    /// Hosts must validate presentation edits jointly before replacing a draft.
    pub fn validated(
        &self,
        schema: &[ColumnSpec],
        p: &TablePresentation,
    ) -> Result<Self, ColumnLayoutError> {
        let p = p
            .validated(schema)
            .map_err(ColumnLayoutError::Presentation)?;
        let mut l = self.clone();
        if l.order.is_empty() {
            l.order = schema.iter().map(|s| s.id.clone()).collect();
        }
        let mut seen = HashSet::new();
        for id in &l.order {
            if !schema.iter().any(|s| &s.id == id) {
                return Err(ColumnLayoutError::Unknown);
            }
            if !seen.insert(id) {
                return Err(ColumnLayoutError::Duplicate);
            }
        }
        if l.order.len() != schema.len() {
            return Err(ColumnLayoutError::Missing);
        }
        if let Some(id) = &l.pinned_left {
            let c = p
                .columns
                .iter()
                .find(|c| &c.id == id)
                .ok_or(ColumnLayoutError::Unknown)?;
            if !c.visible {
                return Err(ColumnLayoutError::NotVisible);
            }
            if l.order.first() != Some(id) {
                return Err(ColumnLayoutError::PinNotLeading);
            }
        }
        Ok(l)
    }
    /// Apply an intent atomically; caller owns draft and commit.
    pub fn edited(
        &self,
        edit: ColumnLayoutEdit,
        schema: &[ColumnSpec],
        p: &TablePresentation,
    ) -> Result<Self, ColumnLayoutError> {
        let mut l = self.validated(schema, p)?;
        let index = |id: &str| {
            l.order
                .iter()
                .position(|s| s == id)
                .ok_or(ColumnLayoutError::Unknown)
        };
        match edit {
            ColumnLayoutEdit::Pin(id) => {
                let at = index(&id)?;
                l.order.remove(at);
                l.order.insert(0, id.clone());
                l.pinned_left = Some(id);
            }
            ColumnLayoutEdit::Unpin => l.pinned_left = None,
            ColumnLayoutEdit::SwapAdjacent { id, other } => {
                let (a, b) = (index(&id)?, index(&other)?);
                if a.abs_diff(b) != 1 {
                    return Err(ColumnLayoutError::NotAdjacent);
                }
                l.order.swap(a, b);
            }
        }
        l.validated(schema, p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_base_scale_and_hiding_last_column_atomically() {
        let schema = [ColumnSpec::new("only")];
        let applied = TablePresentation::default().validated(&schema).unwrap();
        let saved = applied.clone();
        assert!(
            applied
                .clone()
                .edited(PresentationEdit::BaseSize(18), &schema)
                .is_err()
        );
        assert!(
            applied
                .clone()
                .edited(PresentationEdit::Scale(0), &schema)
                .is_err()
        );
        assert!(
            applied
                .clone()
                .edited(PresentationEdit::Visibility("only".into(), false), &schema)
                .is_err()
        );
        assert_eq!(applied, saved);
    }
    #[test]
    fn validates_atomically_and_scales_without_drift() {
        let cols = [
            ColumnSpec::new("name").mandatory(true),
            ColumnSpec::new("qty").align(CellAlign::End),
        ];
        let p = TablePresentation {
            base_size: 14,
            scale_pct: 150,
            columns: vec![ColumnView {
                id: "qty".into(),
                visible: true,
                width: 999.,
                align: CellAlign::End,
            }],
            ..TablePresentation::default()
        };
        let valid = p.validated(&cols).unwrap();
        assert_eq!(valid.font_size(), 21.);
        assert_eq!(valid.columns[1].width, 640.);
        assert_eq!(
            valid
                .clone()
                .edited(PresentationEdit::Scale(100), &cols)
                .unwrap()
                .font_size(),
            14.
        );
        assert!(
            valid
                .clone()
                .edited(PresentationEdit::Visibility("name".into(), false), &cols)
                .is_err()
        );
        assert!(
            valid
                .clone()
                .edited(PresentationEdit::Width("unknown".into(), 200.), &cols)
                .is_err()
        );
        assert!(valid.columns[0].visible);
    }
    #[test]
    fn column_layout_permutation_and_pin() {
        let schema = [
            ColumnSpec::new("sensor").mandatory(true),
            ColumnSpec::new("source"),
            ColumnSpec::new("status"),
        ];
        let p = TablePresentation::default();
        let default = ColumnLayout::default();
        assert_eq!(
            default.validated(&schema, &p).unwrap().order,
            ["sensor", "source", "status"]
        );
        let pinned = default
            .edited(ColumnLayoutEdit::Pin("status".into()), &schema, &p)
            .unwrap();
        assert_eq!(pinned.order, ["status", "sensor", "source"]);
        assert_eq!(pinned.pinned_left.as_deref(), Some("status"));
        assert!(
            pinned
                .edited(
                    ColumnLayoutEdit::SwapAdjacent {
                        id: "status".into(),
                        other: "sensor".into()
                    },
                    &schema,
                    &p
                )
                .is_err()
        );
        let swapped = pinned
            .edited(
                ColumnLayoutEdit::SwapAdjacent {
                    id: "sensor".into(),
                    other: "source".into(),
                },
                &schema,
                &p,
            )
            .unwrap();
        assert_eq!(swapped.order, ["status", "source", "sensor"]);
        assert_eq!(
            swapped
                .edited(ColumnLayoutEdit::Unpin, &schema, &p)
                .unwrap()
                .order,
            swapped.order
        );
        let hidden = p
            .clone()
            .edited(
                PresentationEdit::Visibility("status".into(), false),
                &schema,
            )
            .unwrap();
        assert!(pinned.validated(&schema, &hidden).is_err());
        for order in [
            vec!["sensor", "source"],
            vec!["sensor", "sensor", "status"],
            vec!["sensor", "source", "unknown"],
        ] {
            assert!(
                ColumnLayout {
                    order: order.into_iter().map(str::to_owned).collect(),
                    pinned_left: None
                }
                .validated(&schema, &p)
                .is_err()
            );
        }
        assert!(
            ColumnLayout {
                order: vec![],
                pinned_left: Some("status".into())
            }
            .validated(&schema, &p)
            .is_err()
        );
        assert!(default.validated(&[], &p).is_ok());
        assert_eq!(default, ColumnLayout::default());
    }
    #[test]
    fn column_layout_hidden_identity_replacement_and_schema_errors() {
        let schema = [
            ColumnSpec::new("sensor").mandatory(true),
            ColumnSpec::new("source"),
            ColumnSpec::new("status"),
        ];
        let p = TablePresentation::default();
        let layout = ColumnLayout::default()
            .edited(ColumnLayoutEdit::Pin("status".into()), &schema, &p)
            .unwrap();
        let hidden = p
            .clone()
            .edited(
                PresentationEdit::Visibility("source".into(), false),
                &schema,
            )
            .unwrap();
        let moved = layout
            .edited(
                ColumnLayoutEdit::SwapAdjacent {
                    id: "source".into(),
                    other: "sensor".into(),
                },
                &schema,
                &hidden,
            )
            .unwrap();
        assert_eq!(moved.order, ["status", "source", "sensor"]);
        assert_eq!(moved.validated(&schema, &p).unwrap().order, moved.order);
        assert_eq!(
            moved.edited(ColumnLayoutEdit::Pin("source".into()), &schema, &hidden),
            Err(ColumnLayoutError::NotVisible)
        );
        let replacement = moved
            .edited(ColumnLayoutEdit::Pin("sensor".into()), &schema, &hidden)
            .unwrap();
        assert_eq!(replacement.order, ["sensor", "status", "source"]);
        assert_eq!(replacement.pinned_left.as_deref(), Some("sensor"));
        assert_eq!(
            moved.edited(
                ColumnLayoutEdit::SwapAdjacent {
                    id: "status".into(),
                    other: "sensor".into()
                },
                &schema,
                &hidden
            ),
            Err(ColumnLayoutError::NotAdjacent)
        );
        assert_eq!(
            layout.validated(&schema[..2], &p),
            Err(ColumnLayoutError::Unknown)
        );
        assert_eq!(
            ColumnLayout {
                order: vec![],
                pinned_left: Some("missing".into())
            }
            .validated(&[], &p),
            Err(ColumnLayoutError::Unknown)
        );
        let invalid = TablePresentation { base_size: 8, ..p };
        assert_eq!(
            layout.validated(&schema, &invalid),
            Err(ColumnLayoutError::Presentation(PresentationError::BaseSize))
        );
    }
}
