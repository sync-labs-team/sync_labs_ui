use super::{Vitrine, responder};
use std::io::{self, Read, Write};
use std::net::{Ipv6Addr, TcpListener, TcpStream};
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ENDERECO: &str = "127.0.0.1";
const PAGE_CSP: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'; img-src 'self'; media-src 'self'; frame-src 'self'; frame-ancestors 'none'";
const PROTOTYPE_CSP: &str = "sandbox allow-scripts; default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:; font-src data:; frame-ancestors 'self'";

pub(super) struct Limites {
    pub(super) cabeca: usize,
    pub(super) linhas: usize,
    pub(super) corpo: usize,
    pub(super) prazo: Duration,
    pub(super) escrita: Duration,
    pub(super) conexoes: usize,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            cabeca: 8192,
            linhas: 64,
            corpo: 16384,
            prazo: Duration::from_secs(5),
            escrita: Duration::from_secs(10),
            conexoes: 16,
        }
    }
}

pub(super) struct Requisicao {
    pub(super) metodo: String,
    pub(super) rota: String,
    pub(super) cabecalhos: Vec<(String, String)>,
    pub(super) corpo: Vec<u8>,
}

impl Requisicao {
    pub(super) fn header(&self, key: &str) -> Option<&str> {
        let mut found = self.cabecalhos.iter().filter(|(name, _)| name == key);
        let (_, value) = found.next()?;
        found.next().is_none().then_some(value)
    }

    fn log_route(&self) -> &'static str {
        match self.rota.as_str() {
            "/" => "inicio",
            "/entrar" => "entrar",
            "/voto" => "voto",
            path if asset_path(path).is_some() => "artefato",
            _ => "desconhecida",
        }
    }
}

pub(super) fn asset_path(path: &str) -> Option<(&str, &str)> {
    let (item, name) = path.strip_prefix("/o/")?.split_once('/')?;
    (!item.is_empty() && !name.is_empty() && !name.contains('/')).then_some((item, name))
}

