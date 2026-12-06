use crate::testing::{Harness, Key};
use crate::{
    Accent, Button, Ctx, Markdown, MessageBubble, MessageDelivery, Node, Theme, col, text,
};

struct State {
    delivered: bool,
    retry_disabled: bool,
    callbacks: Vec<&'static str>,
}

fn view(s: &State, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    col().w_full().gap(8.).child(
        MessageBubble::new(
            "message-a",
            "Ana",
            Markdown::new("body-a", "**Plano sintético** com conteúdo arbitrário e texto longo que deve quebrar na largura disponível.").build(&theme),
        )
        .time("09:42")
        .delivery(if s.delivered {
            MessageDelivery::Delivered
        } else {
            MessageDelivery::Failed("Amostra indisponível".into())
        })
        .action(Button::row("retry-a", "Tentar novamente — mensagem Ana")
            .disabled(s.retry_disabled)
            .on_press(|s: &mut State, _| s.callbacks.push("message-a")).build(&theme))
        .build(&theme),
    ).child(
        MessageBubble::new(
            "message-b", "Beto", text("Outra mensagem").key("body-b"),
        )
        .time("09:43")
        .delivery(MessageDelivery::Pending)
        .build(&theme),
    )
}

#[test]
fn message_bubble_host_metadata_content_and_read_only_group() {
    for (width, dark) in [(360., false), (360., true), (1280., false)] {
        let mut h = Harness::new(
            State {
                delivered: false,
                retry_disabled: false,
                callbacks: vec![],
            },
            view,
            (width, 800.),
            dark,
        );
        let a = h.find("message-a").unwrap();
        let b = h.find("message-b").unwrap();
        assert_eq!((a.role.as_str(), a.label.as_str()), ("group", "Ana"));
        assert_eq!((b.role.as_str(), b.label.as_str()), ("group", "Beto"));
        assert_ne!(a.path, b.path);
        let ax = h.a11y("message-a").unwrap();
        assert!(
            ax.get("actions")
                .is_none_or(|v| v.as_array().is_some_and(Vec::is_empty))
        );
        assert!(!h.inspect("message-a").unwrap().focusable);
        for label in [
            "Ana",
            "Beto",
            "09:42",
            "09:43",
            "Pendente",
            "Falha: Amostra indisponível",
        ] {
            assert!(h.inspect_text(label).is_some(), "visible label: {label}");
        }
        assert!(
            h.inspect("message-b")
                .unwrap()
                .description
                .unwrap_or_default()
                .contains("Pendente")
        );
        assert!(
            h.inspect("message-b")
                .unwrap()
                .description
                .unwrap_or_default()
                .contains("09:43")
        );
        let description = h
            .inspect("message-a")
            .unwrap()
            .description
            .unwrap_or_default();
        assert!(description.contains("Amostra indisponível"));
        assert!(description.contains("09:42"));
        assert!(description.contains("Falha"));
        assert!(h.inspect_text("Outra mensagem").is_some());
        let body = h.find("body-a").unwrap();
        assert!(body.path.starts_with(&a.path));
        assert_eq!(body.role, "group");
        let descendants: Vec<_> = h
            .all()
            .into_iter()
            .filter(|n| n.path.starts_with(&(body.path.clone() + "/")) && !n.text.is_empty())
            .collect();
        let words: String = descendants.iter().map(|n| n.text.as_str()).collect();
        assert!(
            words.contains("Plano sintético") && words.contains("largura disponível"),
            "{words}"
        );
        for inner in descendants {
            assert!(inner.rect.x >= body.rect.x - 0.5);
            assert!(inner.rect.x + inner.rect.w <= body.rect.x + body.rect.w + 0.5);
        }
        assert!(body.rect.x >= a.rect.x && body.rect.x + body.rect.w <= a.rect.x + a.rect.w + 0.5);
        assert!(a.rect.x + a.rect.w <= width + 0.5);
        assert!(h.state().callbacks.is_empty());

        h.update(|s, _| s.delivered = true);
        h.frame(0.);
        assert_eq!(h.find("message-a").unwrap().path, a.path);
        assert!(
            !h.inspect("message-a")
                .unwrap()
                .description
                .unwrap_or_default()
                .contains("Amostra indisponível")
        );
        assert!(h.inspect_text("Entregue").is_some());
        assert!(
            h.inspect("message-a")
                .unwrap()
                .description
                .unwrap_or_default()
                .contains("Entregue")
        );
        assert!(h.inspect_text("Pendente").is_some());
        assert!(h.state().callbacks.is_empty());
        assert_eq!(h.find("message-b").unwrap().path, b.path);
    }
}

#[test]
fn message_bubble_explicit_host_action_keyboard_and_disabled() {
    let mut h = Harness::new(
        State {
            delivered: false,
            retry_disabled: false,
            callbacks: vec![],
        },
        view,
        (360., 800.),
        false,
    );
    assert!(h.state().callbacks.is_empty());
    let action = h.find("retry-a").unwrap();
    assert_eq!(action.role, "button");
    assert_eq!(action.label, "Tentar novamente — mensagem Ana");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("retry-a").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().callbacks, ["message-a"]);
    let r = h.find("retry-a").unwrap().rect;
    h.press_at(r.x + r.w / 2., r.y + r.h / 2.);
    assert_eq!(h.state().callbacks, ["message-a", "message-a"]);
    h.update(|s, _| s.retry_disabled = true);
    h.frame(0.);
    let r = h.find("retry-a").unwrap().rect;
    h.press_at(r.x + r.w / 2., r.y + r.h / 2.);
    assert_eq!(h.state().callbacks, ["message-a", "message-a"]);
    assert!(!h.inspect("retry-a").unwrap().focusable);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(!h.find("retry-a").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().callbacks, ["message-a", "message-a"]);
}
