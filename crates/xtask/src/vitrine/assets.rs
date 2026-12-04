use super::{Etapa, Voto, git, sha, valid_id, valid_round_id, valid_sha};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const ROUND: &str = "rodada.json";
pub(super) const MANIFEST: &str = "manifesto.json";
const VALUES: &str = "valores.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rodada {
    pub(super) rodada: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "revision"
    )]
    pub(super) revisao: Option<String>,
    pub(super) itens: Vec<Item>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Item {
    pub(super) id: String,
    #[serde(default)]
    pub(super) nome: String,
    #[serde(default)]
    pub(super) finalidade: String,
    pub(super) etapa: Etapa,
    pub(super) opcoes: Vec<Opcao>,
}

fn revision<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Opcao {
    pub(super) id: String,
    pub(super) titulo: String,
    pub(super) arquivos: Vec<String>,
    /// Conferência: captura do protótipo aceito para cada PNG de `arquivos`, na mesma ordem.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) aprovado: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) nota: Option<String>,
}

impl Opcao {
    fn files(&self) -> impl Iterator<Item = &String> {
        self.arquivos.iter().chain(&self.aprovado)
    }
}

/// Largura declarada no IHDR, logo após a assinatura PNG.
fn png_width(bytes: &[u8]) -> Option<u32> {
    if bytes.get(..8)? != b"\x89PNG\r\n\x1a\n" || bytes.get(12..16)? != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    (width > 0).then_some(width)
}

fn base_name(name: &str) -> bool {
    let valid_start = name
        .as_bytes()
        .first()
        .is_some_and(|&c| c.is_ascii_lowercase() || c.is_ascii_digit());
    valid_start
        && name.len() <= 64
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_'))
        && !matches!(
            name,
            "con"
                | "prn"
                | "aux"
                | "nul"
                | "com1"
                | "com2"
                | "com3"
                | "com4"
                | "com5"
                | "com6"
                | "com7"
                | "com8"
                | "com9"
                | "lpt1"
                | "lpt2"
                | "lpt3"
                | "lpt4"
                | "lpt5"
                | "lpt6"
                | "lpt7"
                | "lpt8"
                | "lpt9"
        )
}

pub(super) fn served_type(name: &str) -> Option<&'static str> {
    let (stem, ext) = name.split_once('.')?;
    if !base_name(stem) {
        return None;
    }
    match ext {
        "html" => Some("text/html; charset=utf-8"),
        "png" => Some("image/png"),
        "mp4" => Some("video/mp4"),
        "webm" => Some("video/webm"),
        _ => None,
    }
}

fn is_values(name: &str) -> bool {
    name == VALUES || name.strip_suffix("-valores.json").is_some_and(base_name)
}