fn decimal(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

fn authority(value: &str, canonical: bool) -> bool {
    let (host, port) = if let Some(rest) = value.strip_prefix('[') {
        let Some((address, tail)) = rest.split_once(']') else {
            return false;
        };
        let Ok(ip) = address.parse::<Ipv6Addr>() else {
            return false;
        };
        if canonical && address != ip.to_string() {
            return false;
        }
        let port = if tail.is_empty() {
            None
        } else {
            let Some(port) = tail.strip_prefix(':') else {
                return false;
            };
            Some(port)
        };
        (None, port)
    } else {
        let (host, port) = value
            .split_once(':')
            .map_or((value, None), |(host, port)| (host, Some(port)));
        (Some(host), port)
    };
    if let Some(port) = port
        && (!decimal(port)
            || !port
                .parse::<u16>()
                .is_ok_and(|n| n > 0 && (!canonical || (n != 443 && n.to_string() == port))))
    {
        return false;
    }
    if let Some(host) = host {
        let name = host.strip_suffix('.').unwrap_or(host);
        if name.len() > 253
            || name.is_empty()
            || !name.split('.').all(|part| {
                !part.is_empty()
                    && part.len() <= 63
                    && !part.starts_with('-')
                    && !part.ends_with('-')
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
        {
            return false;
        }
        if canonical && (name != host || host.bytes().any(|byte| byte.is_ascii_uppercase())) {
            return false;
        }
        if canonical
            && name.rsplit('.').next().is_some_and(decimal)
            && !name
                .parse::<std::net::Ipv4Addr>()
                .is_ok_and(|ip| ip.to_string() == name)
        {
            return false;
        }
    }
    true
}

pub(super) struct Transporte {
    origem: String,
    host: String,
}

impl Transporte {
    pub(super) fn from_options(
        origin: Option<&str>,
        host: Option<&str>,
    ) -> Result<Option<Self>, String> {
        match (origin, host) {
            (None, None) => Ok(None),
            (Some(origin), Some(host))
                if origin
                    .strip_prefix("https://")
                    .is_some_and(|value| authority(value, true))
                    && authority(host, false) =>
            {
                Ok(Some(Self {
                    origem: origin.into(),
                    host: host.into(),
                }))
            }
            _ => Err("configure uma origem HTTPS canônica e um Host esperado válido".into()),
        }
    }

    pub(super) fn allows(&self, req: &Requisicao) -> bool {
        req.header("host") == Some(self.host.as_str())
            && req.header("origin") == Some(self.origem.as_str())
    }
}

fn read_status(error: io::Error) -> u16 {
    if matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    ) {
        408
    } else {
        400
    }
}

fn token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_\x60|~".contains(&byte)
}

pub(super) fn ler_pedido(reader: &mut impl Read, lim: &Limites) -> Result<Requisicao, u16> {
    let mut head = Vec::new();
    let mut byte = [0];
    let mut lines = 0;
    loop {
        reader.read_exact(&mut byte).map_err(read_status)?;
        head.push(byte[0]);
        if head.len() > lim.cabeca {
            return Err(431);
        }
        if byte == *b"\n" {
            lines += 1;
            if lines > lim.linhas + 2 {
                return Err(431);
            }
        }
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let head = std::str::from_utf8(&head[..head.len() - 4]).map_err(|_| 400u16)?;
    let mut lines = head.split("\r\n");
    let mut request = lines.next().ok_or(400u16)?.split(' ');
    let (Some(method), Some(path), Some("HTTP/1.1"), None) = (
        request.next(),
        request.next(),
        request.next(),
        request.next(),
    ) else {
        return Err(400);
    };
    if !path.starts_with('/')
        || path
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte.is_ascii_whitespace())
        || method.is_empty()
    {
        return Err(400);
    }
    if !matches!(method, "GET" | "POST") {
        return Err(405);
    }

    let mut req = Requisicao {
        metodo: method.into(),
        rota: path.into(),
        cabecalhos: Vec::new(),
        corpo: Vec::new(),
    };
    let mut length = None;
    let mut transfer = false;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(400u16)?;
        let value = value.trim_matches([' ', '\t']);
        if name.is_empty()
            || !name.bytes().all(token)
            || value
                .bytes()
                .any(|byte| byte.is_ascii_control() && byte != b'\t')
        {
            return Err(400);
        }
        let name = name.to_ascii_lowercase();
        match name.as_str() {
            "transfer-encoding" => transfer = true,
            "content-length" => {
                if length.is_some() || !decimal(value) {
                    return Err(400);
                }
                length = Some(value.parse::<usize>().unwrap_or(usize::MAX));
            }
            _ => {}
        }
        req.cabecalhos.push((name, value.to_owned()));
    }
    if !req
        .header("host")
        .is_some_and(|host| authority(host, false))
    {
        return Err(400);
    }
    if transfer || method == "POST" && length.is_none() {
        return Err(411);
    }
    let length = length.unwrap_or(0);
    if length > lim.corpo {
        return Err(413);
    }
    req.corpo.resize(length, 0);
    reader.read_exact(&mut req.corpo).map_err(read_status)?;
    Ok(req)
}

pub(super) struct Prazo<'a> {
    pub(super) socket: &'a mut TcpStream,
    pub(super) deadline: Instant,
}

impl Read for Prazo<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        self.socket.set_read_timeout(Some(remaining))?;
        self.socket.read(bytes)
    }
}

pub(super) struct Resposta {
    pub(super) status: u16,
    headers: Vec<(&'static str, String)>,
    data: Arc<[u8]>,
    range: Range<usize>,
}

impl Resposta {
    fn new(status: u16, kind: &str, data: Arc<[u8]>, trusted_page: bool, prototype: bool) -> Self {
        let headers = vec![
            ("Content-Type", kind.into()),
            ("Cache-Control", "no-store".into()),
            ("X-Content-Type-Options", "nosniff".into()),
            (
                "Referrer-Policy",
                if trusted_page {
                    "same-origin"
                } else {
                    "no-referrer"
                }
                .into(),
            ),
            (
                "Content-Security-Policy",
                if prototype { PROTOTYPE_CSP } else { PAGE_CSP }.into(),
            ),
        ];
        let range = 0..data.len();
        Self {
            status,
            headers,
            data,
            range,
        }
    }

