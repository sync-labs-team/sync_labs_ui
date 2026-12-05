use super::*;
use std::io::Cursor;

#[test]
fn refuses_missing_or_malformed_pin() {
    for input in [None, Some("123"), Some("12345"), Some("12ab"), Some(" 123")] {
        let error = ler_pin(input).err().expect("PIN fictício inválido");
        if let Some(input) = input {
            assert!(!error.contains(input));
        }
    }
    assert!(ler_pin(Some("0000")).is_ok());
}

#[test]
fn utc_date() {
    for (seconds, expected) in [
        (0, "1970-01-01"),
        (951782400, "2000-02-29"),
        (1795046400, "2026-11-19"),
    ] {
        assert_eq!(data_utc(seconds), expected);
    }
}

#[test]
fn listens_only_on_loopback() {
    assert_eq!(
        abrir(0).unwrap().local_addr().unwrap().ip().to_string(),
        "127.0.0.1"
    );
    assert_eq!(minutes(None).unwrap(), 180);
    for value in ["0", "721"] {
        assert!(minutes(Some(value)).is_err());
    }
    assert_eq!(minutes(Some("1")).unwrap(), 1);
    assert_eq!(minutes(Some("720")).unwrap(), 720);
}

#[test]
fn session_uses_os_randomness() {
    assert_eq!(
        session_token(|bytes| {
            bytes.fill(0xa5);
            Ok(())
        })
        .unwrap(),
        "a5".repeat(32),
    );
    assert!(session_token(|_| Err(())).is_err());
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    ctx.random = |_| Err(());
    let failure = responder(
        &req("POST", "/entrar", "pin=0000&perfil=a", ""),
        &mut ctx,
        0,
    );
    assert_eq!(failure.status, 500);
    assert!(failure.header("Set-Cookie").is_none());
    assert!(ctx.sessoes.is_empty());
}

#[test]
fn malformed_requests_are_refused() {
    let excessive = "X: x\r\n".repeat(65);
    let big = "x".repeat(8193);
    let input = [
        (
            format!("GET / HTTP/1.1\r\nHost: h\r\nX: {big}\r\n\r\n"),
            431,
        ),
        (format!("GET / HTTP/1.1\r\nHost: h\r\n{excessive}\r\n"), 431),
        (
            "GET / HTTP/1.1\r\nHost: h\r\n\r\n".replace("Host: h\r\n", ""),
            400,
        ),
        ("GET / HTTP/1.1\r\nHost: h h\r\n\r\n".into(), 400),
        ("GET / HTTP/1.1\r\nHost: h\r\nHost: h\r\n\r\n".into(), 400),
        ("GET /\r\nHost: h\r\n\r\n".into(), 400),
        ("PUT / HTTP/1.1\r\nHost: h\r\n\r\n".into(), 405),
    ];
    let limits = Limites::default();
    for (input, status) in input {
        assert_eq!(
            ler_pedido(&mut input.as_bytes(), &limits).err(),
            Some(status)
        );
    }
    for (lengths, status) in [
        ("Content-Length: 4\r\nContent-Length: 4", 400),
        ("Content-Length: 1\r\nContent-Length: 4", 400),
        ("Content-Length: abc", 400),
        ("Content-Length: -1", 400),
        ("Content-Length: +4", 400),
        ("Transfer-Encoding: chunked", 411),
        ("Content-Length: 16385", 413),
        ("Content-Length: 1", 400),
    ] {
        let frame = format!("POST /entrar HTTP/1.1\r\nHost: h\r\n{lengths}\r\n\r\n");
        let mut data = frame.clone();
        if status == 413 {
            data.push_str("BODY");
        }
        let mut reader = Cursor::new(data);
        assert_eq!(ler_pedido(&mut reader, &limits).err(), Some(status));
        if status == 413 {
            assert_eq!(reader.position() as usize, frame.len());
        }
    }
}

use crate::vitrine::http::{Prazo, ler_pedido};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let token = session_token(|bytes| getrandom::fill(bytes).map_err(|_| ())).unwrap();
        let path = env::temp_dir().join(format!("vitrine-test-{token}"));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) {
        fs::write(self.0.join(name), bytes).unwrap();
    }

    fn round(&self, data: &Value) {
        self.write("rodada.json", serde_json::to_vec(data).unwrap());
    }

    fn idea(&self) -> Value {
        for name in ["a.html", "b.html", "c.html"] {
            self.write(name, "HTML fictício");
        }
        let round = json!({"rodada":"r1","itens":[{"id":"chave","nome":"Nome fictício","finalidade":"Finalidade fictícia",
        "etapa":"ideia","opcoes":[
            {"id":"primeira","titulo":"Primeira opção","arquivos":["a.html"]},
            {"id":"segunda","titulo":"Segunda opção","arquivos":["b.html"]},
            {"id":"terceira","titulo":"Terceira opção","arquivos":["c.html"]}
        ]}]});
        self.round(&round);
        round
    }

    fn git(&self, args: &[&str]) -> String {
        let out = super::git()
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git fixture failed");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    fn git_init(&self) {
        self.git(&["init", "-q"]);
        self.git(&["config", "user.email", "fixture@example.test"]);
        self.git(&["config", "user.name", "Fixture"]);
        self.git(&["commit", "--allow-empty", "-qm", "fixture A"]);
    }

    fn conference(&self, revision: &str) -> Value {
        for name in ["atividade.mp4", "alternativa.webm"] {
            self.write(name, b"abcdefghi");
        }
        for (name, width) in [
            ("claro.png", 100),
            ("escuro.png", 100),
            ("extra.png", 100),
            ("aprovado-claro.png", 400),
            ("aprovado-escuro.png", 400),
        ] {
            self.write(name, png(width));
        }
        self.write("a.html", "HTML fictício");
        let round = json!({"rodada":"r1c","revisao":revision,"itens":[{"id":"chave","nome":"Nome fictício",
        "finalidade":"Finalidade fictícia","etapa":"conferencia","opcoes":[
            {"id":"unica","titulo":"Opção única","arquivos":["claro.png","escuro.png","atividade.mp4","alternativa.webm"],
            "aprovado":["aprovado-claro.png","aprovado-escuro.png"]}
        ]}]});
        self.round(&round);
        round
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// Assinatura e cabeçalho IHDR: o bastante para a vitrine ler a largura.
fn png(width: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(1u32.to_be_bytes());
    bytes
}

fn drawing(fixture: &Fixture, repo: &Path) -> Snapshot {
    Snapshot::capture(&fixture.0, repo).unwrap()
}

const ORIGIN: &str = "https://review.example.test";
const HOST: &str = "review.example.test";
const VOTE: &str = "item=chave&opcao=primeira&veredito=aceitar&texto=";

fn transport() -> Option<Transporte> {
    Transporte::from_options(Some(ORIGIN), Some(HOST)).unwrap()
}

fn state(snapshot: Snapshot, fixture: &Fixture) -> Vitrine {
    Vitrine::new(
        ler_pin(Some("0000")).unwrap(),
        transport(),
        snapshot,
        Registro::open(&fixture.0.join("registro.jsonl"), true).unwrap(),
    )
}

fn req(method: &str, route: &str, body: &str, cookie: &str) -> Requisicao {
    let mut headers = vec![
        ("host".into(), HOST.into()),
        ("origin".into(), ORIGIN.into()),
    ];
    if !cookie.is_empty() {
        headers.push(("cookie".into(), cookie.into()));
    }
    Requisicao {
        metodo: method.into(),
        rota: route.into(),
        cabecalhos: headers,
        corpo: body.as_bytes().to_vec(),
    }
}

fn login(state: &mut Vitrine) -> String {
    let response = responder(&req("POST", "/entrar", "pin=0000&perfil=a", ""), state, 1);
    assert_eq!(response.status, 303);
    response
        .header("Set-Cookie")
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

fn vote_req(ctx: &Vitrine, body: &str, cookie: &str) -> Requisicao {
    let body = format!("{body}&perfil=a&material={}", ctx.snapshot.material);
    req("POST", "/voto", &body, cookie)
}

fn body(response: &Resposta) -> &str {
    std::str::from_utf8(response.body()).unwrap()
}

#[test]
fn profile_login_requires_explicit_selection() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let page = responder(&req("GET", "/", "", ""), &mut ctx, 0);
    assert!(body(&page).contains("name=\"perfil\""));
    for (id, name) in [("a", "Revisor A"), ("b", "Revisor B")] {
        assert!(body(&page).contains(&format!(
            "name=\"perfil\" value=\"{id}\" required> {name}</label>"
        )));
    }
    for input in ["pin=0000", "pin=0000&perfil=desconhecido"] {
        let response = responder(&req("POST", "/entrar", input, ""), &mut ctx, 1);
        assert!((400..500).contains(&response.status));
        assert!(response.header("Set-Cookie").is_none());
    }
}

#[test]
fn profile_login_collision_keeps_original_identity() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    ctx.random = |bytes| {
        bytes.fill(0xa5);
        Ok(())
    };
    let cookie = login(&mut ctx);
    let response = responder(
        &req("POST", "/entrar", "pin=0000&perfil=b", ""),
        &mut ctx,
        1,
    );
    assert_eq!(response.status, 500);
    assert!(response.header("Set-Cookie").is_none());
    let page = responder(&req("GET", "/", "", &cookie), &mut ctx, 2);
    assert!(body(&page).contains("Perfil: Revisor A"));
}

