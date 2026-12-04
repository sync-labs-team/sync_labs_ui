//! Icon set approved in R0 (Grosso e amigavel).
use rune as r;

/// A neutral SVG icon. The Rune representation is kept private.
pub struct Icon {
    icon: r::Icon,
}

impl Icon {
    pub const fn new(name: &'static str, view: f32, body: &'static str) -> Self {
        Self {
            icon: r::Icon { name, view, body },
        }
    }
    pub const fn name(&self) -> &'static str {
        self.icon.name
    }
    pub const fn view(&self) -> f32 {
        self.icon.view
    }
    pub const fn body(&self) -> &'static str {
        self.icon.body
    }
    pub(crate) const fn rune_icon(&self) -> &r::Icon {
        &self.icon
    }
}

/// Approved R0 icon: hoje.
pub static HOJE: Icon = Icon::new(
    "hoje",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4.5"/><path d="M12 2.5V4M12 20v1.5M2.5 12H4M20 12h1.5M5.3 5.3l1 1M17.7 17.7l1 1M5.3 18.7l1-1M17.7 6.3l1-1"/></g>"#,
);

/// Approved R0 icon: tarefas.
pub static TAREFAS: Icon = Icon::new(
    "tarefas",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="3.5" width="17" height="17" rx="7"/><path d="m8.5 12.5 2.5 2.5 4.5-5.5"/></g>"#,
);

/// Approved R0 icon: projetos.
pub static PROJETOS: Icon = Icon::new(
    "projetos",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 8.5a3 3 0 0 1 3-3H9l2 2h6.5a3 3 0 0 1 3 3v6a3 3 0 0 1-3 3h-11a3 3 0 0 1-3-3z"/></g>"#,
);

/// Approved R0 icon: agentes.
pub static AGENTES: Icon = Icon::new(
    "agentes",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="4"/><path d="M4.5 20.5c1-3.6 4-5.5 7.5-5.5s6.5 1.9 7.5 5.5"/></g>"#,
);

/// Approved R0 icon: rotinas.
pub static ROTINAS: Icon = Icon::new(
    "rotinas",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M19.5 12A7.5 7.5 0 1 1 17 6.4"/><path d="M19.5 3.5v4h-4"/></g>"#,
);

/// Approved R0 icon: buscar.
pub static BUSCAR: Icon = Icon::new(
    "buscar",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4 4"/></g>"#,
);

/// Approved R0 icon: ajustes.
pub static AJUSTES: Icon = Icon::new(
    "ajustes",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/></g>"#,
);

/// Approved R0 icon: barra_lateral.
pub static BARRA_LATERAL: Icon = Icon::new(
    "barra_lateral",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="4.5" width="17" height="15" rx="5"/><path d="M9.5 5v14"/></g>"#,
);

/// Approved R0 icon: mais.
pub static MAIS: Icon = Icon::new(
    "mais",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 6v12M6 12h12"/></g>"#,
);

/// Approved R0 icon: visto.
pub static VISTO: Icon = Icon::new(
    "visto",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m6 12.5 4 4 8-9"/></g>"#,
);
