use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Freshness, Node, StatusKind, StatusPill, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_tokens as tok;
type Pick = Rc<dyn for<'b> Fn(InstrumentCard<'b>) -> InstrumentCard<'b>>;

/// App-provided context. All values, including change/direction and timestamps, are strings or
/// status metadata supplied by the app; no value, availability or freshness is inferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuoteItem {
    pub id: String,
    pub label: String,
    pub category: String,
    pub primary: Option<String>,
    pub secondary: Option<String>,
    pub change: Option<String>,
    pub direction: Option<StatusKind>,
    pub source: Option<String>,
    pub observed_at: Option<String>,
    pub freshness: Freshness,
}
impl QuoteItem {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        category: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            category: category.into(),
            primary: None,
            secondary: None,
            change: None,
            direction: None,
            source: None,
            observed_at: None,
            freshness: Freshness::Missing,
        }
    }
    pub fn primary(mut self, v: Option<String>) -> Self {
        self.primary = v;
        self
    }
    pub fn secondary(mut self, v: Option<String>) -> Self {
        self.secondary = v;
        self
    }
    pub fn change(mut self, v: Option<String>, direction: Option<StatusKind>) -> Self {
        self.change = v;
        self.direction = direction;
        self
    }
    pub fn origin(mut self, source: Option<String>, observed_at: Option<String>) -> Self {
        self.source = source;
        self.observed_at = observed_at;
        self
    }
    pub fn freshness(mut self, v: Freshness) -> Self {
        self.freshness = v;
        self
    }
}
fn shown(v: Option<&str>) -> &str {
    v.unwrap_or("Sem dado")
}
/// A single contextual instrument card. It uses the same representation as QuoteStrip.
/// ```
/// use sync_labs_ui_rune::{InstrumentCard,QuoteItem,Theme,Accent};
/// let item=QuoteItem::new("demo","Demo A","Sample");let _=InstrumentCard::new("card",&item).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct InstrumentCard<'a> {
    key: String,
    item: &'a QuoteItem,
    selected: bool,
    pick: Option<crate::button::Act>,
}
impl<'a> InstrumentCard<'a> {
    pub fn new(key: impl Into<String>, item: &'a QuoteItem) -> Self {
        Self {
            key: key.into(),
            item,
            selected: false,
            pick: None,
        }
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let id = self.item.id.clone();
        self.pick = Some(act(move |s: &mut S, tx| f(s, id.clone(), tx)));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let item = self.item;
        let key = self.key;
        let primary = shown(item.primary.as_deref());
        let secondary = shown(item.secondary.as_deref());
        let change = shown(item.change.as_deref());
        let (prefix, direction, ink) = match item.direction {
            Some(StatusKind::Success) => ("\u{2191} ", "Alta", q.green_text),
            Some(StatusKind::Error) => ("\u{2193} ", "Queda", q.red_text),
            Some(StatusKind::Warn) => ("! ", "Aviso", q.orange),
            Some(StatusKind::Neutral) => ("", "Neutra", q.text2),
            None => ("", "Sem direcao", q.text2),
        };
        let signed = match item.direction {
            Some(StatusKind::Success) => change.trim_start().starts_with(['\u{2191}', '+']),
            Some(StatusKind::Error) => change
                .trim_start()
                .starts_with(['\u{2193}', '-', '\u{2212}']),
            Some(StatusKind::Warn) => change.trim_start().starts_with('!'),
            _ => true,
        };
        let visual_change = if signed {
            change.to_owned()
        } else {
            format!("{prefix}{change}")
        };
        let source = shown(item.source.as_deref());
        let observed = shown(item.observed_at.as_deref());
        let label = format!(
            "{}, {}, Principal: {primary}; Secundario: {secondary}; Variacao: {change}; Direcao: {direction}; {}; Fonte: {source}; Observado: {observed}",
            item.label,
            item.category,
            item.freshness.label()
        );
        let mut content = r::col()
            .w_full()
            .gap(tok::SPACE.xs)
            .child(
                r::row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .gap(tok::SPACE.xs)
                    .child(
                        r::text(item.label.clone())
                            .font(text_style(tok::TYPE.callout_strong))
                            .color(colour(q.text))
                            .wrap_anywhere()
                            .min_w(0.)
                            .shrink(),
                    )
                    .child(
                        r::text(item.category.clone())
                            .font(text_style(tok::TYPE.caption))
                            .color(colour(q.text2))
                            .wrap_anywhere()
                            .min_w(0.)
                            .shrink(),
                    ),
            )
            .child(
                r::row().w_full().child(
                    r::text(primary)
                        .key(format!("{key}-primary"))
                        .font(text_style(tok::Text {
                            tnum: true,
                            ..tok::TYPE.sheet_title
                        }))
                        .color(colour(q.text))
                        .wrap()
                        .shrink(),
                ),
            )
            .child(
                r::row().w_full().child(
                    r::text(secondary)
                        .key(format!("{key}-secondary"))
                        .font(text_style(tok::TYPE.callout))
                        .color(colour(q.text2))
                        .wrap()
                        .shrink(),
                ),
            )
            .child(
                r::text(visual_change)
                    .key(format!("{key}-change"))
                    .role("status")
                    .label("Variacao")
                    .a11y_value(format!("Variacao \u{b7} {direction} \u{b7} {change}"))
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(ink))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink(),
            )
            .child(
                StatusPill::new(format!("{key}-freshness"), "Origem", item.freshness.kind())
                    .freshness(item.freshness)
                    .build(t)
                    .el,
            );
        content = content.child(
            r::text(format!("Fonte: {source} | {observed}"))
                .font(text_style(tok::TYPE.caption))
                .color(colour(q.text2))
                .wrap(),
        );
        let mut card = r::col()
            .key(key)
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.card)
            .fill(colour(q.card))
            .child(content)
            .role("group")
            .label(label)
            .a11y_value(primary.to_owned())
            .w_full()
            .border(
                if self.selected { 2. } else { 1. },
                colour(if self.selected { q.accent_text } else { q.sep }),
            );
        if let Some(f) = self.pick {
            card = f.apply(ring(
                card.role("button")
                    .checked(self.selected)
                    .focus_selected(self.selected),
                t,
                1.,
            ))
        }
        Node::from_el(card)
    }
}
/// A wrapping context strip, with selection owned by the app. No shared/global selection.
/// ```
/// use sync_labs_ui_rune::{QuoteStrip,QuoteItem,Theme,Accent};
/// let items=[QuoteItem::new("a","Demo A","Sample")];let _=QuoteStrip::new("quotes","Quotes",&items).build(&Theme::new(false,Accent::Blue));
/// ```
/// Item author keys escape percent and hyphen in host IDs as %25 and %2D; callbacks keep the original IDs.
pub struct QuoteStrip<'a> {
    key: String,
    label: String,
    items: &'a [QuoteItem],
    selected: Option<String>,
    pick: Option<Pick>,
}
impl<'a> QuoteStrip<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, items: &'a [QuoteItem]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items,
            selected: None,
            pick: None,
        }
    }
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |card| {
            let f = f.clone();
            card.on_pick(move |s: &mut S, id, tx| f(s, id, tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text)),
            );
        let mut items = r::row().w_full().flex_wrap().gap(tok::SPACE.s);
        let mut seen = HashSet::new();
        for item in self.items {
            if item.id.is_empty() || !seen.insert(&item.id) {
                continue;
            }
            // A card ID must not also be the suffixed child key of another card.
            let encoded_id = item.id.replace('%', "%25").replace('-', "%2D");
            let mut card = InstrumentCard::new(format!("{key}-item-{encoded_id}"), item)
                .selected(self.selected.as_ref() == Some(&item.id));
            if let Some(f) = &self.pick {
                card = f(card)
            }
            items = items.child(card.build(t).el.w(180.).min_w(144.).grow(1.).shrink());
        }
        if seen.is_empty() {
            root = root.child(r::text("Sem itens").role("status").color(colour(q.text2)))
        } else {
            root = root.child(items)
        }
        Node::from_el(root)
    }
}