#[test]
fn profile_review_requires_current_form_context() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    for form in [
        format!("{VOTE}&perfil=b&material={}", ctx.snapshot.material),
        format!("{VOTE}&perfil=a&material={}", "a".repeat(64)),
        VOTE.into(),
    ] {
        let response = responder(&req("POST", "/voto", &form, &cookie), &mut ctx, 2);
        assert_eq!(response.status, 400);
        assert!(ctx.registro.votes.is_empty());
    }
    let response = responder(&vote_req(&ctx, VOTE, &cookie), &mut ctx, 2);
    assert_eq!(response.status, 200);
    assert!(ctx.registro.votes[0].revisor == Some(Revisor::A));
    assert!(body(&response).contains("Sem consenso"));
}

#[test]
fn profile_login_binds_distinct_sessions() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let mut sessions = Vec::new();
    for (profile, name) in [("a", "Revisor A"), ("b", "Revisor B")] {
        let data = format!("pin=0000&perfil={profile}");
        let response = responder(&req("POST", "/entrar", &data, ""), &mut ctx, 1);
        assert_eq!(response.status, 303);
        let cookie = response
            .header("Set-Cookie")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        sessions.push((cookie, name, profile));
    }
    assert_ne!(sessions[0].0, sessions[1].0);
    for (cookie, name, profile) in &sessions {
        let page = responder(&req("GET", "/", "", cookie), &mut ctx, 2);
        assert_eq!(page.status, 200);
        assert!(body(&page).contains(&format!("Perfil: {name}")));
        assert!(body(&page).contains(&format!("name=\"perfil\" value=\"{profile}\"")));
        assert!(body(&page).contains("Nome fictício"));
        let data = format!("{VOTE}&perfil={profile}&material={}", ctx.snapshot.material);
        let response = responder(&req("POST", "/voto", &data, cookie), &mut ctx, 2);
        assert_eq!(response.status, 200);
        let stored = serde_json::to_value(ctx.registro.votes.last().unwrap()).unwrap();
        assert_eq!(stored["revisor"], *profile);
        assert!(
            ctx.registro
                .votes
                .last()
                .unwrap()
                .revisor
                .is_some_and(|author| author.id() == *profile)
        );
    }
    assert!(
        record::consensus(
            record::latest(
                &ctx.registro.votes,
                "chave",
                "r1",
                Etapa::Ideia,
                &ctx.snapshot.material
            ),
            None
        )
        .is_some()
    );
    drop(ctx);
    let record = Registro::open(&fixture.0.join("registro.jsonl"), false).unwrap();
    assert_eq!(record.votes.len(), 2);
    for (vote, expected) in record.votes.iter().zip(["a", "b"]) {
        assert!(vote.revisor.is_some_and(|author| author.id() == expected));
    }
}

#[test]
fn legacy_and_interleaved_reviews_cannot_replace_consensus() {
    let fixture = Fixture::new();
    fixture.idea();
    let snapshot = drawing(&fixture, &fixture.0);
    let path = fixture.0.join("registro.jsonl");
    let mut legacy = vote(&snapshot, Veredito::Aceitar, "");
    legacy.revisor = None;
    fixture.write(
        "registro.jsonl",
        format!("{}\n", serde_json::to_string(&legacy).unwrap()),
    );
    let mut record = Registro::open(&path, true).unwrap();
    let has_consensus = |record: &Registro| {
        record::consensus(
            record::latest(
                &record.votes,
                "chave",
                "r1",
                Etapa::Ideia,
                &snapshot.material,
            ),
            None,
        )
        .is_some()
    };
    assert!(record.votes[0].revisor.is_none());
    assert!(!has_consensus(&record));
    record
        .append(vote(&snapshot, Veredito::Aceitar, ""))
        .unwrap();
    assert!(!has_consensus(&record));
    let mut different = vote(&snapshot, Veredito::Aceitar, "");
    different.revisor = Some(Revisor::B);
    different.opcao = "segunda".into();
    record.append(different).unwrap();
    assert!(!has_consensus(&record));
    let mut same = vote(&snapshot, Veredito::Aceitar, "");
    same.revisor = Some(Revisor::B);
    record.append(same).unwrap();
    assert!(has_consensus(&record));
    record
        .append(vote(&snapshot, Veredito::Ajeitar, "ajuste fictício"))
        .unwrap();
    assert!(!has_consensus(&record));
    assert!(record.votes.iter().all(|row| row.data == "2026-11-19"));
    drop(record);
    let mut invalid = serde_json::to_value(&legacy).unwrap();
    invalid["revisor"] = "desconhecido".into();
    fixture.write("registro.jsonl", format!("{invalid}\n"));
    assert!(Registro::open(&path, false).is_err());
}

#[test]
fn round_requires_name_purpose_and_option_count() {
    let fixture = Fixture::new();
    let repo = Fixture::new();
    let valid = fixture.idea();
    assert!(Snapshot::capture(&fixture.0, &repo.0).is_ok());
    let capture = |round: Value| {
        fixture.round(&round);
        Snapshot::capture(&fixture.0, &repo.0)
    };
    for field in ["nome", "finalidade"] {
        let mut round = valid.clone();
        round["itens"][0][field] = "  ".into();
        assert!(capture(round).is_err());
        let mut round = valid.clone();
        round["itens"][0].as_object_mut().unwrap().remove(field);
        assert!(capture(round).is_err());
    }
    for count in [2, 6] {
        let mut round = valid.clone();
        let variants = (0..count)
            .map(|i| json!({"id":format!("opcao-{i}"),"titulo":"a","arquivos":["a.html"]}))
            .collect::<Vec<_>>();
        round["itens"][0]["opcoes"] = variants.into();
        assert!(capture(round).is_err());
    }
    let mut round = valid.clone();
    round["itens"]
        .as_array_mut()
        .unwrap()
        .push(valid["itens"][0].clone());
    assert!(capture(round).is_err());
    for file in [
        "ausente.html",
        "../fora.html",
        "a.html?x",
        "a.htm",
        "a-valores.json",
    ] {
        let mut round = valid.clone();
        round["itens"][0]["opcoes"][0]["arquivos"] = json!([file]);
        assert!(capture(round).is_err());
    }
    let mut round = valid.clone();
    round["itens"][0]["opcoes"][1]["id"] = "primeira".into();
    assert!(capture(round).is_err());

    let mut round = valid.clone();
    round["rodada"] = "R0".into();
    let mut metadata = round.clone();
    metadata["medicao"] = json!({"ambiente": "fixture"});
    assert!(capture(metadata).is_err());
    for item in ["paleta", "tipografia", "molas", "forma"] {
        round["itens"][0]["id"] = item.into();
        assert!(capture(round.clone()).is_err());
    }
    round["itens"][0]["id"] = "icones".into();
    assert!(capture(round.clone()).is_ok());
    round["itens"][0]["id"] = "paleta".into();
    for (index, html) in ["a.html", "b.html", "c.html"].into_iter().enumerate() {
        let values = format!("opt-{index}-valores.json");
        fixture.write(&values, "{}");
        round["itens"][0]["opcoes"][index]["arquivos"] = json!([html, values]);
    }
    assert!(capture(round).is_ok());

    repo.git_init();
    let revision = repo.git(&["rev-parse", "HEAD"]);
    let valid = fixture.conference(&revision);
    assert!(capture(valid.clone()).is_ok());
    for revision in [Value::Null, "abc1234".into(), "a".repeat(40).into()] {
        let mut round = valid.clone();
        round["revisao"] = revision;
        assert!(capture(round).is_err());
    }
    let mut round = valid.clone();
    round["itens"][0]["opcoes"]
        .as_array_mut()
        .unwrap()
        .push(valid["itens"][0]["opcoes"][0].clone());
    assert!(capture(round).is_err());
    for names in [
        json!(["claro.png", "claro.png"]),
        json!(["claro.png"]),
        json!([
            "claro.png",
            "escuro.png",
            "atividade.mp4",
            "alternativa.webm",
            "extra.png"
        ]),
        json!(["claro.png", "a.html"]),
        json!(["atividade.mp4", "alternativa.webm"]),
    ] {
        let mut round = valid.clone();
        round["itens"][0]["opcoes"][0]["arquivos"] = names;
        assert!(capture(round).is_err());
    }
    repo.write("sujo", "modificação");
    assert!(capture(valid).is_err());
}

