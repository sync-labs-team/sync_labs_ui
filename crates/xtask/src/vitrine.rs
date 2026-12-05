pub(crate) mod assets;
mod http;
mod record;

#[cfg(test)]
mod tests;

use assets::{Rodada, Snapshot, absolute, path_is_within, safe_dir, served_type};
use http::{Limites, Requisicao, Resposta, Transporte, abrir, asset_path, servir};
use record::{Registro, record_path};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, hash_map::Entry};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) const PIN_ENV: &str = "SYNCLABS_VITRINE_PIN";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Etapa {
    Ideia,
    Conferencia,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Revisor {
    A,
    B,
}

impl Revisor {
    const ALL: [Self; 2] = [Self::A, Self::B];

    fn id(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::A => "Revisor A",
            Self::B => "Revisor B",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Veredito {
    Aceitar,
    Recusar,
    Ajeitar,
}

impl Veredito {
    fn valid_for(self, stage: Etapa, text: &str) -> bool {
        text.chars().count() <= 2000
            && match self {
                Self::Aceitar => true,
                Self::Ajeitar => !text.trim().is_empty(),
                Self::Recusar => stage == Etapa::Ideia && !text.trim().is_empty(),
            }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Voto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    revisor: Option<Revisor>,
    item: String,
    rodada: String,
    etapa: Etapa,
    material: String,
    opcao: String,
    veredito: Veredito,
    texto: String,
    data: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    revisao: Option<String>,
}

pub(crate) struct Pin([u8; 4]);

impl Pin {
    pub(crate) fn bytes(&self) -> &[u8; 4] {
        &self.0
    }

    fn matches(&self, input: &str) -> bool {
        let Ok(input) = <[u8; 4]>::try_from(input.as_bytes()) else {
            return false;
        };
        (u32::from_ne_bytes(self.0) ^ u32::from_ne_bytes(input)) == 0
    }

    fn redact(&self, text: &str) -> String {
        let pin = std::str::from_utf8(&self.0).expect("PIN ASCII");
        text.replace(pin, "[omitido]")
    }
}

pub(crate) fn ler_pin(input: Option<&str>) -> Result<Pin, String> {
    let bytes = input
        .and_then(|value| <[u8; 4]>::try_from(value.as_bytes()).ok())
        .filter(|bytes| bytes.iter().all(u8::is_ascii_digit))
        .ok_or("configure o PIN com quatro dígitos ASCII")?;
    Ok(Pin(bytes))
}

pub(crate) fn pin_env() -> Result<Pin, String> {
    ler_pin(env::var(PIN_ENV).ok().as_deref())
}

pub(crate) fn git() -> Command {
    let mut command = Command::new("git");
    command
        .env_remove(PIN_ENV)
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_NO_LAZY_FETCH", "1");
    command
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn valid_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn valid_round_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn valid_hex(value: &str, width: usize) -> bool {
    value.len() == width
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn valid_sha(value: &str) -> bool {
    valid_hex(value, 40)
}

struct Vitrine {
    pin: Pin,
    sessoes: HashMap<String, Revisor>,
    erros: u8,
    bloqueado_ate: Option<u64>,
    transporte: Option<Transporte>,
    snapshot: Snapshot,
    registro: Registro,
    random: fn(&mut [u8]) -> Result<(), ()>,
}

impl Vitrine {
    fn new(
        pin: Pin,
        transporte: Option<Transporte>,
        snapshot: Snapshot,
        registro: Registro,
    ) -> Self {
        Self {
            pin,
            sessoes: HashMap::new(),
            erros: 0,
            bloqueado_ate: None,
            transporte,
            snapshot,
            registro,
            random: |bytes| getrandom::fill(bytes).map_err(|_| ()),
        }
    }

    fn authenticated(&self, req: &Requisicao) -> Option<Revisor> {
        let cookie = req.header("cookie")?;
        let mut sessions = cookie
            .split(';')
            .filter_map(|pair| pair.trim().strip_prefix("sessao="));
        let token = sessions.next()?;
        if sessions.next().is_some() {
            return None;
        }
        self.sessoes.get(token).copied()
    }

    fn login(&mut self, req: &Requisicao, now: u64) -> Resposta {
        if let Some(deadline) = self.bloqueado_ate {
            if now < deadline {
                return Resposta::error(429);
            }
            self.bloqueado_ate = None;
            self.erros = 0;
        }
        let selected = form_fields(&req.corpo, &["pin", "perfil"]).and_then(|fields| {
            if !self.pin.matches(fields.get("pin")?) {
                return None;
            }
            Revisor::ALL.into_iter().find(|profile| {
                fields
                    .get("perfil")
                    .is_some_and(|value| value == profile.id())
            })
        });
        let Some(profile) = selected else {
            self.erros += 1;
            if self.erros == 5 {
                self.bloqueado_ate = Some(now.saturating_add(900));
            }
            return Resposta::error(401);
        };
        self.erros = 0;
        for _ in 0..8 {
            let Ok(token) = session_token(self.random) else {
                break;
            };
            if token
                .as_bytes()
                .windows(4)
                .any(|bytes| bytes == self.pin.bytes())
            {
                continue;
            }
            let Entry::Vacant(entry) = self.sessoes.entry(token.clone()) else {
                continue;
            };
            entry.insert(profile);
            let mut response = Resposta::text(303, "Autenticado.");
            response.set("Location", "/");
            response.set(
                "Set-Cookie",
                format!("sessao={token}; HttpOnly; Secure; SameSite=Strict; Path=/"),
            );
            return response;
        }
        Resposta::error(500)
    }

    fn vote(&mut self, req: &Requisicao, now: u64, profile: Revisor) -> Resposta {
        let round = &self.snapshot.manifest.rodada;
        let Some(form) = form_fields(
            &req.corpo,
            &["item", "opcao", "veredito", "texto", "perfil", "material"],
        ) else {
            return Resposta::error(400);
        };
        if form.get("perfil").map(String::as_str) != Some(profile.id())
            || form.get("material") != Some(&self.snapshot.material)
        {
            return Resposta::error(400);
        }
        let Some(item) = round
            .itens
            .iter()
            .find(|item| form.get("item") == Some(&item.id))
        else {
            return Resposta::error(400);
        };
        let Some(option) = item
            .opcoes
            .iter()
            .find(|option| form.get("opcao") == Some(&option.id))
        else {
            return Resposta::error(400);
        };
        let verdict = match form.get("veredito").map(String::as_str) {
            Some("aceitar") => Veredito::Aceitar,
            Some("recusar") => Veredito::Recusar,
            Some("ajeitar") => Veredito::Ajeitar,
            _ => return Resposta::error(400),
        };
        let text = form.get("texto").map_or("", String::as_str);
        if !verdict.valid_for(item.etapa, text) {
            return Resposta::error(400);
        }
        let vote = Voto {
            revisor: Some(profile),
            item: item.id.clone(),
            rodada: round.rodada.clone(),
            etapa: item.etapa,
            material: self.snapshot.material.clone(),
            opcao: option.id.clone(),
            veredito: verdict,
            texto: text.to_owned(),
            data: data_utc(now),
            revisao: round.revisao.clone(),
        };
        if self.registro.append(vote).is_err() {
            return Resposta::error(500);
        }
        Resposta::html(pagina(
            &self.snapshot,
            &self.registro.votes,
            profile,
            Some(&item.id),
        ))
    }
}

fn session_token(fill: impl FnOnce(&mut [u8]) -> Result<(), ()>) -> Result<String, ()> {
    let mut bytes = [0; 32];
    fill(&mut bytes)?;
    Ok(hex(&bytes))
}

fn decode_form(value: &[u8]) -> Option<String> {
    let mut output = Vec::with_capacity(value.len());
    let mut index = 0;
    while let Some(&byte) = value.get(index) {
        match byte {
            b'+' => output.push(b' '),
            b'%' => {
                let hi = char::from(*value.get(index + 1)?).to_digit(16)?;
                let lo = char::from(*value.get(index + 2)?).to_digit(16)?;
                output.push((hi * 16 + lo) as u8);
                index += 2;
            }
            other => output.push(other),
        }
        index += 1;
    }
    String::from_utf8(output).ok()
}

fn form_fields<'a>(body: &'a [u8], allowed: &[&str]) -> Option<BTreeMap<&'a str, String>> {
    let mut fields = BTreeMap::new();
    for pair in body.split(|&byte| byte == b'&') {
        let index = pair.iter().position(|&byte| byte == b'=')?;
        let name = std::str::from_utf8(&pair[..index]).ok()?;
        if !allowed.contains(&name)
            || fields
                .insert(name, decode_form(&pair[index + 1..])?)
                .is_some()
        {
            return None;
        }
    }
    Some(fields)
}

fn responder(req: &Requisicao, ctx: &mut Vitrine, now: u64) -> Resposta {
    if req.metodo == "POST" {
        if req.corpo.len() > Limites::default().corpo {
            return Resposta::error(413);
        }
        if !ctx
            .transporte
            .as_ref()
            .is_some_and(|transport| transport.allows(req))
        {
            return Resposta::error(403);
        }
    }
    match (req.metodo.as_str(), req.rota.as_str()) {
        ("GET", "/") => {
            if let Some(profile) = ctx.authenticated(req) {
                Resposta::html(pagina(&ctx.snapshot, &ctx.registro.votes, profile, None))
            } else {
                Resposta::html(pagina_pin())
            }
        }
        ("POST", "/entrar") => ctx.login(req, now),
        ("POST", "/voto") => match ctx.authenticated(req) {
            Some(profile) => ctx.vote(req, now, profile),
            None => Resposta::error(401),
        },
        ("GET", path) if path.starts_with("/o/") => {
            if ctx.authenticated(req).is_none() {
                return Resposta::error(401);
            }
            let Some((item, file)) = asset_path(path) else {
                return Resposta::error(404);
            };
            let Some(kind) = served_type(file) else {
                return Resposta::error(404);
            };
            ctx.snapshot.asset(item, file).map_or_else(
                || Resposta::error(404),
                |bytes| Resposta::asset(kind, bytes, req),
            )
        }
        _ => Resposta::error(404),
    }
}

fn html_text(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

const PAGE_START: &str = concat!(
    "<!doctype html><html lang=\"pt-BR\"><meta charset=\"utf-8\">",
    "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">",
    "<style>",
    "body{font:14px/1.45 'Segoe UI',system-ui,sans-serif;margin:0;color:#24272e;background:#f7f8fa}",
    "main{max-width:1720px;margin:auto;padding:22px clamp(12px,3vw,34px)}section{margin-block:1.2rem}p{overflow-wrap:anywhere}[hidden]{display:none!important}",
    "header{display:flex;justify-content:space-between;gap:12px;border-bottom:1px solid #dfe3e9;padding:12px;background:white}header strong{white-space:nowrap}.header-actions{display:flex;flex-wrap:wrap;gap:12px;align-items:center}",
    ".gallery{display:grid;grid-template-columns:210px minmax(0,1fr);gap:20px}.gallery.single{display:block}.gallery nav{position:sticky;top:12px;align-self:start;background:white;border:1px solid #dfe3e9;border-radius:10px;padding:12px}.gallery nav button{display:block;width:100%;margin-block:4px;text-align:left}.gallery nav button[aria-pressed=true]{background:#edf0f5;font-weight:700}",
    "label{display:block}fieldset{border:1px solid #8b9098;margin:1rem 0;padding:12px;min-inline-size:0}",
    ".opcoes{display:grid;grid-template-columns:minmax(0,1fr);gap:12px}.opcoes.compare{grid-template-columns:repeat(2,minmax(0,1fr))}",
    "article,form,details{padding:12px;background:white;border:1px solid #dfe3e9;border-radius:10px;min-width:0}article:fullscreen{overflow:auto}article:fullscreen iframe{height:90vh}",
    "iframe,img,video,textarea{display:block;box-sizing:border-box;width:100%}iframe{height:max(810px,82vh);border:0}",
    "button,input,textarea,select{font:inherit;padding:6px}button{cursor:pointer;border:1px solid #dfe3e9;border-radius:7px;background:white}button:focus-visible,select:focus-visible,input:focus-visible{outline:2px solid #31578c}textarea{margin-bottom:1rem}.preview-controls{display:flex;flex-wrap:wrap;gap:8px;margin-block:12px}.preview-controls label{display:inline-flex;align-items:center;gap:5px}",
    "#review-summary,.review-status{border:1px solid #dfe3e9;background:white;border-radius:10px;padding:12px 16px;margin:12px 0}.progress,.review-status dl{display:flex;flex-wrap:wrap;gap:12px;margin:8px 0}#review-summary h2,.review-status h3{margin:0 0 8px}.progress strong{background:#edf0f5;padding:6px 10px;border-radius:6px}.review-status dt{display:block;font-size:12px;color:#454e5f}.review-status dl>div{flex:1;min-width:0}.review-status dd{margin:3px 0;overflow-wrap:anywhere}.status-badge{display:inline-block;padding:4px 8px;border-radius:6px;background:#f0f1f5;font-weight:600}.status-badge[data-status=consenso],.saved{color:#17563a;background:#e4f5eb}.status-badge[data-status=divergente],.status-badge[data-status=ajuste],.status-badge[data-status=recusa]{color:#783900;background:#fff0da}.saved{padding:12px;border-radius:6px;font-weight:600}.gallery nav small{display:block;margin-top:3px}.next-pending,.confirm-review{background:#28517d;color:white;border-color:#28517d;font-weight:600;padding:9px 12px}.review-form fieldset label{padding:6px 0}.review-form .choice-caption{font-weight:600}.choose-option{border-color:#28517d;color:#214c77;font-weight:600;margin-right:8px}.choose-option[aria-pressed=true]{background:#e4f5eb;color:#17563a;border-color:#17563a}.preview-intro{border-top:1px solid #dfe3e9;padding-top:16px}.preview-intro p{margin-top:0}button:focus-visible,select:focus-visible,input:focus-visible,section h2:focus-visible{outline-offset:2px}",
    "@media(max-width:1100px){.opcoes.compare{grid-template-columns:minmax(0,1fr)}.gallery{display:block}.gallery nav{position:static;display:flex;flex-wrap:wrap;gap:4px}.gallery nav button{width:auto}}@media(max-width:720px){header{flex-wrap:wrap}}",
    "@media(max-width:720px){#review-summary,.review-status{padding:12px}.preview-controls label{flex-wrap:wrap;max-width:100%}.preview-controls select{max-width:100%}}",
    ".refresh-reviews,.explore-options{display:inline-block;color:#214c77;font-weight:600}.refresh-reviews:focus-visible,.preview-intro h3:focus-visible{outline:2px solid #31578c;outline-offset:2px}.explore-options{border-color:#28517d;padding:9px 12px;margin:0 0 12px}",
    ".gallery nav small[data-nav-status=divergente],.gallery nav small[data-nav-status=ajuste],.gallery nav small[data-nav-status=recusa]{color:#783900}.gallery nav small[data-nav-status=consenso]{color:#17563a}",
    // Conferência: as capturas saem em escala 4; no máximo 0,5 px de CSS por pixel (2x o tamanho
    // lógico), e a captura mais larga do item (--max) define o encolhimento comum a todas.
    ".comparison,.motion{margin-block:16px}.pairs{container-type:inline-size;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px 16px;align-items:start}.pairs h4{grid-column:1/-1;margin:12px 0 0}.pairs figure{margin:0;min-width:0}.pairs figcaption{font-weight:600;margin-bottom:4px}",
    ".pairs img{width:calc(var(--w) * min(0.5px, (50cqw - 8px) / var(--max)));max-width:100%;height:auto;outline:1px solid #dfe3e9}",
    "@media(max-width:720px){.pairs{grid-template-columns:minmax(0,1fr)}.pairs img{width:calc(var(--w) * min(0.5px, 100cqw / var(--max)))}}",
    ".motion video{width:auto;max-width:100%}.verdicts label{display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:10px 12px;margin:6px 0;border:1px solid #dfe3e9;border-radius:8px}.verdicts label:has(input:checked){border-color:#28517d;background:#edf2f8}.verdicts span{font-weight:700}",
    "</style><title>Vitrine de aprovação</title><main>",
);

fn pagina_pin() -> String {
    format!(
        r#"{PAGE_START}<h1>Vitrine de aprovação</h1><form method="post" action="/entrar">
        <label for="pin">PIN</label><input id="pin" name="pin" type="password" inputmode="numeric" pattern="[0-9]{{4}}" maxlength="4" required autofocus>
        <fieldset><legend>Quem está revisando?</legend><label><input type="radio" name="perfil" value="a" required> Revisor A</label><label><input type="radio" name="perfil" value="b" required> Revisor B</label></fieldset>
        <button type="submit">Entrar</button></form></main></html>"#
    )
}

fn review_status(
    latest: [Option<&Voto>; 2],
    revision: Option<&str>,
) -> (&'static str, &'static str) {
    if record::consensus(latest, revision).is_some() {
        ("consenso", "Consenso")
    } else if latest
        .iter()
        .flatten()
        .any(|v| v.veredito == Veredito::Recusar)
    {
        ("recusa", "Sem consenso — opção recusada")
    } else if latest
        .iter()
        .flatten()
        .any(|v| v.veredito == Veredito::Ajeitar)
    {
        ("ajuste", "Sem consenso — ajuste solicitado")
    } else if latest.iter().all(Option::is_some) {
        ("divergente", "Sem consenso — escolhas diferentes")
    } else {
        ("pendente", "Sem consenso — avaliações pendentes")
    }
}

fn review_label(item: &assets::Item, vote: Option<&Voto>) -> String {
    let Some(vote) = vote else {
        return "Pendente".into();
    };
    let label = match vote.veredito {
        Veredito::Aceitar => "Aceitar",
        Veredito::Recusar => "Recusar",
        Veredito::Ajeitar => "Ajeitar",
    };
    let title = item
        .opcoes
        .iter()
        .find(|o| o.id == vote.opcao)
        .map_or(vote.opcao.as_str(), |o| o.titulo.as_str());
    format!("{label} — {}", html_text(title))
}

fn pagina(snapshot: &Snapshot, votes: &[Voto], profile: Revisor, active: Option<&str>) -> String {
    let round: &Rodada = &snapshot.manifest.rodada;
    let material = snapshot.material.as_str();
    let mut page = format!(
        "{PAGE_START}<header><span>Sync Labs UI / {} / <span id=\"breadcrumb\"></span></span><div class=\"header-actions\"><strong>Perfil: {}</strong><a href=\"/\" class=\"refresh-reviews\">Atualizar avaliações</a></div></header><h1>Vitrine de aprovação</h1>",
        html_text(&round.rodada),
        profile.name()
    );
    let reviews: Vec<_> = round
        .itens
        .iter()
        .map(|item| {
            record::latest(votes, &item.id, &round.rodada, item.etapa, material)
                .map(|vote| vote.filter(|v| v.revisao == round.revisao))
        })
        .collect();
    let mine = usize::from(profile == Revisor::B);
    if round.itens.iter().any(|item| active == Some(&item.id)) {
        page.push_str("<p class=\"saved\" role=\"status\">Avaliação registrada.</p>");
    }
    if round.itens.len() > 1 {
        page.push_str("<section id=\"review-summary\" aria-labelledby=\"review-title\"><h2 id=\"review-title\">Progresso da rodada</h2><div class=\"progress\">");
        for (index, reviewer) in Revisor::ALL.into_iter().enumerate() {
            let count = reviews.iter().filter(|row| row[index].is_some()).count();
            let _ = write!(
                page,
                "<strong>{}: {count}/{} temas avaliados</strong>",
                reviewer.name(),
                round.itens.len()
            );
        }
        let consensus_count = reviews
            .iter()
            .filter(|row| record::consensus(**row, round.revisao.as_deref()).is_some())
            .count();
        let _ = write!(
            page,
            "<strong>{consensus_count}/{} em consenso</strong></div>",
            round.itens.len()
        );
        if let Some((item, _)) = round
            .itens
            .iter()
            .zip(&reviews)
            .find(|(_, row)| row[mine].is_none())
        {
            let _ = write!(
                page,
                "<button type=\"button\" class=\"next-pending\" data-open-item=\"{}\">Próximo tema pendente: {}</button>",
                item.id,
                html_text(&item.nome)
            );
        }
        page.push_str("</section><div class=\"gallery\"><nav aria-label=\"Temas\">");
        for (item, latest) in round.itens.iter().zip(&reviews) {
            let (status, _) = review_status(*latest, round.revisao.as_deref());
            let pending = latest[mine].is_none();
            let label = match status {
                "divergente" => "Escolhas diferentes",
                "ajuste" => "Ajuste solicitado",
                "recusa" => "Opção recusada",
                "consenso" => "Consenso",
                _ if pending => "Falta sua avaliação",
                _ => "Você já avaliou",
            };
            let prefix = if pending && status != "pendente" {
                "Falta sua avaliação · "
            } else {
                ""
            };
            let _ = write!(
                page,
                "<button type=\"button\" data-item=\"{}\" aria-pressed=\"false\"><span>{}</span><small data-nav-status=\"{status}\">{prefix}{label}</small></button>",
                item.id,
                html_text(&item.nome),
            );
        }
        page.push_str("</nav><div>");
    } else {
        page.push_str("<div class=\"gallery single\"><div>");
    }
    for (item, latest) in round.itens.iter().zip(&reviews) {
        let last = latest[mine];
        let (status, label) = review_status(*latest, round.revisao.as_deref());
        let _ = write!(
            page,
            r#"<section id="theme-{}" data-theme-id="{}"{}{}><h2 tabindex="-1">{}</h2><p>{}</p><div class="review-status"><h3>Votos registrados</h3><span class="status-badge" data-status="{status}">{label}</span><dl>"#,
            item.id,
            item.id,
            if active == Some(item.id.as_str()) {
                " data-active=\"true\""
            } else {
                ""
            },
            if last.is_none() {
                " data-pending=\"true\""
            } else {
                ""
            },
            html_text(&item.nome),
            html_text(&item.finalidade)
        );
        for (reviewer, vote) in Revisor::ALL.into_iter().zip(latest) {
            let _ = write!(
                page,
                "<div><dt>{}</dt><dd>{}</dd>",
                reviewer.name(),
                review_label(item, *vote)
            );
            if let Some(vote) = vote.filter(|v| !v.texto.is_empty()) {
                let _ = write!(page, "<dd>{}</dd>", html_text(&vote.texto));
            }
            page.push_str("</div>");
        }
        page.push_str("</dl></div>");
        if item.etapa == Etapa::Conferencia {
            conference(&mut page, snapshot, item, profile);
            continue;
        }
        page.push_str(
            "<button type=\"button\" class=\"explore-options\">Ver e comparar opções</button>",
        );
        let _ = write!(
            page,
            r#"<form class="review-form" method="post" action="/voto"><h3>Sua avaliação</h3><p>Escolha uma opção e confirme sua decisão para registrar.</p><input type="hidden" name="item" value="{}"><input type="hidden" name="perfil" value="{}"><input type="hidden" name="material" value="{material}"><fieldset><legend>1. Escolha uma opção</legend>"#,
            item.id,
            profile.id()
        );
        for option in &item.opcoes {
            let checked = if item.opcoes.len() == 1 || last.is_some_and(|v| v.opcao == option.id) {
                " checked"
            } else {
                ""
            };
            let _ = write!(
                page,
                r#"<label><input type="radio" name="opcao" value="{}" required{checked}> {}</label>"#,
                option.id,
                html_text(&option.titulo)
            );
        }
        page.push_str(r#"</fieldset><p class="choice-caption" aria-live="polite"></p><label>2. Decisão
        <select name="veredito" required><option value="">Selecione</option><option value="aceitar">Aceitar</option>"#);
        if item.etapa == Etapa::Ideia {
            page.push_str(r#"<option value="recusar">Recusar</option>"#);
        }
        page.push_str(r#"<option value="ajeitar">Ajeitar</option></select></label>
        <p>Seu perfil e seu comentário ficam gravados no registro desta rodada.</p>
        <label>Comentário (obrigatório para Recusar ou Ajeitar)<textarea name="texto" maxlength="2000" rows="3"></textarea></label>
        <button type="submit" class="confirm-review">3. Confirmar avaliação</button></form>
        <div class="preview-intro"><h3 tabindex="-1">Explorar / comparar opções</h3><p>Explorar não registra voto. “Escolher esta opção” preenche a sua avaliação; confirme para salvar.</p></div><div class="preview-controls">"#);
        for (class, label) in [("primary", "Prévia"), ("secondary", "Segunda prévia")] {
            let _ = write!(page, "<label class=\"{class}\">{label}<select>");
            for (index, option) in item.opcoes.iter().enumerate() {
                let _ = write!(
                    page,
                    "<option value=\"{}\"{}>{}</option>",
                    option.id,
                    if (class == "secondary" && index == 1)
                        || (class == "primary" && last.is_some_and(|vote| vote.opcao == option.id))
                    {
                        " selected"
                    } else {
                        ""
                    },
                    html_text(&option.titulo)
                );
            }
            page.push_str("</select></label>");
        }
        page.push_str("<label><input type=\"checkbox\" class=\"compare-toggle\">Comparar</label></div><div class=\"opcoes\">");
        for option in &item.opcoes {
            let title = html_text(&option.titulo);
            let _ = write!(
                page,
                r#"<article data-option="{}"><h3>{title}</h3><button type="button" class="choose-option" aria-pressed="false">Escolher esta opção</button><button type="button" class="expand">Expandir</button>"#,
                option.id
            );
            if let Some(note) = &option.nota {
                let _ = write!(page, "<p>{}</p>", html_text(note));
            }
            for file in &option.arquivos {
                let src = format!("/o/{}/{file}", item.id);
                match served_type(file) {
                    Some("text/html; charset=utf-8") => {
                        let _ = write!(
                            page,
                            r#"<iframe sandbox="allow-scripts" loading="lazy" title="{title}" src="{src}"></iframe>"#
                        );
                    }
                    Some("image/png") => {
                        let _ = write!(page, r#"<img src="{src}" alt="Captura de {title}">"#);
                    }
                    Some("video/mp4" | "video/webm") => {
                        let _ = write!(
                            page,
                            r#"<video controls src="{src}" aria-label="Vídeo de {title}"></video>"#
                        );
                    }
                    _ => {}
                }
            }
            page.push_str("</article>");
        }
        page.push_str("</div></section>");
    }
    page.push_str(
        r#"</div></div><script>const themes = [...document.querySelectorAll('nav [data-item]')];
    const sections = [...document.querySelectorAll('.gallery section')];
    function showTheme(id) {
      const selected = sections.find(section => section.dataset.themeId === id);
      for (const section of sections) section.hidden = section !== selected;
      for (const button of themes) button.setAttribute('aria-pressed', String(button.dataset.item === id));
      document.getElementById('breadcrumb').textContent = selected.querySelector('h2').textContent;
      return selected;
    }
    function openTheme(id) {
      showTheme(id).querySelector('h2').focus();
    }
    for (const button of themes) button.addEventListener('click', () => openTheme(button.dataset.item));
    for (const button of document.querySelectorAll('[data-open-item]')) button.addEventListener('click', () => {
      openTheme(button.dataset.openItem);
    });
    for (const section of sections) {
      if (!section.querySelector('.preview-controls')) continue;
      section.querySelector('.explore-options').addEventListener('click', () => section.querySelector('.preview-intro h3').focus());
      const primary = section.querySelector('.primary select'), secondary = section.querySelector('.secondary select'), compare = section.querySelector('.compare-toggle');
      const previews = section.querySelector('.opcoes'), articles = [...previews.querySelectorAll('article')];
      function showPreviews() {
        compare.disabled = articles.length < 2;
        secondary.parentElement.hidden = !compare.checked;
        previews.classList.toggle('compare', compare.checked && primary.value !== secondary.value);
        for (const article of articles) article.hidden = article.dataset.option !== primary.value && !(compare.checked && article.dataset.option === secondary.value);
      }
      for (const control of [primary, secondary, compare]) control.addEventListener('change', showPreviews);
      for (const button of section.querySelectorAll('.expand')) button.addEventListener('click', () => button.closest('article').requestFullscreen());
      const form = section.querySelector('.review-form'), radios = [...form.querySelectorAll('input[name=opcao]')];
      function showChoice() {
        const selected = radios.find(radio => radio.checked);
        form.querySelector('.choice-caption').textContent = selected ? 'Escolhida: ' + selected.parentElement.textContent.trim() : 'Nenhuma opção escolhida.';
        for (const article of articles) {
          const button = article.querySelector('.choose-option'), chosen = selected?.value === article.dataset.option;
          button.setAttribute('aria-pressed', String(chosen));
          button.textContent = chosen ? 'Escolhida para avaliação' : 'Escolher esta opção';
        }
      }
      for (const radio of radios) radio.addEventListener('change', showChoice);
      for (const article of articles) article.querySelector('.choose-option').addEventListener('click', async () => {
        const radio = radios.find(r => r.value === article.dataset.option);
        radio.checked = true;
        showChoice();
        if (document.fullscreenElement) await document.exitFullscreen();
        form.elements.veredito.focus();
      });
      showChoice();
      showPreviews();
    }
    if (sections.length) showTheme((sections.find(section=>section.dataset.active) || sections.find(section=>section.dataset.pending) || sections[0]).dataset.themeId);
    for (const form of document.forms) form.addEventListener("change", () => {
      const verdict = form.elements.veredito.value;
      form.elements.texto.required = verdict === "recusar" || verdict === "ajeitar";
    });</script></main></html>"#,
    );
    page
}

/// Conferência: aprovado e implementado lado a lado, numa escala única por item, e o voto direto.
fn conference(page: &mut String, snapshot: &Snapshot, item: &assets::Item, profile: Revisor) {
    let option = &item.opcoes[0];
    let captures: Vec<_> = option
        .arquivos
        .iter()
        .filter(|file| served_type(file) == Some("image/png"))
        .collect();
    let widest = captures
        .iter()
        .copied()
        .chain(&option.aprovado)
        .filter_map(|file| snapshot.png_width(file))
        .max()
        .unwrap_or(1);
    let revision = snapshot.manifest.rodada.revisao.as_deref().unwrap_or("");
    let _ = write!(
        page,
        r#"<div class="comparison"><h3>Aprovado × implementado</h3><p>À esquerda, o protótipo aprovado; à direita, o componente implementado (revisão {}). Os dois lados estão na mesma escala.</p><div class="pairs" style="--max:{widest}">"#,
        &revision[..revision.len().min(7)]
    );
    for (index, file) in captures.iter().enumerate() {
        let label = if assets::theme(file) == 2 {
            "Tema escuro".to_owned()
        } else if assets::theme(file) == 1 {
            "Tema claro".to_owned()
        } else {
            format!("Captura {}", index + 1)
        };
        let _ = write!(page, "<h4>{label}</h4>");
        for (side, name) in [
            ("Aprovado", option.aprovado.get(index)),
            ("Implementado", Some(*file)),
        ] {
            let Some(name) = name else { continue };
            let width = snapshot
                .png_width(name)
                .map_or_else(String::new, |width| format!(" style=\"--w:{width}\""));
            let _ = write!(
                page,
                r#"<figure><figcaption>{side}</figcaption><img src="/o/{}/{name}" alt="{side}: {label}"{width}></figure>"#,
                item.id
            );
        }
    }
    page.push_str("</div></div><div class=\"motion\">");
    let title = html_text(&option.titulo);
    let videos = option
        .arquivos
        .iter()
        .filter(|file| matches!(served_type(file), Some("video/mp4" | "video/webm")));
    if let Some(note) = &option.nota {
        let _ = write!(page, "<p>{}</p>", html_text(note));
    }
    for file in videos {
        let _ = write!(
            page,
            r#"<video controls src="/o/{}/{file}" aria-label="Vídeo de {title}"></video>"#,
            item.id
        );
    }
    let _ = write!(
        page,
        r#"</div><form class="review-form" method="post" action="/voto"><h3>Sua conferência</h3><input type="hidden" name="item" value="{}"><input type="hidden" name="perfil" value="{}"><input type="hidden" name="material" value="{}"><input type="hidden" name="opcao" value="{}"><fieldset class="verdicts"><legend>O implementado está igual ao aprovado?</legend><label><input type="radio" name="veredito" value="aceitar" required><span>Aceitar</span> está igual ao aprovado</label><label><input type="radio" name="veredito" value="ajeitar" required><span>Ajeitar</span> precisa mudar; diga o quê no comentário</label></fieldset><label>Comentário (obrigatório para Ajeitar)<textarea name="texto" maxlength="2000" rows="3"></textarea></label><p>Seu perfil e seu comentário ficam gravados no registro desta rodada.</p><button type="submit" class="confirm-review">Confirmar conferência</button></form></section>"#,
        item.id,
        profile.id(),
        snapshot.material,
        option.id
    );
}

fn data_utc(seconds: u64) -> String {
    // shortcut: conversão de dias civis em UTC; adote uma biblioteca se houver fuso ou horário.
    let days = (seconds / 86400) as i64 + 719468;
    let era = days / 146097;
    let day_of_era = days - era * 146097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub(crate) type Options<'a> = BTreeMap<&'a str, &'a str>;

pub(crate) fn options<'a>(args: &[&'a str], allowed: &[&str]) -> Result<Options<'a>, String> {
    let mut fields = BTreeMap::new();
    let (pairs, remainder) = args.as_chunks::<2>();
    for &[key, value] in pairs {
        if !allowed.contains(&key)
            || value.is_empty()
            || value.starts_with("--")
            || fields.insert(key, value).is_some()
        {
            return Err("argumentos inválidos".into());
        }
    }
    if !remainder.is_empty() {
        return Err("argumentos inválidos".into());
    }
    Ok(fields)
}

fn required<'a>(args: &Options<'a>, key: &'static str) -> Result<&'a str, String> {
    args.get(key)
        .copied()
        .ok_or_else(|| format!("informe {key}"))
}

fn minutes(value: Option<&str>) -> Result<u64, String> {
    value
        .unwrap_or("180")
        .parse()
        .ok()
        .filter(|minutes| (1..=720).contains(minutes))
        .ok_or("use --ate entre 1 e 720".into())
}

fn controlled_path(path: &Path) -> Result<PathBuf, String> {
    let path = absolute(path)?;
    let parent = safe_dir(path.parent().ok_or("caminho inválido")?)?;
    Ok(parent.join(path.file_name().ok_or("caminho inválido")?))
}

pub(crate) fn command(args: &[&str], root: Option<&Path>) -> u8 {
    let pin = match pin_env() {
        Ok(pin) => pin,
        Err(error) => {
            eprintln!("vitrine: {error}");
            return 2;
        }
    };
    let result = start(args, root, &pin);
    match result {
        Ok(message) => {
            eprintln!("vitrine: {message}");
            0
        }
        Err((status, error)) => {
            eprintln!("vitrine: {}", pin.redact(&error));
            status
        }
    }
}

fn start(args: &[&str], root: Option<&Path>, pin: &Pin) -> Result<&'static str, (u8, String)> {
    let bad_args = |error| (2u8, error);
    let operation_failed = |error| (1u8, error);
    let git_dir =
        env::current_dir().map_err(|_| bad_args("diretório atual indisponível".into()))?;
    if let ["--check", folder] = args {
        Snapshot::capture(Path::new(folder), &git_dir).map_err(bad_args)?;
        return Ok("rodada válida");
    }
    let args = options(
        args,
        &[
            "--rodada",
            "--porta",
            "--registro",
            "--ate",
            "--origem-publica",
            "--host-esperado",
            "--sinal-parada",
            "--snapshot",
        ],
    )
    .map_err(bad_args)?;
    let source = Path::new(required(&args, "--rodada").map_err(bad_args)?);
    let source = safe_dir(source).map_err(bad_args)?;
    let port = args
        .get("--porta")
        .unwrap_or(&"8765")
        .parse::<u16>()
        .map_err(|_| bad_args("porta inválida".into()))?;
    let duration = Duration::from_secs(minutes(args.get("--ate").copied()).map_err(bad_args)? * 60);
    let transport = Transporte::from_options(
        args.get("--origem-publica").copied(),
        args.get("--host-esperado").copied(),
    )
    .map_err(bad_args)?;
    let snapshot = Snapshot::capture(&source, &git_dir).map_err(bad_args)?;
    let destination = if let Some(path) = args.get("--snapshot") {
        PathBuf::from(path)
    } else {
        let suffix = session_token(|bytes| getrandom::fill(bytes).map_err(|_| ()))
            .map_err(|_| operation_failed("falha ao nomear o snapshot".into()))?;
        env::temp_dir().join(format!("vitrine-{suffix}"))
    };
    let destination = controlled_path(&destination).map_err(bad_args)?;
    // A standalone check or explicit registry path has no implicit workspace
    // dependency. A default registry must never resolve to a cached source root.
    let record = if let Some(path) = args.get("--registro") {
        PathBuf::from(path)
    } else {
        let root = root.ok_or_else(|| {
            bad_args("workspace do sync_labs_ui indisponível; use --registro explícito".into())
        })?;
        record_path(&args, root)
    };
    let record_path = controlled_path(&record).map_err(bad_args)?;
    let pending = record_path.with_extension("jsonl.pendente");
    let signal = args
        .get("--sinal-parada")
        .map(|path| controlled_path(Path::new(path)))
        .transpose()
        .map_err(bad_args)?;
    let overlaps =
        |path: &Path| path_is_within(path, &source) || path_is_within(path, &destination);
    if overlaps(&record_path)
        || signal.as_ref().is_some_and(|path| {
            overlaps(path) || path_is_within(path, &record_path) || path_is_within(path, &pending)
        })
    {
        return Err(bad_args(
            "registro e sinal devem ficar fora da rodada e do snapshot".into(),
        ));
    }

    let record = Registro::open(&record_path, true).map_err(operation_failed)?;
    snapshot
        .persist(&destination, &source)
        .map_err(operation_failed)?;
    let listener =
        abrir(port).map_err(|_| operation_failed("falha ao abrir a escuta local".into()))?;
    let state = Vitrine::new(Pin(pin.0), transport, snapshot, record);
    let deadline = Instant::now() + duration;
    servir(
        listener,
        Arc::new(Mutex::new(state)),
        Limites::default(),
        || shutdown(deadline, signal.as_deref()),
    )
    .map_err(operation_failed)
}

fn shutdown(deadline: Instant, signal: Option<&Path>) -> Result<Option<&'static str>, String> {
    if Instant::now() >= deadline {
        return Ok(Some("prazo encerrado"));
    }
    if let Some(signal) = signal {
        match fs::symlink_metadata(signal) {
            Ok(info) if info.is_file() && !assets::redirected(&info) => {
                return Ok(Some("parada sinalizada"));
            }
            Ok(_) => return Err("sinal de parada inválido".into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err("falha ao verificar sinal de parada".into()),
        }
    }
    Ok(None)
}

pub(crate) fn approved(args: &[&str], root: &Path) -> u8 {
    match record::approved(args, root) {
        Ok(message) => {
            println!("{message}");
            0
        }
        Err(error) => {
            eprintln!("aprovado: {error}");
            1
        }
    }
}
