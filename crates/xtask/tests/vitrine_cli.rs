use serde_json::json;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const PIN_ENV: &str = "SYNCLABS_VITRINE_PIN";
const FIXTURE_PIN: &str = "7462";
const FIXTURE_DATE: &str = "1774000000 +0000";
const HOST: &str = "review.example.test";
const ORIGIN: &str = "https://review.example.test";

struct Work(PathBuf);

impl Work {
    fn new() -> Self {
        let mut random = [0; 16];
        getrandom::fill(&mut random).unwrap();
        let token: String = random
            .into_iter()
            .map(|byte| char::from(b'a' + byte % 26))
            .collect();
        let path = env::temp_dir().join(format!("xtask-test-{token}"));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn round(&self) -> PathBuf {
        let source = self.0.join("rodada");
        fs::create_dir(&source).unwrap();
        for file in ["a.html", "b.html", "c.html"] {
            fs::write(source.join(file), "<p>Prévia fictícia</p>").unwrap();
        }
        fs::write(source.join("rodada.json"), serde_json::to_vec(&json!({
            "rodada":"r1","itens":[{"id":"chave","nome":"Chave fictícia","finalidade":"Ver um material fictício",
            "etapa":"ideia","opcoes":[
                {"id":"a","titulo":"Opção A","arquivos":["a.html"]},
                {"id":"b","titulo":"Opção B","arquivos":["b.html"]},
                {"id":"c","titulo":"Opção C","arquivos":["c.html"]}
            ]}]
        })).unwrap()).unwrap();
        source
    }

    fn git(&self, args: &[&str]) -> Output {
        let out = Command::new("git")
            .current_dir(&self.0)
            .env_remove(PIN_ENV)
            // Fixed dates: the PIN "7462" must not show up in a commit hash or date of the fixture.
            .env("GIT_AUTHOR_DATE", FIXTURE_DATE)
            .env("GIT_COMMITTER_DATE", FIXTURE_DATE)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git fixture failed");
        out
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn task(pin: Option<&str>) -> Command {
    let mut process = Command::new(env!("CARGO_BIN_EXE_xtask"));
    process.env_remove(PIN_ENV);
    if let Some(pin) = pin {
        process.env(PIN_ENV, pin);
    }
    process
}

fn run(mut command: Command, sentinel: &str) -> Output {
    assert!(
        command
            .get_args()
            .all(|arg| !arg.to_string_lossy().contains(sentinel))
    );
    let output = command.output().unwrap();
    sanitized(&output, sentinel);
    output
}

fn sanitized(output: &Output, sentinel: &str) {
    assert!(!String::from_utf8_lossy(&output.stdout).contains(sentinel));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(sentinel));
}

#[test]
fn check_requires_pin() {
    let work = Work::new();
    let source = work.round();
    let _exclusive = TcpListener::bind(("127.0.0.1", 8765)).ok();
    for (pin, sentinel, status) in [
        (None, "sentinela-inexistente", 2),
        (Some("INVALIDO-FICTICIO"), "INVALIDO-FICTICIO", 2),
        (Some(FIXTURE_PIN), FIXTURE_PIN, 0),
    ] {
        let mut command = task(pin);
        command
            .current_dir(&work.0)
            .args(["vitrine", "--check"])
            .arg(&source);
        let output = run(command, sentinel);
        assert_eq!(output.status.code(), Some(status));
        assert!(!work.0.join("snapshot").exists());
        assert!(!work.0.join("registro.jsonl").exists());
    }
}

struct Server(Option<Child>);

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn request(
    addr: SocketAddr,
    method: &str,
    route: &str,
    cookie: &str,
    body: &str,
) -> std::io::Result<String> {
    let mut socket = TcpStream::connect_timeout(&addr, Duration::from_millis(100))?;
    socket.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut headers = format!(
        "{method} {route} HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\nContent-Length: {}\r\n",
        body.len()
    );
    if !cookie.is_empty() {
        write!(headers, "Cookie: {cookie}\r\n").unwrap();
    }
    write!(socket, "{headers}\r\n{body}")?;
    let mut response = String::new();
    socket.read_to_string(&mut response)?;
    assert!(!response.contains(FIXTURE_PIN));
    Ok(response)
}

#[test]
fn pin_never_in_output() {
    let work = Work::new();
    let source = work.round();
    let log = work.0.join("registro.jsonl");
    let dest = work.0.join("snapshot");
    let signal = work.0.join("sinal");
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap();
    let mut command = task(Some(FIXTURE_PIN));
    command
        .current_dir(&work.0)
        .args(["vitrine", "--rodada"])
        .arg(&source)
        .args([
            "--porta",
            &port.port().to_string(),
            "--ate",
            "1",
            "--origem-publica",
            ORIGIN,
            "--host-esperado",
            HOST,
            "--registro",
        ])
        .arg(&log)
        .arg("--snapshot")
        .arg(dest)
        .arg("--sinal-parada")
        .arg(&signal)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    assert!(
        command
            .get_args()
            .all(|argument| !argument.to_string_lossy().contains(FIXTURE_PIN))
    );
    let mut server = Server(Some(command.spawn().unwrap()));
    let deadline = Instant::now() + Duration::from_secs(3);
    let anonymous = loop {
        if let Ok(response) = request(port, "GET", "/", "", "") {
            break response;
        }
        assert!(server.0.as_mut().unwrap().try_wait().unwrap().is_none());
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(20));
    };
    assert!(anonymous.starts_with("HTTP/1.1 200") && !anonymous.contains("Chave fictícia"));
    let vote = "item=chave&opcao=a&veredito=aceitar&texto=";
    for fake in ["", "sessao=falsa"] {
        assert!(
            request(port, "POST", "/voto", fake, vote)
                .unwrap()
                .starts_with("HTTP/1.1 401")
        );
    }
    let form = format!("pin={FIXTURE_PIN}&perfil=a");
    let response = request(port, "POST", "/entrar", "", &form).unwrap();
    assert!(response.starts_with("HTTP/1.1 303"));
    let cookie = response
        .lines()
        .find_map(|line| line.strip_prefix("Set-Cookie: "))
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    for _ in 0..5 {
        let response = request(port, "POST", "/entrar", "", "pin=0000").unwrap();
        assert!(response.starts_with("HTTP/1.1 401"));
        assert!(!response.contains("Set-Cookie:"));
    }
    assert!(
        request(port, "POST", "/entrar", "", &form)
            .unwrap()
            .starts_with("HTTP/1.1 429")
    );
    assert!(
        request(port, "GET", "/", cookie, "")
            .unwrap()
            .contains("Chave fictícia")
    );
    assert!(
        request(port, "POST", "/voto", cookie, &{
            let page = request(port, "GET", "/", cookie, "").unwrap();
            let material = page
                .split_once("name=\"material\" value=\"")
                .unwrap()
                .1
                .split('\"')
                .next()
                .unwrap();
            format!("{vote}&perfil=a&material={material}")
        })
        .unwrap()
        .starts_with("HTTP/1.1 200")
    );
    let unknown = format!("/desconhecida-{FIXTURE_PIN}?eco={FIXTURE_PIN}");
    assert!(
        request(port, "GET", &unknown, cookie, "")
            .unwrap()
            .starts_with("HTTP/1.1 404")
    );
    fs::write(signal, b"").unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while server.0.as_mut().unwrap().try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(20));
    }
    let output = server.0.take().unwrap().wait_with_output().unwrap();
    sanitized(&output, FIXTURE_PIN);
    assert!(output.status.success());
    let logs = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        logs.lines()
            .filter(|line| line.starts_with("pedido:"))
            .count(),
        14
    );
    assert!(logs.contains("pedido: GET desconhecida 404"));
    assert!(logs.contains("vitrine: parada sinalizada"));
    assert_eq!(fs::read_to_string(log).unwrap().lines().count(), 1);
}