#[test]
fn snapshot_contains_regular_files_only() {
    let source = Fixture::new();
    source.idea();
    let work = Fixture::new();
    let outside = Fixture::new();
    outside.idea();
    let dest = work.0.join("snapshot");
    let snapshot = drawing(&source, &work.0);
    snapshot.persist(&dest, &source.0).unwrap();
    assert!(snapshot.persist(&dest, &source.0).is_err());
    source.write("a.html", "OUTROS BYTES");
    assert_eq!(
        snapshot.asset("chave", "a.html").unwrap().as_ref(),
        "HTML fictício".as_bytes()
    );
    let checked = safe_dir(&dest).unwrap();
    assert_eq!(
        assets::read_regular(&checked, "a.html").unwrap(),
        "HTML fictício".as_bytes()
    );

    let fake_root = work.0.join("desvio");
    #[cfg(windows)]
    {
        let out = Command::new("cmd")
            .env_remove(PIN_ENV)
            .args(["/D", "/C", "mklink", "/J"])
            .arg(&fake_root)
            .arg(&outside.0)
            .output()
            .unwrap();
        assert!(out.status.success(), "criação da junção de teste");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside.0, &fake_root).unwrap();
    assert!(Snapshot::capture(&fake_root, &work.0).is_err());
    assert!(
        snapshot
            .persist(&fake_root.join("dest"), &source.0)
            .is_err()
    );
    assert!(!outside.0.join("dest").exists());

    fs::remove_file(source.0.join("a.html")).unwrap();
    fs::hard_link(outside.0.join("a.html"), source.0.join("a.html")).unwrap();
    assert!(Snapshot::capture(&source.0, &work.0).is_err());
    fs::remove_file(source.0.join("a.html")).unwrap();
    fs::create_dir(source.0.join("a.html")).unwrap();
    assert!(Snapshot::capture(&source.0, &work.0).is_err());
    #[cfg(unix)]
    {
        fs::remove_dir(source.0.join("a.html")).unwrap();
        std::os::unix::fs::symlink(outside.0.join("a.html"), source.0.join("a.html")).unwrap();
        assert!(Snapshot::capture(&source.0, &work.0).is_err());
    }
}

#[test]
fn conference_pairs_each_capture_with_the_approved_png() {
    let fixture = Fixture::new();
    let repo = Fixture::new();
    repo.git_init();
    let valid = fixture.conference(&repo.git(&["rev-parse", "HEAD"]));
    let capture = |round: Value| {
        fixture.round(&round);
        Snapshot::capture(&fixture.0, &repo.0)
    };
    assert!(capture(valid.clone()).is_ok());
    for approved in [
        json!([]),
        json!(["aprovado-claro.png"]),
        json!(["aprovado-claro.png", "aprovado-claro.png"]),
        json!(["aprovado-claro.png", "claro.png"]),
        json!(["aprovado-claro.png", "atividade.mp4"]),
        json!(["aprovado-claro.png", "a.html"]),
        json!(["aprovado-claro.png", "ausente.png"]),
    ] {
        let mut round = valid.clone();
        round["itens"][0]["opcoes"][0]["aprovado"] = approved;
        assert!(capture(round).is_err());
    }
    let mut round = valid.clone();
    round["itens"][0]["opcoes"][0]["aprovado"] =
        json!(["aprovado-escuro.png", "aprovado-claro.png"]);
    assert!(capture(round).is_err(), "aprovado em ordem de tema trocada");
    let mut round = valid.clone();
    round["itens"][0]["opcoes"][0]
        .as_object_mut()
        .unwrap()
        .remove("aprovado");
    assert!(capture(round).is_err(), "conferência nova sem o aprovado");
    let mut round = valid.clone();
    round["itens"][0]["opcoes"][0]["aprovado"] = json!([]);
    assert!(capture(round).is_err(), "conferência com aprovado vazio");
    fixture.write("aprovado-escuro.png", b"abcdefghi");
    assert!(capture(valid.clone()).is_err(), "PNG sem largura legível");
    fixture.write("aprovado-escuro.png", png(400));
    let mut idea = fixture.idea();
    idea["itens"][0]["opcoes"][0]["aprovado"] = json!(["aprovado-claro.png"]);
    assert!(capture(idea).is_err());

    // Snapshots anteriores ao campo continuam valendo para `aprovado --snapshot`.
    let snapshot = capture(valid).unwrap();
    let current = String::from_utf8(serde_json::to_vec(&snapshot.manifest).unwrap()).unwrap();
    let mut legacy = current.replace(
        ",\"aprovado\":[\"aprovado-claro.png\",\"aprovado-escuro.png\"]",
        "",
    );
    for name in ["aprovado-claro.png", "aprovado-escuro.png"] {
        legacy = legacy.replace(&format!("\"{name}\":\"{}\",", sha(&png(400))), "");
    }
    assert!(!legacy.contains("aprovado"));
    let saved = Fixture::new();
    saved.write(assets::MANIFEST, &legacy);
    assert!(assets::read_manifest(&saved.0, assets::MANIFEST, &sha(legacy.as_bytes())).is_ok());
}

#[test]
fn conference_page_shows_approved_and_implemented_side_by_side_at_one_scale() {
    let fixture = Fixture::new();
    let repo = Fixture::new();
    repo.git_init();
    fixture.conference(&repo.git(&["rev-parse", "HEAD"]));
    let mut ctx = state(drawing(&fixture, &repo.0), &fixture);
    let cookie = login(&mut ctx);
    let response = responder(&req("GET", "/", "", &cookie), &mut ctx, 1);
    let page = body(&response);
    // A captura mais larga do item fixa a escala; cada imagem mantém a própria largura em pixels.
    assert_eq!(
        page.matches("<div class=\"pairs\" style=\"--max:400\">")
            .count(),
        1
    );
    let mut cursor = 0;
    for expected in [
        "Tema claro",
        "<figcaption>Aprovado</figcaption><img src=\"/o/chave/aprovado-claro.png\" alt=\"Aprovado: Tema claro\" style=\"--w:400\">",
        "<figcaption>Implementado</figcaption><img src=\"/o/chave/claro.png\" alt=\"Implementado: Tema claro\" style=\"--w:100\">",
        "Tema escuro",
        "<img src=\"/o/chave/aprovado-escuro.png\" alt=\"Aprovado: Tema escuro\" style=\"--w:400\">",
        "<img src=\"/o/chave/escuro.png\" alt=\"Implementado: Tema escuro\" style=\"--w:100\">",
        "<video controls src=\"/o/chave/atividade.mp4\"",
        "<video controls src=\"/o/chave/alternativa.webm\"",
        "action=\"/voto\"",
    ] {
        let found = page[cursor..].find(expected).unwrap_or_else(|| {
            panic!("fora de ordem ou ausente: {expected}");
        });
        cursor += found + expected.len();
    }
    for rule in [
        ".pairs img{width:calc(var(--w) * min(0.5px, (50cqw - 8px) / var(--max)))",
        ".pairs img{width:calc(var(--w) * min(0.5px, 100cqw / var(--max)))",
    ] {
        assert!(page.contains(rule), "escala única por item: {rule}");
    }
    for field in [
        "<input type=\"hidden\" name=\"opcao\" value=\"unica\">",
        "<input type=\"radio\" name=\"veredito\" value=\"aceitar\" required><span>Aceitar</span>",
        "<input type=\"radio\" name=\"veredito\" value=\"ajeitar\" required><span>Ajeitar</span>",
        "Confirmar conferência",
    ] {
        assert!(page.contains(field), "voto direto: {field}");
    }
    for absent in [
        "Escolha uma opção",
        "Segunda prévia",
        "class=\"compare-toggle\"",
        "class=\"explore-options\"",
        "<select",
    ] {
        assert!(!page.contains(absent), "sobra da etapa de ideia: {absent}");
    }
    let approved = responder(
        &req("GET", "/o/chave/aprovado-claro.png", "", &cookie),
        &mut ctx,
        1,
    );
    assert_eq!(approved.status, 200);
    assert_eq!(approved.header("Content-Type"), Some("image/png"));
    let form = "item=chave&opcao=unica&veredito=ajeitar&texto=ajuste";
    assert_eq!(
        responder(&vote_req(&ctx, form, &cookie), &mut ctx, 2).status,
        200
    );
    assert_eq!(ctx.registro.votes.len(), 1);
}

