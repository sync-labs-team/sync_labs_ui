//! What the modal layers share (Sheet, CommandPalette, and the Dialog of L16): the scrim, the
//! modal wiring (Rune `El::modal_tx`: Escape and a press outside dismiss, focus trapped) and the
//! focus going back to the opener (`El::focus_return`).
use crate::theme::{colour, spring};
use crate::{Icon, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// Modal shadow (command-palette-2.html and sheet-2.html, option 2,
/// `.modal{box-shadow:0 0 0 2px var(--sep),0 12px 30px #0003}`): not a token.
pub(crate) const MODAL_SHADOW: [tok::ShadowLayer; 2] = [
    tok::ShadowLayer {
        x: 0.,
        y: 0.,
        blur: 0.,
        spread: 2.,
        color: tok::ShadowColor::Token("sep"),
    },
    tok::ShadowLayer {
        x: 0.,
        y: 12.,
        blur: 30.,
        spread: 0.,
        color: tok::ShadowColor::Color(tok::Rgba(0, 0, 0, 51)),
    },
];

/// The X of the panel's and the notification's close: drawn in the accepted HTMLs (v5:363), not
/// one of the ten R0 icons, so it stays inside the crate.
pub(crate) static FECHAR: Icon = Icon::new(
    "fechar",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"><path d="M6 6l12 12M18 6 6 18"/></g>"#,
);

/// The app's close, shared by the modal and the close button.
pub(crate) type Closer<S> = Rc<dyn Fn(&mut S, &mut Tx<'_>)>;

/// The scrim over the whole window in `fill`: fades on `SPRING.glide` (at once under reduced
/// motion), deaf to the reader. Presses on it fall outside the modal, which dismisses.
pub(crate) fn scrim(key: String, fill: tok::Rgba, reduced: bool) -> r::El {
    let fade = if reduced {
        r::Transition::none()
    } else {
        let glide = spring(tok::SPRING.glide);
        r::Transition::opacity().springs(r::SpringPair::new(glide, glide))
    };
    r::el()
        .key(key)
        .absolute(0., 0.)
        .w_full()
        .h_full()
        .fill(colour(fill))
        .transition(fade)
        .a11y_hidden()
}

/// `panel` as a modal: Escape and a press outside call `close`, focus stays inside, and when it
/// goes focus returns to `opener` (with the ring when a key closed it, as a browser's
/// `:focus-visible` after Escape; see [`back`]).
pub(crate) fn modal<S: 'static>(panel: r::El, opener: Option<String>, close: Closer<S>) -> r::El {
    let to = opener.clone();
    let panel = panel.modal_tx(true, move |s: &mut S, tx| {
        close(s, &mut Tx::new(tx));
        back(&mut Tx::new(tx), to.as_deref());
    });
    match opener {
        Some(o) => panel.focus_return(o),
        None => panel,
    }
}

/// Focus back on `opener` after a close: the ring on when a key closed it.
pub(crate) fn back(tx: &mut Tx<'_>, opener: Option<&str>) {
    if let Some(o) = opener {
        let ring = tx.by_keys();
        tx.focus_ring(o, ring);
    }
}

/// The round close button (32, `fill`, the X in `text2`), keyed `key`, named `label`.
pub(crate) fn close_button(
    key: String,
    label: String,
    size: f32,
    glyph: f32,
    q: &crate::Tone,
) -> r::El {
    r::row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(size, size)
        .radius(tok::RADIUS.pill)
        .fill(colour(q.fill))
        .center()
        .child(
            r::icon(FECHAR.rune_icon(), glyph)
                .color(colour(q.text2))
                .a11y_hidden(),
        )
}
