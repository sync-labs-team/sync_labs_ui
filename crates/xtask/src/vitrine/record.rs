use super::assets::{MANIFEST, absolute, read_manifest, safe_dir};
use super::{
    Etapa, Revisor, Veredito, Voto, options, required, valid_hex, valid_id, valid_round_id,
    valid_sha,
};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const DEFAULT_RECORD: &str = "docs/aprovacao/registro.jsonl";

#[cfg(test)]
type TestAppend = Box<dyn FnOnce(&mut File, &[u8]) -> io::Result<()> + Send>;

// The lock belongs to the logical record owner, not the lifetime of the
// underlying open-file description. A duplicate descriptor (e.g. a concurrent
// fork on Unix) can outlive this owner. Unlock before closing our descriptor.
struct RecordLock(File);

impl Drop for RecordLock {
    fn drop(&mut self) {
        // Drop cannot return an error; closing the descriptor still provides
        // the platform's normal cleanup if explicit unlock fails.
        let _ = self.0.unlock();
    }
}

pub(super) struct Registro {
    file: RecordLock,
    pending: PathBuf,
    pub(super) votes: Vec<Voto>,
    pub(super) fatal: bool,
    #[cfg(test)]
    pub(super) test_append: Option<TestAppend>,
}

impl Registro {
    pub(super) fn open(path: &Path, writer: bool) -> Result<Self, String> {
        let path = absolute(path)?;
        let dir = safe_dir(path.parent().ok_or("registro inválido")?)?;
        let path = dir.join(path.file_name().ok_or("registro inválido")?);
        let pending = path.with_extension("jsonl.pendente");
        let mut builder = OpenOptions::new();
        builder
            .read(true)
            .write(writer)
            .create(writer)
            .truncate(false);
        let file = super::assets::open_regular(&path, builder)?;
        let busy = |_| "registro ocupado ou ilegível";
        if writer {
            file.try_lock().map_err(busy)?;
        } else {
            file.try_lock_shared().map_err(busy)?;
        }
        let mut file = RecordLock(file);
        if !matches!(fs::symlink_metadata(&pending), Err(error) if error.kind() == io::ErrorKind::NotFound)
        {
            return Err("registro com append pendente; verifique a integridade".into());
        }
        let mut bytes = Vec::new();
        file.0
            .read_to_end(&mut bytes)
            .map_err(|_| "registro ilegível")?;
        let votes = parse_votes(&bytes)?;
        Ok(Self {
            file,
            pending,
            votes,
            fatal: false,
            #[cfg(test)]
            test_append: None,
        })
    }

    #[cfg(test)]
    pub(super) fn duplicate_descriptor(&self) -> File {
        self.file.0.try_clone().unwrap()
    }

    pub(super) fn append(&mut self, vote: Voto) -> Result<(), String> {
        fn restore(file: &mut File, previous: u64) -> io::Result<()> {
            file.set_len(previous).and_then(|_| file.sync_data())
        }
        #[cfg(test)]
        if let Some(write) = self.test_append.take() {
            return self.append_with(vote, write, restore);
        }
        self.append_with(
            vote,
            |file, line| file.write_all(line).and_then(|_| file.sync_data()),
            restore,
        )
    }

    pub(super) fn append_with(
        &mut self,
        vote: Voto,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
        restore: impl FnOnce(&mut File, u64) -> io::Result<()>,
    ) -> Result<(), String> {
        if self.fatal {
            return Err("registro bloqueado".into());
        }
        let mut line = serde_json::to_vec(&vote).map_err(|_| "voto inválido")?;
        line.push(b'\n');
        let previous = self
            .file
            .0
            .seek(SeekFrom::End(0))
            .map_err(|_| "registro ilegível")?;
        let marker = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.pending)
            .map_err(|_| "falha ao sinalizar append no registro")?;
        marker.sync_all().map_err(|_| {
            self.fatal = true;
            "falha ao sinalizar append no registro"
        })?;
        drop(marker);
        if write(&mut self.file.0, &line).is_err() {
            if restore(&mut self.file.0, previous).is_err()
                || fs::remove_file(&self.pending).is_err()
            {
                self.fatal = true;
            }
            return Err("falha ao persistir o voto".into());
        }
        if fs::remove_file(&self.pending).is_err() {
            self.fatal = true;
            return Err("falha ao finalizar o voto".into());
        }
        self.votes.push(vote);
        Ok(())
    }
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || ![&bytes[..4], &bytes[5..7], &bytes[8..]]
            .iter()
            .all(|part| part.iter().all(u8::is_ascii_digit))
    {
        return false;
    }
    let year = value[..4].parse::<u32>().unwrap_or(0);
    let month = value[5..7].parse::<usize>().unwrap_or(0);
    let day = value[8..].parse::<u8>().unwrap_or(0);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
        0,
        31,
        28 + u8::from(leap),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    year >= 1970 && day > 0 && days.get(month).is_some_and(|max| day <= *max)
}