#[test]
fn page_shows_name_and_purpose_above_options_and_the_verdicts() {
    let fixture = Fixture::new();
    fixture.idea();
    let snapshot = drawing(&fixture, &fixture.0);
    let page = pagina(&snapshot, &[], Revisor::A, None);
    let first = page.find("Primeira opção").unwrap();
    assert!(page.find("Nome fictício").unwrap() < first);
    assert!(page.find("Finalidade fictícia").unwrap() < first);
    for actual in [
        ">Aceitar<",
        ">Recusar<",
        ">Ajeitar<",
        "<textarea",
        "Seu perfil e seu comentário ficam gravados no registro desta rodada.",
    ] {
        assert!(page.contains(actual));
    }
    assert!(!page.contains("http://") && !page.contains("https://"));

    let repo = Fixture::new();
    repo.git_init();
    fixture.conference(&repo.git(&["rev-parse", "HEAD"]));
    let snapshot = drawing(&fixture, &repo.0);
    let page = pagina(&snapshot, &[], Revisor::A, None);
    for actual in [
        ">Aceitar<",
        ">Ajeitar<",
        "Seu perfil e seu comentário ficam gravados no registro desta rodada.",
        "<img src=\"/o/chave/claro.png\"",
        "<img src=\"/o/chave/escuro.png\"",
        "<video controls src=\"/o/chave/atividade.mp4\"",
        "<video controls src=\"/o/chave/alternativa.webm\"",
    ] {
        assert!(page.contains(actual));
    }
    assert!(!page.contains(">Recusar<") && !page.contains("<iframe"));
    assert_eq!(page.matches("action=\"/voto\"").count(), 1);
}

#[test]
fn idea_gallery_guides_comparison_and_loads_previews_lazily() {
    let fixture = Fixture::new();
    fixture.idea();
    let snapshot = drawing(&fixture, &fixture.0);
    let page = pagina(&snapshot, &[], Revisor::A, None);
    let previews: Vec<_> = page
        .match_indices("<iframe")
        .map(|(start, _)| page[start..].split('>').next().unwrap())
        .collect();
    for file in ["a.html", "b.html", "c.html"] {
        let src = format!("/o/chave/{file}");
        assert!(previews.iter().any(|tag| tag.contains(&src)));
    }
    assert!(
        previews.iter().all(|tag| tag.contains("loading=\"lazy\"")),
        "As prévias devem carregar sob demanda"
    );
    assert!(page.contains("Comparar"), "Falta acesso à comparação");
    assert!(page.contains("Expandir"), "Falta acesso à prévia expandida");
    let guide = page.find("Finalidade fictícia").unwrap();
    assert!(guide < page.find("Primeira opção").unwrap());
}

#[test]
fn review_one_item_shows_each_person_once_without_redundant_summary() {
    let fixture = Fixture::new();
    fixture.idea();
    let snapshot = drawing(&fixture, &fixture.0);
    let mut review_b = vote(&snapshot, Veredito::Aceitar, "");
    review_b.revisor = Some(Revisor::B);
    review_b.opcao = "segunda".into();
    let mut review_a = vote(&snapshot, Veredito::Aceitar, "");
    let render = |votes: &[Voto]| pagina(&snapshot, votes, Revisor::A, None);
    let empty = render(&[]);
    assert!(!empty.contains("id=\"review-summary\""));
    assert!(!empty.contains("<nav aria-label=\"Temas\""));
    assert_eq!(empty.matches("class=\"review-status\"").count(), 1);
    assert_eq!(empty.matches("<dt>Revisor A</dt>").count(), 1);
    assert_eq!(empty.matches("<dt>Revisor B</dt>").count(), 1);
    assert!(empty.contains("data-status=\"pendente\""));
    assert!(!empty.contains("Próximo tema pendente"));
    assert_eq!(
        empty
            .matches("<a href=\"/\" class=\"refresh-reviews\">Atualizar avaliações</a>")
            .count(),
        1
    );
    let partial = render(std::slice::from_ref(&review_b));
    assert_eq!(partial.matches("Aceitar — Segunda opção").count(), 1);
    assert_eq!(
        partial
            .matches("<dt>Revisor A</dt><dd>Pendente</dd>")
            .count(),
        1
    );
    assert_eq!(
        partial
            .matches("<dt>Revisor B</dt><dd>Aceitar — Segunda opção</dd>")
            .count(),
        1
    );
    assert!(partial.find("class=\"review-status\"").unwrap() < partial.find("<iframe").unwrap());
    let disagree = render(&[review_b, review_a]);
    assert_eq!(disagree.matches("data-status=\"divergente\"").count(), 1);
    assert!(!disagree.contains("Próximo tema pendente"));
    review_b = vote(&snapshot, Veredito::Aceitar, "");
    review_b.revisor = Some(Revisor::B);
    review_a = vote(&snapshot, Veredito::Aceitar, "");
    assert_eq!(
        render(&[review_b, review_a])
            .matches("data-status=\"consenso\"")
            .count(),
        1
    );
    for (verdict, status, label) in [
        (Veredito::Ajeitar, "ajuste", "Ajeitar — Primeira opção"),
        (Veredito::Recusar, "recusa", "Recusar — Primeira opção"),
    ] {
        let page = render(&[vote(&snapshot, verdict, "Comentário fictício")]);
        assert!(page.contains(&format!("data-status=\"{status}\"")));
        assert_eq!(page.matches(label).count(), 1);
    }
}

#[test]
fn review_multiple_items_have_compact_progress_and_one_status_per_item() {
    let fixture = Fixture::new();
    let mut round = fixture.idea();
    let mut second = round["itens"][0].clone();
    second["id"] = "segundo-tema".into();
    second["nome"] = "Segundo tema".into();
    for (i, option) in second["opcoes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        let name = format!("segunda-{i}.html");
        fixture.write(&name, "Outra prévia fictícia");
        option["arquivos"] = json!([name]);
    }
    round["itens"].as_array_mut().unwrap().push(second);
    fixture.round(&round);
    let snapshot = drawing(&fixture, &fixture.0);
    let mut review_b = vote(&snapshot, Veredito::Aceitar, "");
    review_b.revisor = Some(Revisor::B);
    review_b.opcao = "segunda".into();
    let review_a = vote(&snapshot, Veredito::Aceitar, "");
    let page = pagina(&snapshot, &[review_b, review_a], Revisor::A, None);
    assert!(page.contains("id=\"review-summary\""));
    assert!(page.contains("Revisor A: 1/2 temas avaliados"));
    assert!(page.contains("Revisor B: 1/2 temas avaliados"));
    assert!(page.contains("0/2 em consenso"));
    assert!(page.contains("Próximo tema pendente: Segundo tema"));
    assert!(!page.contains("class=\"review-list\""));
    assert_eq!(page.matches("class=\"review-status\"").count(), 2);
    assert_eq!(page.matches("Aceitar — Segunda opção").count(), 1);
    assert_eq!(page.matches("data-status=\"divergente\"").count(), 1);
    assert_eq!(page.matches("data-status=\"pendente\"").count(), 1);
    assert_eq!(page.matches("<nav aria-label=\"Temas\"").count(), 1);
    assert!(page.contains("data-nav-status=\"divergente\">Escolhas diferentes</small>"));
    for (verdict, status, label) in [
        (Veredito::Ajeitar, "ajuste", "Ajuste solicitado"),
        (Veredito::Recusar, "recusa", "Opção recusada"),
    ] {
        let mut review_b = vote(&snapshot, verdict, "Comentário fictício");
        review_b.revisor = Some(Revisor::B);
        let page = pagina(&snapshot, &[review_b], Revisor::A, None);
        assert!(page.contains(&format!(
            "data-nav-status=\"{status}\">Falta sua avaliação · {label}</small>"
        )));
    }
}