#[test]
fn exposure_checks_binary_history_and_fails_closed() {
    let source = Work::new();
    let config = Work::new();
    source.git(&["init", "-q"]);
    source.git(&["config", "user.email", "fixture@example.test"]);
    source.git(&["config", "user.name", "Fixture"]);
    let private_name = "arquivo-ficticio-nao-exibir.bin";
    let path = source.0.join(private_name);
    let bytes = format!("\0x{FIXTURE_PIN}\0privado-para-teste");
    fs::write(&path, bytes.as_bytes()).unwrap();
    source.git(&["add", private_name]);
    source.git(&["commit", "-qm", "objeto fictício"]);
    source.git(&["rm", "-q", private_name]);
    source.git(&["commit", "-qm", "remove fixture"]);
    assert!(!path.exists());
    let patterns = config.0.join("padroes.txt");
    fs::write(&patterns, b"privado-para-teste\n").unwrap();
    let mut scan = task(Some(FIXTURE_PIN));
    scan.current_dir(&source.0)
        .args(["verificar-exposicao", "--padroes"])
        .arg(&patterns);
    let result = run(scan, FIXTURE_PIN);
    assert_eq!(result.status.code(), Some(1));
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(
        output
            .lines()
            .any(|line| line.contains("objetos") && line.contains("pin=1"))
    );
    assert!(!output.contains(private_name) && !output.contains("privado-para-teste"));

    for pin in [None, Some("FIXTURE-INVALIDA")] {
        let mut scan = task(pin);
        scan.current_dir(&source.0).arg("verificar-exposicao");
        assert_eq!(run(scan, "FIXTURE-INVALIDA").status.code(), Some(2));
    }
    let inventory = config.0.join("refs.txt");
    fs::write(&inventory, "e".repeat(40)).unwrap();
    let mut scan = task(Some(FIXTURE_PIN));
    scan.current_dir(&source.0)
        .args(["verificar-exposicao", "--refs"])
        .arg(inventory);
    assert_eq!(run(scan, FIXTURE_PIN).status.code(), Some(2));
}