fn parse_votes(bytes: &[u8]) -> Result<Vec<Voto>, String> {
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        return Err("última linha do registro incompleta".into());
    }
    bytes
        .split_inclusive(|&byte| byte == b'\n')
        .map(|line| {
            let vote: Voto = serde_json::from_slice(line).map_err(|_| "registro inválido")?;
            if !valid_id(&vote.item)
                || !valid_round_id(&vote.rodada)
                || !valid_id(&vote.opcao)
                || !valid_hex(&vote.material, 64)
                || !valid_date(&vote.data)
                || !vote.veredito.valid_for(vote.etapa, &vote.texto)
                || match vote.etapa {
                    Etapa::Ideia => vote.revisao.is_some(),
                    Etapa::Conferencia => !vote.revisao.as_deref().is_some_and(valid_sha),
                }
            {
                return Err("registro inválido".into());
            }
            Ok(vote)
        })
        .collect()
}

pub(super) fn latest<'a>(
    votes: &'a [Voto],
    item: &str,
    round: &str,
    stage: Etapa,
    material: &str,
) -> [Option<&'a Voto>; 2] {
    Revisor::ALL.map(|revisor| {
        votes.iter().rev().find(|vote| {
            vote.revisor == Some(revisor)
                && vote.item == item
                && vote.rodada == round
                && vote.etapa == stage
                && vote.material == material
        })
    })
}

pub(super) fn consensus<'a>(
    latest: [Option<&'a Voto>; 2],
    revision: Option<&str>,
) -> Option<&'a Voto> {
    let [Some(a), Some(b)] = latest else {
        return None;
    };
    (a.revisao.as_deref() == revision
        && b.revisao.as_deref() == revision
        && a.veredito == Veredito::Aceitar
        && b.veredito == Veredito::Aceitar
        && a.opcao == b.opcao)
        .then_some(a)
}

pub(super) fn approved(args: &[&str], root: &Path) -> Result<String, String> {
    let args = options(
        args,
        &[
            "--item",
            "--etapa",
            "--rodada",
            "--material",
            "--revisao",
            "--snapshot",
            "--registro",
        ],
    )?;
    let item = required(&args, "--item")?;
    let round = required(&args, "--rodada")?;
    let stage = match required(&args, "--etapa")? {
        "ideia" => Etapa::Ideia,
        "conferencia" => Etapa::Conferencia,
        _ => return Err("etapa inválida".into()),
    };
    let material = required(&args, "--material")?;
    if !valid_id(item) || !valid_round_id(round) || !valid_hex(material, 64) {
        return Err("item, rodada ou material inválido".into());
    }
    let revision = args.get("--revisao").copied();
    let custom_snapshot = args.get("--snapshot").copied();
    if match stage {
        Etapa::Ideia => revision.is_some() || custom_snapshot.is_some(),
        Etapa::Conferencia => !revision.is_some_and(valid_sha) || custom_snapshot.is_none(),
    } {
        return Err("revisão ou snapshot incompatível com a etapa".into());
    }

    let record_path = record_path(&args, root);
    let record = Registro::open(&record_path, false)?;
    let vote = consensus(
        latest(&record.votes, item, round, stage, material),
        revision,
    )
    .ok_or("consenso ausente para a revisão exata")?;

    let approval = root.join("docs/aprovacao");
    let (snapshot_dir, manifest) = if let Some(folder) = custom_snapshot {
        read_manifest(Path::new(folder), MANIFEST, material)?
    } else {
        read_manifest(
            &approval.join("manifestos"),
            &format!("{round}.json"),
            material,
        )?
    };
    if manifest.rodada.rodada != round || manifest.rodada.revisao.as_deref() != revision {
        return Err("rodada ou revisão diverge do manifesto".into());
    }
    let accepted_dir = if stage == Etapa::Ideia {
        safe_dir(&approval.join("aceitas").join(item))?
    } else {
        snapshot_dir
    };
    if stage == Etapa::Conferencia {
        manifest.verify_all(&accepted_dir)?;
    }
    manifest.verify_option(&accepted_dir, vote, stage == Etapa::Ideia)?;
    let revision = revision.map_or(String::new(), |value| format!(" revisao={value}"));
    Ok(format!(
        "aprovado: rodada={round} opcao={} material={material}{revision}",
        vote.opcao
    ))
}

pub(super) fn record_path(args: &super::Options<'_>, root: &Path) -> PathBuf {
    args.get("--registro")
        .map_or_else(|| root.join(DEFAULT_RECORD), PathBuf::from)
}