#[test]
fn review_item_ids_do_not_collide_with_page_ids() {
    for id in ["breadcrumb", "review-summary", "review-title"] {
        let fixture = Fixture::new();
        let mut round = fixture.idea();
        round["itens"][0]["id"] = id.into();
        fixture.round(&round);
        let snapshot = drawing(&fixture, &fixture.0);
        let page = pagina(&snapshot, &[], Revisor::A, None);
        assert!(page.contains(&format!(
            "<section id=\"theme-{id}\" data-theme-id=\"{id}\""
        )));
        assert!(page.contains(&format!("name=\"item\" value=\"{id}\"")));
    }
}

#[test]
fn review_exploration_is_not_submission_and_saved_option_remains_visible() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    let response = responder(&req("GET", "/", "", &cookie), &mut ctx, 1);
    let page = body(&response);
    assert!(page.contains("Explorar / comparar"));
    assert!(page.contains("não registra voto"));
    assert!(page.contains("type=\"button\" class=\"explore-options\""));
    assert!(page.contains("type=\"button\" class=\"choose-option\""));
    assert!(page.contains("Confirmar avaliação"));
    assert!(ctx.registro.votes.is_empty());
    let response = responder(
        &vote_req(
            &ctx,
            "item=chave&opcao=segunda&veredito=aceitar&texto=",
            &cookie,
        ),
        &mut ctx,
        2,
    );
    assert_eq!(response.status, 200);
    let page = body(&response);
    assert!(page.contains("Avaliação registrada"));
    assert!(page.contains("value=\"segunda\" required checked"));
    assert!(page.contains("<option value=\"segunda\" selected>Segunda opção</option>"));
    assert_eq!(ctx.registro.votes.len(), 1);
    let response = responder(&req("GET", "/", "", &cookie), &mut ctx, 3);
    assert!(!body(&response).contains("Avaliação registrada"));
    assert_eq!(ctx.registro.votes.len(), 1);
}

#[test]
fn page_escapes_every_text() {
    let fixture = Fixture::new();
    let mut round = fixture.idea();
    let payload = "<script>x()</script></textarea><b>a & b \" '";
    for field in ["nome", "finalidade"] {
        round["itens"][0][field] = payload.into();
    }
    for field in ["titulo", "nota"] {
        round["itens"][0]["opcoes"][0][field] = payload.into();
    }
    fixture.round(&round);
    let snapshot = drawing(&fixture, &fixture.0);
    let vote = vote(&snapshot, Veredito::Ajeitar, payload);
    let page = pagina(&snapshot, &[vote], Revisor::A, None);
    for safe in [
        "&lt;script&gt;",
        "&lt;/textarea&gt;&lt;b&gt;",
        "a &amp; b",
        "&quot;",
        "&#39;",
    ] {
        assert!(page.matches(safe).count() >= 6);
    }
    for raw in ["<script>x()", "</textarea><b>", "allow-same-origin"] {
        assert!(!page.contains(raw));
    }
    assert_eq!(
        page.matches("<iframe sandbox=\"allow-scripts\"").count(),
        page.matches("<iframe").count()
    );
}

#[test]
fn vote_without_cookie_is_refused() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    for cookie in ["", "sessao=falsa"] {
        assert_eq!(
            responder(&vote_req(&ctx, VOTE, cookie), &mut ctx, 0).status,
            401
        );
    }
    assert!(ctx.registro.votes.is_empty());
    let listed = responder(&req("GET", "/o/chave/a.html", "", ""), &mut ctx, 0);
    let absent = responder(&req("GET", "/o/x/y", "", ""), &mut ctx, 0);
    assert_eq!((listed.status, absent.status), (401, 401));
    assert_eq!(listed.body(), absent.body());
    let page = responder(&req("GET", "/", "", ""), &mut ctx, 0);
    assert_eq!(body(&page), pagina_pin());
    assert!(!body(&page).contains("Nome fictício") && !body(&page).contains("Finalidade fictícia"));
    let cookie = login(&mut ctx);
    let page = responder(&req("GET", "/", "", &cookie), &mut ctx, 1);
    assert_eq!(page.status, 200);
    assert!(body(&page).contains("Nome fictício"));
}

#[test]
fn wrong_pin_is_refused() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    for bad in ["pin=7462", "pin=000", "pin=0000 ", "campo=0000"] {
        let response = responder(&req("POST", "/entrar", bad, ""), &mut ctx, 0);
        assert_eq!(response.status, 401);
        assert!(response.header("Set-Cookie").is_none());
        assert!(!body(&response).contains(bad));
    }
    let response = responder(
        &req("POST", "/entrar", "pin=0000&perfil=a", ""),
        &mut ctx,
        0,
    );
    let cookie = response.header("Set-Cookie").unwrap();
    assert_eq!(response.status, 303);
    assert!(!cookie.contains("0000"));
    assert!(cookie.ends_with("; HttpOnly; Secure; SameSite=Strict; Path=/"));
    assert_eq!(
        cookie.split(';').next().unwrap().len(),
        "sessao=".len() + 64
    );
}

#[test]
fn fifth_wrong_pin_blocks_only_entrar_15_min() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    let wrong = req("POST", "/entrar", "pin=7462&perfil=a", "");
    let right = req("POST", "/entrar", "pin=0000&perfil=a", "");
    let t0 = 5;
    for _ in 0..5 {
        assert_eq!(responder(&wrong, &mut ctx, t0).status, 401);
    }
    assert_eq!(responder(&right, &mut ctx, t0).status, 429);
    for offset in [600, 899] {
        assert_eq!(responder(&right, &mut ctx, t0 + offset).status, 429);
        assert_eq!(responder(&wrong, &mut ctx, t0 + offset).status, 429);
    }
    assert_eq!(
        responder(&req("GET", "/", "", &cookie), &mut ctx, t0 + 899).status,
        200
    );
    assert_eq!(
        responder(&vote_req(&ctx, VOTE, &cookie), &mut ctx, t0 + 899).status,
        200
    );
    assert_eq!(ctx.registro.votes.len(), 1);
    let now = t0 + 900;
    assert_eq!(responder(&right, &mut ctx, now).status, 303);
    for _ in 0..2 {
        for _ in 0..4 {
            assert_eq!(responder(&wrong, &mut ctx, now).status, 401);
        }
        assert_eq!(responder(&right, &mut ctx, now).status, 303);
    }
}

#[test]
fn unknown_path_or_unlisted_file_is_404() {
    let fixture = Fixture::new();
    let mut round = fixture.idea();
    fixture.write("a-valores.json", "{}");
    round["itens"][0]["opcoes"][0]["arquivos"] = json!(["a.html", "a-valores.json"]);
    fixture.round(&round);
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    for path in [
        "/o/x/../rodada.json",
        "/o/chave/ausente.html",
        "/o/chave/a-valores.json",
        "/o/x/a.html",
        "/nao",
    ] {
        let response = responder(&req("GET", path, "", &cookie), &mut ctx, 1);
        assert_eq!(response.status, 404);
        assert_eq!(response.body(), Resposta::error(404).body());
    }
    assert_eq!(
        responder(&req("GET", "/o/chave/a.html", "", &cookie), &mut ctx, 1).status,
        200
    );
}

#[test]
fn post_requires_configured_origin() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    for (route, body) in [("/entrar", "pin=7462"), ("/voto", VOTE)] {
        for origins in [
            vec![],
            vec!["null"],
            vec![ORIGIN, ORIGIN],
            vec!["https://other.example.test"],
            vec!["http://review.example.test"],
            vec!["https://review.example.test:444"],
            vec!["https://review.example.test/path"],
        ] {
            let mut request = req("POST", route, body, &cookie);
            request.cabecalhos.retain(|(name, _)| name != "origin");
            for origin in origins {
                request.cabecalhos.push(("origin".into(), origin.into()));
            }
            request
                .cabecalhos
                .push(("x-forwarded-host".into(), HOST.into()));
            request
                .cabecalhos
                .push(("x-forwarded-proto".into(), "https".into()));
            assert_eq!(responder(&request, &mut ctx, 1).status, 403);
        }
        let mut request = req("POST", route, body, &cookie);
        request.cabecalhos[0].1 = "loopback.example.test".into();
        assert_eq!(responder(&request, &mut ctx, 1).status, 403);
    }
    assert_eq!(ctx.erros, 0);
    assert_eq!(ctx.sessoes.len(), 1);
    assert!(ctx.registro.votes.is_empty());

    let mut good = vote_req(&ctx, VOTE, &cookie);
    good.cabecalhos
        .push(("x-forwarded-host".into(), "other.example.test".into()));
    good.cabecalhos
        .push(("x-forwarded-proto".into(), "http".into()));
    assert_eq!(responder(&good, &mut ctx, 1).status, 200);
    ctx.transporte = None;
    assert_eq!(responder(&good, &mut ctx, 1).status, 403);
    assert_eq!(
        responder(
            &req("POST", "/entrar", "pin=0000&perfil=a", ""),
            &mut ctx,
            1
        )
        .status,
        403
    );
    assert!(Transporte::from_options(Some("https://review.example.test:443"), Some(HOST)).is_err());
}