impl Rodada {
    fn validate(&self) -> Result<(), String> {
        if !valid_round_id(&self.rodada) || self.itens.is_empty() {
            return Err("rodada: ID ou lista de itens inválida".into());
        }
        let mut items = BTreeSet::new();
        for item in &self.itens {
            if !valid_id(&item.id) || !items.insert(&item.id) {
                return Err("rodada: ID de item inválido ou repetido".into());
            }
            let error = |field| format!("item {}: {field}", item.id);
            if item.nome.trim().is_empty() {
                return Err(error("nome vazio"));
            }
            if item.finalidade.trim().is_empty() {
                return Err(error("finalidade vazia"));
            }
            let correct_options = match item.etapa {
                Etapa::Ideia => (3..=5).contains(&item.opcoes.len()) && self.revisao.is_none(),
                Etapa::Conferencia => {
                    item.opcoes.len() == 1 && self.revisao.as_deref().is_some_and(valid_sha)
                }
            };
            if !correct_options {
                return Err(error("etapa, número de opções ou revisão inválida"));
            }
            let mut ids = BTreeSet::new();
            for option in &item.opcoes {
                if !valid_id(&option.id)
                    || !ids.insert(&option.id)
                    || option.titulo.trim().is_empty()
                {
                    return Err(error("ID ou título de opção inválido"));
                }
                if option.files().collect::<BTreeSet<_>>().len()
                    != option.arquivos.len() + option.aprovado.len()
                {
                    return Err(error("arquivo repetido"));
                }
                let mut html = 0;
                let mut png = 0;
                let mut values = 0;
                for name in &option.arquivos {
                    match served_type(name) {
                        Some("text/html; charset=utf-8") => html += 1,
                        Some("image/png") => png += 1,
                        Some(_) => {}
                        None if is_values(name) => values += 1,
                        None => return Err(error("nome de arquivo inválido")),
                    }
                }
                let correct_files = match item.etapa {
                    Etapa::Ideia => {
                        let needs_values = self.rodada.eq_ignore_ascii_case("r0")
                            && matches!(
                                item.id.as_str(),
                                "paleta" | "tipografia" | "molas" | "forma"
                            );
                        html == 1
                            && option.arquivos.len() == html + values
                            && values <= 1
                            && (!needs_values || values == 1)
                            && option.aprovado.is_empty()
                    }
                    // `aprovado` vazio só em snapshot anterior ao campo; a captura nova o exige.
                    Etapa::Conferencia => {
                        (2..=4).contains(&option.arquivos.len())
                            && html == 0
                            && values == 0
                            && png > 0
                            && (option.aprovado.is_empty() || option.aprovado.len() == png)
                            // Cada aprovado pareia por posição com o implementado do mesmo tema.
                            && option
                                .aprovado
                                .iter()
                                .zip(option.arquivos.iter().filter(|name| served_type(name) == Some("image/png")))
                                .all(|(approved, shown)| theme(approved) == theme(shown))
                            && option
                                .aprovado
                                .iter()
                                .all(|name| served_type(name) == Some("image/png"))
                    }
                };
                if !correct_files {
                    return Err(error("arquivos incompatíveis com a etapa"));
                }
            }
        }
        Ok(())
    }

    fn files(&self) -> BTreeSet<&str> {
        self.itens
            .iter()
            .flat_map(|item| &item.opcoes)
            .flat_map(Opcao::files)
            .map(String::as_str)
            .collect()
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifesto {
    pub(super) rodada: Rodada,
    hashes: BTreeMap<String, String>,
}

impl Manifesto {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let manifest: Self = serde_json::from_slice(bytes).map_err(|_| "manifesto inválido")?;
        manifest.rodada.validate()?;
        if manifest
            .hashes
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            != manifest.rodada.files()
            || !manifest
                .hashes
                .values()
                .all(|value| super::valid_hex(value, 64))
            || serde_json::to_vec(&manifest).map_err(|_| "manifesto inválido")? != bytes
        {
            return Err("manifesto inválido".into());
        }
        Ok(manifest)
    }

    pub(super) fn verify_all(&self, root: &Path) -> Result<(), String> {
        for (name, expected) in &self.hashes {
            if &sha(&read_regular(root, name)?) != expected {
                return Err("arquivo diverge do manifesto".into());
            }
        }
        Ok(())
    }

    pub(super) fn verify_option(
        &self,
        root: &Path,
        vote: &Voto,
        accepted: bool,
    ) -> Result<(), String> {
        let option = self
            .rodada
            .itens
            .iter()
            .find(|item| item.id == vote.item && item.etapa == vote.etapa)
            .and_then(|item| item.opcoes.iter().find(|option| option.id == vote.opcao))
            .ok_or("opção ausente do manifesto")?;
        for name in option.files() {
            let local = if accepted && is_values(name) {
                VALUES
            } else {
                name
            };
            if sha(&read_regular(root, local)?) != self.hashes[name] {
                return Err("arquivo diverge do manifesto".into());
            }
        }
        Ok(())
    }
}

pub(super) struct Snapshot {
    pub(super) manifest: Manifesto,
    pub(super) material: String,
    manifest_bytes: Vec<u8>,
    files: BTreeMap<String, Arc<[u8]>>,
}

impl Snapshot {
    pub(super) fn capture(source: &Path, git_dir: &Path) -> Result<Self, String> {
        let source = safe_dir(source)?;
        let round: Rodada = serde_json::from_slice(&read_regular(&source, ROUND)?)
            .map_err(|_| "rodada.json inválida")?;
        round.validate()?;
        if round.itens.iter().any(|item| {
            item.etapa == Etapa::Conferencia
                && item.opcoes.iter().any(|option| option.aprovado.is_empty())
        }) {
            return Err("conferência: liste em aprovado as capturas do protótipo aceito".into());
        }
        if let Some(revision) = &round.revisao {
            clean_revision(git_dir, revision)?;
        }
        let mut hashes = BTreeMap::new();
        let mut files = BTreeMap::new();
        for name in round.files() {
            let bytes = read_regular(&source, name)?;
            if is_values(name) && serde_json::from_slice::<serde_json::Value>(&bytes).is_err() {
                return Err("arquivo de valores inválido".into());
            }
            // A página põe aprovado e implementado na mesma escala a partir dessa largura.
            if served_type(name) == Some("image/png") && png_width(&bytes).is_none() {
                return Err("PNG inválido".into());
            }
            hashes.insert(name.to_owned(), sha(&bytes));
            files.insert(name.to_owned(), bytes.into());
        }
        if let Some(revision) = &round.revisao {
            clean_revision(git_dir, revision)?;
        }
        let manifest = Manifesto {
            rodada: round,
            hashes,
        };
        let manifest_bytes =
            serde_json::to_vec(&manifest).map_err(|_| "falha ao serializar manifesto")?;
        Ok(Self {
            material: sha(&manifest_bytes),
            manifest,
            manifest_bytes,
            files,
        })
    }