    pub(super) fn error(status: u16) -> Self {
        let message = match status {
            400 => "Pedido inválido.",
            401 => "Autenticação necessária.",
            403 => "Pedido recusado.",
            404 => "Página ou arquivo inexistente.",
            405 => "Método indisponível.",
            408 => "O prazo da conexão terminou.",
            411 => "Comprimento obrigatório.",
            413 => "Corpo acima do limite.",
            416 => "Intervalo fora do arquivo.",
            429 => "Aguarde para tentar entrar.",
            431 => "Cabeçalhos acima do limite.",
            503 => "Vitrine temporariamente indisponível.",
            _ => "Falha interna.",
        };
        let mut response = Self::text(status, message);
        if status == 405 {
            response.set("Allow", "GET, POST");
        }
        response
    }

    pub(super) fn html(page: String) -> Self {
        Self::new(
            200,
            "text/html; charset=utf-8",
            page.into_bytes().into(),
            true,
            false,
        )
    }

    pub(super) fn text(status: u16, text: &str) -> Self {
        Self::new(
            status,
            "text/plain; charset=utf-8",
            text.as_bytes().into(),
            false,
            false,
        )
    }

    pub(super) fn set(&mut self, name: &'static str, value: impl Into<String>) {
        self.headers.push((name, value.into()));
    }

    pub(super) fn body(&self) -> &[u8] {
        &self.data[self.range.clone()]
    }

    #[cfg(test)]
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    pub(super) fn asset(kind: &str, data: Arc<[u8]>, req: &Requisicao) -> Self {
        let mut response = Self::new(200, kind, data, false, kind.starts_with("text/html"));
        if kind.starts_with("video/") {
            let has_range = req.cabecalhos.iter().any(|(name, _)| name == "range");
            let size = response.data.len();
            if has_range {
                if let Some((first, last)) = req
                    .header("range")
                    .and_then(|value| video_range(value, size))
                {
                    response.status = 206;
                    response.range = first..last + 1;
                    response.set("Content-Range", format!("bytes {first}-{last}/{size}"));
                } else {
                    response = Self::error(416);
                    response.set("Content-Range", format!("bytes */{size}"));
                }
            }
            response.set("Accept-Ranges", "bytes");
        }
        response
    }