fn vote(snapshot: &Snapshot, verdict: Veredito, text: &str) -> Voto {
    let round = &snapshot.manifest.rodada;
    let item = &round.itens[0];
    Voto {
        revisor: Some(Revisor::A),
        item: item.id.clone(),
        rodada: round.rodada.clone(),
        etapa: item.etapa,
        material: snapshot.material.clone(),
        opcao: item.opcoes[0].id.clone(),
        veredito: verdict,
        texto: text.into(),
        data: "2026-11-19".into(),
        revisao: round.revisao.clone(),
    }
}

#[test]
fn vote_is_validated() {
    let source = Fixture::new();
    source.idea();
    let fixture = Fixture::new();
    let mut ctx = state(drawing(&source, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    for invalid in [
        "item=chave&opcao=primeira&veredito=invalid&texto=".into(),
        "item=chave&opcao=primeira&veredito=recusar&texto=".into(),
        "item=chave&opcao=primeira&veredito=ajeitar&texto=+".into(),
        "item=nao&opcao=primeira&veredito=aceitar&texto=".into(),
        "item=chave&opcao=nao&veredito=aceitar&texto=".into(),
        format!("{VOTE}{}", "a".repeat(2001)),
    ] {
        assert_eq!(
            responder(&vote_req(&ctx, &invalid, &cookie), &mut ctx, 1).status,
            400
        );
    }
    let oversized = "a".repeat(16385);
    assert_eq!(
        responder(&req("POST", "/voto", &oversized, &cookie), &mut ctx, 1).status,
        413
    );
    assert_eq!(
        responder(&vote_req(&ctx, VOTE, &cookie), &mut ctx, 1).status,
        200
    );
    drop(ctx);

    let repo = Fixture::new();
    repo.git_init();
    source.conference(&repo.git(&["rev-parse", "HEAD"]));
    let mut ctx = state(drawing(&source, &repo.0), &fixture);
    let cookie = login(&mut ctx);
    let bad = "item=chave&opcao=unica&veredito=recusar&texto=revisar";
    assert_eq!(
        responder(&vote_req(&ctx, bad, &cookie), &mut ctx, 1).status,
        400
    );
}

#[test]
fn vote_appends_one_line_and_last_wins() {
    let source = Fixture::new();
    source.idea();
    let mut ctx = state(drawing(&source, &source.0), &source);
    let cookie = login(&mut ctx);
    for (verdict, text) in [("aceitar", "texto-primeiro"), ("ajeitar", "texto-segundo")] {
        let form = format!("item=chave&opcao=primeira&veredito={verdict}&texto={text}");
        let response = responder(&vote_req(&ctx, &form, &cookie), &mut ctx, 1795046400);
        assert_eq!(response.status, 200);
        assert!(body(&response).contains(text));
        if verdict == "ajeitar" {
            assert!(!body(&response).contains("texto-primeiro"));
        }
    }
    drop(ctx);
    let bytes = fs::read_to_string(source.0.join("registro.jsonl")).unwrap();
    assert_eq!(bytes.lines().count(), 2);
    for row in bytes.lines() {
        let value: Value = serde_json::from_str(row).unwrap();
        for key in [
            "item", "rodada", "etapa", "material", "opcao", "veredito", "texto", "data",
        ] {
            assert!(value.get(key).is_some(), "campo obrigatório: {key}");
        }
        assert!(value.get("revisao").is_none());
        assert_eq!(value["data"], "2026-11-19");
    }
}

#[test]
fn vote_line_is_one_json_line() {
    let source = Fixture::new();
    source.idea();
    let mut ctx = state(drawing(&source, &source.0), &source);
    let cookie = login(&mut ctx);
    let form = "item=chave&opcao=primeira&veredito=ajeitar&texto=a%0A%22%E2%80%A8%3C%2Ftextarea%3E";
    assert_eq!(
        responder(&vote_req(&ctx, form, &cookie), &mut ctx, 1).status,
        200
    );
    drop(ctx);
    let bytes = fs::read_to_string(source.0.join("registro.jsonl")).unwrap();
    assert_eq!(bytes.lines().count(), 1);
    let vote: Voto = serde_json::from_str(bytes.lines().next().unwrap()).unwrap();
    assert_eq!(vote.texto, "a\n\"\u{2028}</textarea>");
}

#[test]
fn serves_listed_files_with_type_and_headers() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut idea = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut idea);
    let page = responder(&req("GET", "/", "", &cookie), &mut idea, 0);
    let pin_page = responder(&req("GET", "/", "", ""), &mut idea, 0);
    let html = responder(&req("GET", "/o/chave/a.html", "", &cookie), &mut idea, 0);
    assert_eq!(page.header("Referrer-Policy"), Some("same-origin"));
    assert_eq!(pin_page.header("Referrer-Policy"), Some("same-origin"));
    assert_eq!(
        html.header("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    for response in [&page, &pin_page, &html] {
        assert_eq!(response.header("Cache-Control"), Some("no-store"));
        assert_eq!(response.header("X-Content-Type-Options"), Some("nosniff"));
        assert!(response.header("Content-Security-Policy").is_some());
    }
    assert_eq!(html.header("Referrer-Policy"), Some("no-referrer"));
    drop(idea);

    let repo = Fixture::new();
    repo.git_init();
    fixture.conference(&repo.git(&["rev-parse", "HEAD"]));
    let mut ctx = state(drawing(&fixture, &repo.0), &fixture);
    let cookie = login(&mut ctx);
    for (asset, media) in [
        ("claro.png", "image/png"),
        ("atividade.mp4", "video/mp4"),
        ("alternativa.webm", "video/webm"),
    ] {
        let response = responder(
            &req("GET", &format!("/o/chave/{asset}"), "", &cookie),
            &mut ctx,
            0,
        );
        assert_eq!(response.status, 200);
        assert_eq!(response.header("Content-Type"), Some(media));
        assert_eq!(response.header("Cache-Control"), Some("no-store"));
        assert_eq!(response.header("X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(response.header("Referrer-Policy"), Some("no-referrer"));
        assert!(
            response
                .header("Content-Security-Policy")
                .unwrap()
                .contains("media-src 'self'")
        );
    }
}

#[test]
fn prototype_runs_sandboxed() {
    let fixture = Fixture::new();
    fixture.idea();
    let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let cookie = login(&mut ctx);
    let page = responder(&req("GET", "/", "", &cookie), &mut ctx, 0);
    let preview = responder(&req("GET", "/o/chave/a.html", "", &cookie), &mut ctx, 0);
    let allowed = page.header("Content-Security-Policy").unwrap();
    for rule in [
        "frame-ancestors 'none'",
        "img-src 'self'",
        "media-src 'self'",
    ] {
        assert!(allowed.contains(rule));
    }
    let sandbox = preview.header("Content-Security-Policy").unwrap();
    for rule in [
        "sandbox allow-scripts",
        "default-src 'none'",
        "img-src data:",
    ] {
        assert!(sandbox.contains(rule));
    }
    assert!(!sandbox.contains("allow-same-origin") && !sandbox.contains("media-src"));
}

#[test]
fn video_answers_range() {
    let fixture = Fixture::new();
    let repo = Fixture::new();
    repo.git_init();
    fixture.conference(&repo.git(&["rev-parse", "HEAD"]));
    let mut ctx = state(drawing(&fixture, &repo.0), &fixture);
    let cookie = login(&mut ctx);
    for (range, status, header, expected) in [
        (Some("bytes=0-1"), 206, Some("bytes 0-1/9"), Some("ab")),
        (Some("bytes=5-"), 206, Some("bytes 5-8/9"), Some("fghi")),
        (Some("bytes=9-"), 416, Some("bytes */9"), None),
        (Some("bytes=0-1,3-4"), 416, Some("bytes */9"), None),
        (None, 200, None, Some("abcdefghi")),
    ] {
        let mut req = req("GET", "/o/chave/atividade.mp4", "", &cookie);
        if let Some(range) = range {
            req.cabecalhos.push(("range".into(), range.into()));
        }
        let response = responder(&req, &mut ctx, 0);
        assert_eq!(response.status, status);
        assert_eq!(response.header("Content-Range"), header);
        assert_eq!(response.header("Accept-Ranges"), Some("bytes"));
        if let Some(expected) = expected {
            assert_eq!(body(&response), expected);
        }
    }
}

fn connect(addr: SocketAddr) -> TcpStream {
    let socket = TcpStream::connect_timeout(&addr, Duration::from_secs(2)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    socket
}

fn read_socket(mut socket: TcpStream) -> String {
    let mut bytes = String::new();
    socket.read_to_string(&mut bytes).unwrap();
    bytes
}

const GET_REQUEST: &str = "GET / HTTP/1.1\r\nHost: review.example.test\r\n\r\n";
const STALLED_REQUEST: &str = "POST /entrar HTTP/1.1\r\nHost: review.example.test\r\nOrigin: https://review.example.test\r\nContent-Length: 4\r\n\r\n";

fn test_server(
    ctx: Vitrine,
    limits: Limites,
) -> (
    SocketAddr,
    Arc<AtomicBool>,
    thread::JoinHandle<Result<&'static str, String>>,
) {
    let listener = abrir(0).unwrap();
    let addr = listener.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let child_stop = stop.clone();
    let server = thread::spawn(move || {
        servir(listener, Arc::new(Mutex::new(ctx)), limits, || {
            Ok(child_stop
                .load(Ordering::Acquire)
                .then_some("teste de parada"))
        })
    });
    (addr, stop, server)
}

#[test]
fn stalled_connection_does_not_block_others() {
    let fixture = Fixture::new();
    fixture.idea();
    let ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let (addr, stop, server) = test_server(
        ctx,
        Limites {
            prazo: Duration::from_millis(300),
            ..Limites::default()
        },
    );
    let mut stalled = connect(addr);
    stalled.write_all(STALLED_REQUEST.as_bytes()).unwrap();
    let start = Instant::now();
    let mut simple = connect(addr);
    simple.write_all(GET_REQUEST.as_bytes()).unwrap();
    assert!(read_socket(simple).starts_with("HTTP/1.1 200"));
    assert!(start.elapsed() < Duration::from_secs(1));
    let stalled_answer = read_socket(stalled);
    assert!(stalled_answer.starts_with("HTTP/1.1 408") || stalled_answer.is_empty());
    assert!(start.elapsed() < Duration::from_millis(1300));

    let mut slow = connect(addr);
    let mut writer = slow.try_clone().unwrap();
    let slowly = thread::spawn(move || {
        for byte in GET_REQUEST.bytes() {
            if writer.write_all(&[byte]).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
    let start = Instant::now();
    let mut prefix = [0; 12];
    slow.read_exact(&mut prefix).unwrap();
    assert_eq!(&prefix, b"HTTP/1.1 408");
    assert!(start.elapsed() < Duration::from_millis(1300));
    let _ = slow.shutdown(std::net::Shutdown::Both);
    slowly.join().unwrap();
    stop.store(true, Ordering::Release);
    assert_eq!(server.join().unwrap().unwrap(), "teste de parada");
}

#[test]
fn expired_read_does_not_install_a_zero_timeout() {
    let listener = abrir(0).unwrap();
    let mut client = connect(listener.local_addr().unwrap());
    let _peer = listener.accept().unwrap();
    let mut reader = Prazo {
        socket: &mut client,
        deadline: Instant::now(),
    };
    assert_eq!(
        ler_pedido(&mut reader, &Limites::default()).err(),
        Some(408)
    );
}

#[test]
fn connection_cap_answers_503() {
    let fixture = Fixture::new();
    fixture.idea();
    let ctx = state(drawing(&fixture, &fixture.0), &fixture);
    let (addr, stop, server) = test_server(
        ctx,
        Limites {
            conexoes: 2,
            prazo: Duration::from_millis(550),
            ..Limites::default()
        },
    );
    let mut first = connect(addr);
    first.write_all(STALLED_REQUEST.as_bytes()).unwrap();
    let mut second = connect(addr);
    second.write_all(STALLED_REQUEST.as_bytes()).unwrap();
    let third = connect(addr);
    assert!(read_socket(third).starts_with("HTTP/1.1 503"));
    assert!(read_socket(first).starts_with("HTTP/1.1 408"));
    assert!(read_socket(second).starts_with("HTTP/1.1 408"));
    let mut after = connect(addr);
    after.write_all(GET_REQUEST.as_bytes()).unwrap();
    assert!(read_socket(after).starts_with("HTTP/1.1 200"));
    stop.store(true, Ordering::Release);
    server.join().unwrap().unwrap();
}

#[test]
fn registry_lock_has_owner_lifetime_even_with_duplicate_descriptor() {
    let fixture = Fixture::new();
    let path = fixture.0.join("registro.jsonl");
    let owner = Registro::open(&path, true).unwrap();
    let retained = owner.duplicate_descriptor();
    assert!(Registro::open(&path, false).is_err());
    assert!(Registro::open(&path, true).is_err());
    drop(owner);
    // A duplicate descriptor (as with a concurrent fork on Unix) may outlive
    // the logical owner. Its lifetime must not retain the registry lock.
    let reader = Registro::open(&path, false).unwrap();
    assert!(Registro::open(&path, true).is_err());
    let retained_reader = reader.duplicate_descriptor();
    drop(reader);
    let writer = Registro::open(&path, true).unwrap();
    drop(writer);
    drop(retained_reader);
    drop(retained);
}
#[test]
fn approval_gate_binds_the_reviewed_material() {
    let root = Fixture::new();
    let source = Fixture::new();
    let mut round = source.idea();
    round["itens"][0]["opcoes"][0]["arquivos"] = json!(["a.html", "a-valores.json"]);
    source.write("a-valores.json", "{}");
    source.round(&round);
    let snapshot = drawing(&source, &root.0);
    let saved = root.0.join("ideia-snapshot");
    snapshot.persist(&saved, &source.0).unwrap();
    let aprovacoes = root.0.join("docs/aprovacao");
    let accepted = aprovacoes.join("aceitas/chave");
    let manifest = aprovacoes.join("manifestos");
    fs::create_dir_all(&accepted).unwrap();
    fs::create_dir_all(&manifest).unwrap();
    fs::copy(saved.join("a.html"), accepted.join("a.html")).unwrap();
    fs::copy(saved.join("a-valores.json"), accepted.join("valores.json")).unwrap();
    fs::copy(saved.join(assets::MANIFEST), manifest.join("r1.json")).unwrap();
    let log = aprovacoes.join("registro.jsonl");
    let approve = |item: &str, round: &str, stage: &str, hash: &str| {
        record::approved(
            &[
                "--item",
                item,
                "--etapa",
                stage,
                "--rodada",
                round,
                "--material",
                hash,
            ],
            &root.0,
        )
    };
    let append = |vote| Registro::open(&log, true).unwrap().append(vote).unwrap();
    fs::write(&log, b"").unwrap();
    assert!(approve("chave", "r1", "ideia", &snapshot.material).is_err());
    append(vote(&snapshot, Veredito::Aceitar, ""));
    assert!(approve("chave", "r1", "ideia", &snapshot.material).is_err());
    let mut second = vote(&snapshot, Veredito::Aceitar, "");
    second.revisor = Some(Revisor::B);
    append(second);
    assert!(
        approve("chave", "r1", "ideia", &snapshot.material)
            .unwrap()
            .contains("opcao=primeira")
    );
    for (item, round, stage, hash) in [
        ("outro", "r1", "ideia", snapshot.material.as_str()),
        ("chave", "r2", "ideia", snapshot.material.as_str()),
        ("chave", "r1", "conferencia", snapshot.material.as_str()),
        ("chave", "r1", "ideia", &"a".repeat(64)),
    ] {
        assert!(approve(item, round, stage, hash).is_err());
    }
    append(vote(&snapshot, Veredito::Ajeitar, "refinar"));
    assert!(approve("chave", "r1", "ideia", &snapshot.material).is_err());
    append(vote(&snapshot, Veredito::Aceitar, ""));
    fs::write(accepted.join("valores.json"), b"{\"alterado\":true}").unwrap();
    assert!(approve("chave", "r1", "ideia", &snapshot.material).is_err());
    fs::write(accepted.join("valores.json"), b"{}").unwrap();
    let mut changed: assets::Manifesto =
        serde_json::from_slice(&fs::read(saved.join(assets::MANIFEST)).unwrap()).unwrap();
    let item = serde_json::to_value(&changed.rodada.itens[0]).unwrap();
    changed
        .rodada
        .itens
        .push(serde_json::from_value(item).unwrap());
    let invalid = serde_json::to_vec(&changed).unwrap();
    fs::write(manifest.join("r1.json"), &invalid).unwrap();
    let mut row = vote(&snapshot, Veredito::Aceitar, "");
    row.material = sha(&invalid);
    let hash = row.material.clone();
    append(row);
    let mut row = vote(&snapshot, Veredito::Aceitar, "");
    row.material = hash.clone();
    row.revisor = Some(Revisor::B);
    append(row);
    assert!(approve("chave", "r1", "ideia", &hash).is_err());

    let repo = Fixture::new();
    repo.git_init();
    let a = repo.git(&["rev-parse", "HEAD"]);
    source.conference(&a);
    let snapshot = drawing(&source, &repo.0);
    let saved = root.0.join("conferencia-snapshot");
    snapshot.persist(&saved, &source.0).unwrap();
    repo.git(&["commit", "--allow-empty", "-qm", "fixture B"]);
    let b = repo.git(&["rev-parse", "HEAD"]);
    assert_ne!(a, b);
    let mut ctx = Vitrine::new(
        ler_pin(Some("0000")).unwrap(),
        transport(),
        snapshot,
        Registro::open(&log, true).unwrap(),
    );
    let cookie = login(&mut ctx);
    let form = "item=chave&opcao=unica&veredito=aceitar&texto=";
    assert_eq!(
        responder(&vote_req(&ctx, form, &cookie), &mut ctx, 1).status,
        200
    );
    assert_eq!(
        ctx.registro.votes.last().unwrap().revisao.as_deref(),
        Some(a.as_str())
    );
    assert_eq!(
        ctx.snapshot.manifest.rodada.revisao.as_deref(),
        Some(a.as_str())
    );
    let mut second = vote(&ctx.snapshot, Veredito::Aceitar, "");
    second.revisor = Some(Revisor::B);
    ctx.registro.append(second).unwrap();
    let snapshot = ctx.snapshot;
    drop(ctx.registro);
    let approved_revision = |revision: &str| {
        record::approved(
            &[
                "--item",
                "chave",
                "--rodada",
                "r1c",
                "--etapa",
                "conferencia",
                "--material",
                &snapshot.material,
                "--revisao",
                revision,
                "--snapshot",
                saved.to_str().unwrap(),
            ],
            &root.0,
        )
    };
    assert!(
        approved_revision(&a)
            .unwrap()
            .contains(&format!("revisao={a}"))
    );
    let approved_capture = saved.join("aprovado-claro.png");
    let original = fs::read(&approved_capture).unwrap();
    fs::write(&approved_capture, png(401)).unwrap();
    assert!(
        approved_revision(&a).is_err(),
        "a captura do aprovado faz parte do material"
    );
    fs::write(&approved_capture, original).unwrap();
    assert!(approved_revision(&a).is_ok());
    assert!(approved_revision(&b).is_err());
    let mut mismatched = vote(&snapshot, Veredito::Aceitar, "");
    mismatched.revisao = Some(b);
    append(mismatched);
    assert!(approved_revision(&a).is_err());
    for corrupted in [b"\n{bad}\n".as_slice(), b"{unclosed", b""] {
        fs::write(&log, corrupted).unwrap();
        assert!(approved_revision(&a).is_err());
    }
}

#[test]
fn shutdown_waits_for_vote() {
    use std::sync::mpsc;
    for scheduled in [true, false] {
        let fixture = Fixture::new();
        fixture.idea();
        let mut ctx = state(drawing(&fixture, &fixture.0), &fixture);
        let cookie = login(&mut ctx);
        let vote_body = format!("{VOTE}&perfil=a&material={}", ctx.snapshot.material);
        let (writing, entered) = mpsc::channel();
        let (release, holding) = mpsc::channel();
        ctx.registro.test_append = Some(Box::new(move |file, line| {
            writing.send(()).unwrap();
            holding.recv_timeout(Duration::from_secs(2)).unwrap();
            file.write_all(line).and_then(|_| file.sync_data())
        }));
        let signal = fixture.0.join("sinal");
        let deadline = Arc::new(Mutex::new(Instant::now() + Duration::from_secs(30)));
        let noticed = Arc::new(AtomicBool::new(false));
        let (child_deadline, child_signal, child_noticed) =
            (deadline.clone(), signal.clone(), noticed.clone());
        let listener = abrir(0).unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            servir(
                listener,
                Arc::new(Mutex::new(ctx)),
                Limites::default(),
                || {
                    let reason = shutdown(*child_deadline.lock().unwrap(), Some(&child_signal))?;
                    if reason.is_some() {
                        child_noticed.store(true, Ordering::Release);
                    }
                    Ok(reason)
                },
            )
        });
        let mut voting = connect(addr);
        let request = format!(
            "POST /voto HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\nCookie: {cookie}\r\nContent-Length: {}\r\n\r\n{vote_body}",
            vote_body.len()
        );
        voting.write_all(request.as_bytes()).unwrap();
        entered.recv_timeout(Duration::from_secs(2)).unwrap();
        if scheduled {
            *deadline.lock().unwrap() = Instant::now();
        } else {
            fs::write(&signal, b"").unwrap();
        }
        let limit = Instant::now() + Duration::from_secs(1);
        while !noticed.load(Ordering::Acquire) && Instant::now() < limit {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(noticed.load(Ordering::Acquire));
        assert!(!server.is_finished());
        if let Ok(mut new) = TcpStream::connect_timeout(&addr, Duration::from_millis(50)) {
            new.set_read_timeout(Some(Duration::from_millis(150)))
                .unwrap();
            let _ = new.write_all(request.as_bytes());
            let mut buffer = [0; 12];
            assert!(new.read_exact(&mut buffer).is_err());
        }
        release.send(()).unwrap();
        assert!(read_socket(voting).starts_with("HTTP/1.1 200"));
        assert_eq!(
            server.join().unwrap().unwrap(),
            if scheduled {
                "prazo encerrado"
            } else {
                "parada sinalizada"
            }
        );
        let log = fixture.0.join("registro.jsonl");
        let record = Registro::open(&log, false).unwrap();
        assert_eq!(record.votes.len(), 1);
        assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(100)).is_err());
    }
}

#[test]
fn failed_append_is_never_confirmed_and_integrity_failure_blocks_the_gate() {
    let fixture = Fixture::new();
    fixture.idea();
    let snapshot = drawing(&fixture, &fixture.0);
    let mut ctx = state(snapshot, &fixture);
    let cookie = login(&mut ctx);
    let file = fixture.0.join("registro.jsonl");
    for partial in [false, true] {
        ctx.registro.test_append = Some(Box::new(move |file, line| {
            if partial {
                file.write_all(&line[..10])?;
            }
            Err(io::Error::other("erro fictício"))
        }));
        assert_eq!(
            responder(&vote_req(&ctx, VOTE, &cookie), &mut ctx, 1).status,
            500
        );
        assert_eq!(fs::metadata(&file).unwrap().len(), 0);
        assert!(ctx.registro.votes.is_empty());
        assert!(!ctx.registro.fatal);
    }
    let vote = vote(&ctx.snapshot, Veredito::Aceitar, "");
    assert!(
        ctx.registro
            .append_with(
                vote,
                |file, line| {
                    file.write_all(line)?;
                    Err(io::Error::other("falha fictícia após a linha"))
                },
                |_, _| Err(io::Error::other("falha fictícia ao restaurar"))
            )
            .is_err()
    );
    assert!(ctx.registro.fatal);
    drop(ctx);
    assert!(Registro::open(&file, false).is_err());
    let bytes = fs::read_to_string(&file).unwrap();
    assert!(serde_json::from_str::<Voto>(bytes.trim_end()).is_ok());
}

#[test]
fn reviewer_serialization_is_closed_to_two_neutral_ids() {
    for (profile, id) in Revisor::ALL.into_iter().zip(["a", "b"]) {
        assert_eq!(profile.id(), id);
        assert_eq!(serde_json::to_value(profile).unwrap(), id);
        assert!(serde_json::from_value::<Revisor>(serde_json::json!(id)).is_ok());
    }
    for invalid in ["", "A", "B", "legacy", "reviewer", "unknown"] {
        assert!(serde_json::from_value::<Revisor>(serde_json::json!(invalid)).is_err());
    }
}