    pub(super) fn persist(&self, dest: &Path, source: &Path) -> Result<(), String> {
        let dest = absolute(dest)?;
        let parent = safe_dir(dest.parent().ok_or("destino do snapshot inválido")?)?;
        let name = dest.file_name().ok_or("destino do snapshot inválido")?;
        let dest = parent.join(name);
        if path_is_within(&dest, &safe_dir(source)?) {
            return Err("destino do snapshot deve ficar fora da origem".into());
        }
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            let mut builder = builder;
            std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
            builder
        };
        builder
            .create(&dest)
            .map_err(|_| "destino do snapshot deve ser novo e privado")?;
        let dest = safe_dir(&dest)?;
        for (name, bytes) in &self.files {
            write_new(&dest, name, bytes)?;
        }
        // O manifesto só aparece após a conclusão da cópia.
        write_new(&dest, MANIFEST, &self.manifest_bytes)?;
        let (_, manifest) = read_manifest(&dest, MANIFEST, &self.material)?;
        manifest.verify_all(&dest)
    }

    pub(super) fn asset(&self, item: &str, name: &str) -> Option<Arc<[u8]>> {
        served_type(name)?;
        let listed = self
            .manifest
            .rodada
            .itens
            .iter()
            .find(|entry| entry.id == item)?
            .opcoes
            .iter()
            .any(|option| option.files().any(|entry| entry == name));
        listed.then(|| self.files[name].clone())
    }

    pub(super) fn png_width(&self, name: &str) -> Option<u32> {
        png_width(self.files.get(name)?)
    }
}

fn clean_revision(dir: &Path, revision: &str) -> Result<(), String> {
    let output = |args: &[&str]| {
        let out = git()
            .current_dir(dir)
            .args(args)
            .output()
            .map_err(|_| "falha ao consultar Git")?;
        out.status
            .success()
            .then_some(out.stdout)
            .ok_or("falha ao consultar Git")
    };
    let head = output(&["rev-parse", "--verify", "HEAD^{commit}"])?;
    if head.strip_suffix(b"\n") != Some(revision.as_bytes())
        || !output(&[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ])?
        .is_empty()
    {
        return Err("a conferência exige checkout limpo na revisão informada".into());
    }
    Ok(())
}

pub(super) fn read_manifest(
    dir: &Path,
    name: &str,
    material: &str,
) -> Result<(PathBuf, Manifesto), String> {
    let dir = safe_dir(dir)?;
    let bytes = read_regular(&dir, name)?;
    if sha(&bytes) != material {
        return Err("manifesto diverge do material".into());
    }
    Ok((dir, Manifesto::parse(&bytes)?))
}

pub(crate) fn absolute(path: &Path) -> Result<PathBuf, String> {
    if path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err("caminho inválido".into());
    }
    std::path::absolute(path).map_err(|_| "caminho inválido".into())
}