    fn write(self, socket: &mut TcpStream, limit: Duration) -> io::Result<()> {
        use std::fmt::Write as _;
        let reason = match self.status {
            200 => "OK",
            206 => "Partial Content",
            303 => "See Other",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            408 => "Request Timeout",
            411 => "Length Required",
            413 => "Content Too Large",
            416 => "Range Not Satisfiable",
            429 => "Too Many Requests",
            431 => "Request Header Fields Too Large",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        };
        let body = self.body();
        let mut head = format!(
            "HTTP/1.1 {} {reason}\r\nConnection: close\r\nContent-Length: {}\r\n",
            self.status,
            body.len()
        );
        for (name, value) in &self.headers {
            let _ = write!(head, "{name}: {value}\r\n");
        }
        head.push_str("\r\n");
        let deadline = Instant::now() + limit;
        for part in [head.as_bytes(), body] {
            let mut remaining_bytes = part;
            while !remaining_bytes.is_empty() {
                let remaining_time = deadline.saturating_duration_since(Instant::now());
                if remaining_time.is_zero() {
                    return Err(io::Error::from(io::ErrorKind::TimedOut));
                }
                socket.set_write_timeout(Some(remaining_time))?;
                let written = socket.write(remaining_bytes)?;
                if written == 0 {
                    return Err(io::Error::from(io::ErrorKind::WriteZero));
                }
                remaining_bytes = &remaining_bytes[written..];
            }
        }
        Ok(())
    }
}

fn video_range(header: &str, size: usize) -> Option<(usize, usize)> {
    let (start, end) = header.strip_prefix("bytes=")?.split_once('-')?;
    if !decimal(start) || (!end.is_empty() && !decimal(end)) {
        return None;
    }
    let start: usize = start.parse().ok()?;
    let last = if end.is_empty() {
        size.checked_sub(1)?
    } else {
        end.parse().ok()?
    };
    (start <= last && last < size).then_some((start, last))
}

pub(super) fn abrir(port: u16) -> io::Result<TcpListener> {
    TcpListener::bind((ENDERECO, port))
}

struct Active(Arc<AtomicUsize>);

impl Drop for Active {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn log(method: &str, route: &str, status: u16) {
    eprintln!("pedido: {method} {route} {status}");
}

pub(super) fn servir(
    listener: TcpListener,
    state: Arc<Mutex<Vitrine>>,
    limits: Limites,
    stop: impl Fn() -> Result<Option<&'static str>, String>,
) -> Result<&'static str, String> {
    listener
        .set_nonblocking(true)
        .map_err(|_| "falha ao configurar escuta")?;
    let active = Arc::new(AtomicUsize::new(0));
    let limits = Arc::new(limits);
    let mut workers: Vec<JoinHandle<()>> = Vec::new();
    let start = Instant::now();
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "relógio inválido")?
        .as_secs();
    let stopped = 'accept: loop {
        let mut index = 0;
        while index < workers.len() {
            if workers[index].is_finished() {
                if workers.swap_remove(index).join().is_err() {
                    break 'accept Err("conexão terminou inesperadamente".into());
                }
            } else {
                index += 1;
            }
        }
        if state.try_lock().is_ok_and(|ctx| ctx.registro.fatal) || state.is_poisoned() {
            break Err("falha de integridade no registro".into());
        }
        match stop() {
            Ok(None) => {}
            Ok(Some(reason)) => break Ok(reason),
            Err(error) => break Err(error),
        }
        let mut socket = match listener.accept() {
            Ok((socket, _)) => socket,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            Err(_) => break Err("falha ao aceitar conexão".into()),
        };
        match stop() {
            Ok(None) => {}
            Ok(Some(reason)) => break Ok(reason),
            Err(error) => break Err(error),
        }
        if socket.set_nonblocking(false).is_err() {
            log("desconhecido", "desconhecida", 503);
            continue;
        }
        if active.load(Ordering::Acquire) >= limits.conexoes {
            log("desconhecido", "desconhecida", 503);
            let _ = Resposta::error(503).write(&mut socket, Duration::from_millis(50));
            continue;
        }
        let admission = Instant::now();
        active.fetch_add(1, Ordering::AcqRel);
        let slot = Active(active.clone());
        let limits = limits.clone();
        let state = state.clone();
        let child = thread::Builder::new().spawn(move || {
            let _slot = slot;
            let mut reader = Prazo {
                socket: &mut socket,
                deadline: admission + limits.prazo,
            };
            let response = match ler_pedido(&mut reader, &limits) {
                Ok(req) => {
                    let answer = state.lock().map_or_else(
                        |_| Resposta::error(500),
                        |mut ctx| {
                            responder(
                                &req,
                                &mut ctx,
                                wall.saturating_add(start.elapsed().as_secs()),
                            )
                        },
                    );
                    log(&req.metodo, req.log_route(), answer.status);
                    answer
                }
                Err(status) => {
                    log("desconhecido", "desconhecida", status);
                    Resposta::error(status)
                }
            };
            let _ = response.write(&mut socket, limits.escrita);
        });
        match child {
            Ok(worker) => workers.push(worker),
            Err(_) => break Err("falha ao admitir conexão".into()),
        }
    };
    drop(listener);
    let mut worker_failed = false;
    for worker in workers {
        worker_failed |= worker.join().is_err();
    }
    if worker_failed || state.lock().map_or(true, |ctx| ctx.registro.fatal) {
        return Err("falha de integridade no registro".into());
    }
    stopped
}