pub(super) fn redirected(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0 || metadata.is_symlink()
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

pub(crate) fn safe_dir(path: &Path) -> Result<PathBuf, String> {
    let path = absolute(path)?;
    for ancestor in path.ancestors().filter(|part| !part.as_os_str().is_empty()) {
        let metadata = fs::symlink_metadata(ancestor).map_err(|_| "diretório inacessível")?;
        if !metadata.is_dir() || redirected(&metadata) {
            return Err("diretório redirecionado ou inválido".into());
        }
    }
    let canonical = fs::canonicalize(&path).map_err(|_| "diretório inacessível")?;
    #[cfg(windows)]
    let same_dir = folded_windows_path(&canonical) == folded_windows_path(&path);
    #[cfg(not(windows))]
    let same_dir = canonical == path;
    if !same_dir {
        return Err("diretório redirecionado ou inválido".into());
    }
    Ok(canonical)
}

#[cfg(windows)]
fn folded_windows_path(path: &Path) -> PathBuf {
    let string = path.as_os_str().to_string_lossy();
    let normalized = if let Some(rest) = string.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        string.strip_prefix(r"\\?\").unwrap_or(&string).to_owned()
    };
    PathBuf::from(normalized.to_lowercase())
}

pub(crate) fn path_is_within(path: &Path, dir: &Path) -> bool {
    #[cfg(windows)]
    {
        folded_windows_path(path).starts_with(folded_windows_path(dir))
    }
    #[cfg(not(windows))]
    path.starts_with(dir)
}

fn contained_regular_file(file: &File, path: &Path, metadata: &fs::Metadata) -> bool {
    if !metadata.is_file() || redirected(metadata) {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        use std::os::windows::io::{AsRawHandle, RawHandle};
        #[repr(C)]
        struct HandleInformation {
            attributes: u32,
            timestamps: [u32; 6],
            volume: u32,
            size: [u32; 2],
            links: u32,
            index: [u32; 2],
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetFileInformationByHandle(handle: RawHandle, info: *mut HandleInformation) -> i32;
            fn GetFinalPathNameByHandleW(
                handle: RawHandle,
                buffer: *mut u16,
                length: u32,
                flags: u32,
            ) -> u32;
        }
        let mut information = std::mem::MaybeUninit::<HandleInformation>::uninit();
        let mut buffer = vec![0u16; 32768];
        // O handle permanece válido e ambos os destinos de escrita têm o tamanho exigido.
        let length = unsafe {
            if GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) == 0
                || information.assume_init().links != 1
            {
                return false;
            }
            GetFinalPathNameByHandleW(
                file.as_raw_handle(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                0,
            )
        } as usize;
        if length == 0 || length >= buffer.len() {
            return false;
        }
        let opened = std::ffi::OsString::from_wide(&buffer[..length]);
        Path::new(&opened) == path
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::MetadataExt;
        metadata.nlink() == 1
            && fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd()))
                .is_ok_and(|opened| opened == path)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (file, path);
        false
    }
}

pub(crate) fn open_regular(path: &Path, mut options: OpenOptions) -> Result<File, String> {
    let read_error = || "arquivo ausente, redirecionado ou ilegível".to_owned();
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !redirected(&metadata) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err(read_error()),
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000).share_mode(3);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NONBLOCK impede que uma troca por FIFO bloqueie a abertura.
        options.custom_flags(0x20800);
    }
    let file = options.open(path).map_err(|_| read_error())?;
    let opened = file.metadata().map_err(|_| read_error())?;
    if !contained_regular_file(&file, path, &opened) {
        return Err(read_error());
    }
    Ok(file)
}

pub(super) fn read_regular(parent: &Path, name: &str) -> Result<Vec<u8>, String> {
    let mut options = OpenOptions::new();
    options.read(true);
    let mut file = open_regular(&parent.join(name), options)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| "falha ao ler arquivo")?;
    Ok(bytes)
}

fn write_new(parent: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    let path = parent.join(name);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = open_regular(&path, options)?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "falha ao guardar snapshot".into())
}

/// 2 = escuro, 1 = claro, 0 = sem tema no nome.
pub(super) fn theme(name: &str) -> u8 {
    if name.contains("escuro") {
        2
    } else {
        u8::from(name.contains("claro"))
    }
}
