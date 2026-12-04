use crate::vitrine::{git as git_command, pin_env};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;

const INCOMPLETE: &str = "varredura incompleta";

fn run_git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, &'static str> {
    let result = git_command()
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|_| INCOMPLETE)?;
    result
        .status
        .success()
        .then_some(result.stdout)
        .ok_or(INCOMPLETE)
}

fn oid(value: &str) -> bool {
    matches!(value.len(), 40 | 64)
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn contains(bytes: &[u8], pattern: &[u8]) -> bool {
    bytes.windows(pattern.len()).any(|part| part == pattern)
}

struct Patterns<'a> {
    literals: Vec<&'a [u8]>,
    longest: usize,
}

impl<'a> Patterns<'a> {
    fn new(pin: &'a [u8; 4], others: &'a [u8]) -> Result<Self, &'static str> {
        let mut literals: Vec<&[u8]> = vec![pin];
        for line in others.split(|&b| b == b'\n') {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.len() > 4096 || line.contains(&0) {
                return Err("arquivo de padrões inválido");
            }
            if !line.is_empty() {
                literals.push(line);
            }
        }
        let longest = literals.iter().map(|line| line.len()).max().unwrap_or(4);
        Ok(Self { literals, longest })
    }

    fn matches(&self, mut reader: impl Read) -> Result<(bool, bool), &'static str> {
        let mut chunk = vec![0; self.longest - 1 + 64 * 1024];
        let mut history = 0;
        let mut pin = false;
        let mut other = false;
        loop {
            let read = reader.read(&mut chunk[history..]).map_err(|_| INCOMPLETE)?;
            if read == 0 {
                break;
            }
            let end = history + read;
            let current = &chunk[..end];
            pin |= contains(current, self.literals[0]);
            other |= self.literals[1..]
                .iter()
                .any(|pattern| contains(current, pattern));
            history = end.min(self.longest - 1);
            chunk.copy_within(end - history..end, 0);
        }
        Ok((pin, other))
    }
}

#[derive(Default)]
struct Counts {
    examined: usize,
    pin: usize,
    other: usize,
}

impl Counts {
    fn add(&mut self, (pin, other): (bool, bool)) {
        self.examined += 1;
        self.pin += usize::from(pin);
        self.other += usize::from(other);
    }

    fn report(&self, surface: &str) {
        println!(
            "verificar-exposicao: {surface} examinados={} pin={} padrões={}",
            self.examined, self.pin, self.other
        );
    }

    fn has_matches(&self) -> bool {
        self.pin != 0 || self.other != 0
    }
}

fn references(
    dir: &Path,
    inventory: Option<&[u8]>,
    patterns: &Patterns<'_>,
) -> Result<(BTreeSet<String>, Counts), &'static str> {
    let head = run_git(dir, &["rev-parse", "--verify", "HEAD"])?;
    let head = std::str::from_utf8(&head)
        .map_err(|_| INCOMPLETE)?
        .trim_end();
    if !oid(head) {
        return Err(INCOMPLETE);
    }
    let entries = run_git(
        dir,
        &["for-each-ref", "--format=%(objectname)%00%(refname)"],
    )?;
    let entries = std::str::from_utf8(&entries).map_err(|_| INCOMPLETE)?;
    let mut refs = BTreeMap::new();
    let mut counts = Counts::default();
    for line in entries.lines() {
        let (id, name) = line.split_once('\0').ok_or(INCOMPLETE)?;
        if !oid(id) || !name.starts_with("refs/") || refs.insert(name, id).is_some() {
            return Err(INCOMPLETE);
        }
    }
    let mut selected = BTreeSet::new();
    if let Some(inventory) = inventory {
        for line in std::str::from_utf8(inventory)
            .map_err(|_| INCOMPLETE)?
            .lines()
        {
            if line.is_empty() {
                continue;
            }
            let id = if oid(line) {
                line
            } else if line == "HEAD" {
                head
            } else {
                refs.get(line).copied().ok_or(INCOMPLETE)?
            };
            selected.insert(id.to_owned());
            counts.add(patterns.matches(line.as_bytes())?);
        }
        if selected.is_empty() {
            return Err(INCOMPLETE);
        }
    } else {
        selected.insert(head.to_owned());
        for (name, id) in refs {
            selected.insert(id.to_owned());
            counts.add(patterns.matches(name.as_bytes())?);
        }
    }
    Ok((selected, counts))
}

fn send_ids(mut input: impl Write, objects: &BTreeSet<String>) -> std::io::Result<()> {
    for value in objects {
        writeln!(input, "{value}")?;
    }
    Ok(())
}

fn reachable(dir: &Path, mut objects: BTreeSet<String>) -> Result<BTreeSet<String>, &'static str> {
    let mut child = git_command()
        .current_dir(dir)
        .args(["rev-list", "--objects", "--no-object-names", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| INCOMPLETE)?;
    let input = child.stdin.take().ok_or(INCOMPLETE)?;
    let result = std::thread::scope(|scope| {
        let sender = scope.spawn(|| send_ids(input, &objects));
        let result = child.wait_with_output().map_err(|_| INCOMPLETE)?;
        if sender.join().map_err(|_| INCOMPLETE)?.is_err() || !result.status.success() {
            return Err(INCOMPLETE);
        }
        Ok(result.stdout)
    })?;
    for line in std::str::from_utf8(&result)
        .map_err(|_| INCOMPLETE)?
        .lines()
    {
        if !oid(line) {
            return Err(INCOMPLETE);
        }
        objects.insert(line.to_owned());
    }
    Ok(objects)
}

fn scan_batch(
    reader: &mut impl BufRead,
    objects: &BTreeSet<String>,
    patterns: &Patterns<'_>,
) -> Result<Counts, &'static str> {
    let mut counts = Counts::default();
    let mut header = String::new();
    for id in objects {
        header.clear();
        reader.read_line(&mut header).map_err(|_| INCOMPLETE)?;
        let mut fields = header.strip_suffix('\n').ok_or(INCOMPLETE)?.split(' ');
        if fields.next() != Some(id)
            || !matches!(fields.next(), Some("blob" | "commit" | "tree" | "tag"))
        {
            return Err(INCOMPLETE);
        }
        let size: u64 = fields
            .next()
            .and_then(|field| field.parse().ok())
            .ok_or(INCOMPLETE)?;
        if fields.next().is_some() {
            return Err(INCOMPLETE);
        }
        let mut content = reader.take(size);
        counts.add(patterns.matches(&mut content)?);
        if content.limit() != 0 {
            return Err(INCOMPLETE);
        }
        let mut ending = [0];
        reader.read_exact(&mut ending).map_err(|_| INCOMPLETE)?;
        if ending != *b"\n" {
            return Err(INCOMPLETE);
        }
    }
    if !reader.fill_buf().map_err(|_| INCOMPLETE)?.is_empty() {
        return Err(INCOMPLETE);
    }
    Ok(counts)
}

fn scan_objects(
    dir: &Path,
    objects: &BTreeSet<String>,
    patterns: &Patterns<'_>,
) -> Result<Counts, &'static str> {
    let mut child = git_command()
        .current_dir(dir)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| INCOMPLETE)?;
    let input = child.stdin.take().ok_or(INCOMPLETE)?;
    let output = child.stdout.take().ok_or(INCOMPLETE)?;
    std::thread::scope(|scope| {
        let sender = scope.spawn(|| send_ids(input, objects));
        let result = scan_batch(&mut BufReader::new(output), objects, patterns);
        if result.is_err() {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|_| INCOMPLETE)?;
        if sender.join().map_err(|_| INCOMPLETE)?.is_err() || !status.success() {
            return Err(INCOMPLETE);
        }
        result
    })
}

fn scan_checkout(
    dir: &Path,
    paths: &[u8],
    patterns: &Patterns<'_>,
) -> Result<Counts, &'static str> {
    let mut counts = Counts::default();
    let paths = paths.strip_suffix(b"\0").unwrap_or(paths);
    if paths.is_empty() {
        return Ok(counts);
    }
    let mut examined = BTreeSet::new();
    for path in paths.split(|&b| b == 0) {
        let name = std::str::from_utf8(path).map_err(|_| INCOMPLETE)?;
        let relative = Path::new(name);
        if !relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
            || relative.as_os_str().is_empty()
        {
            return Err(INCOMPLETE);
        }
        if !examined.insert(name) {
            continue;
        }
        let path = dir.join(relative);
        let parent = crate::vitrine::assets::safe_dir(path.parent().ok_or(INCOMPLETE)?)
            .map_err(|_| INCOMPLETE)?;
        if !crate::vitrine::assets::path_is_within(&parent, dir) {
            return Err(INCOMPLETE);
        }
        let name_component = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(INCOMPLETE)?;
        let mut options = fs::OpenOptions::new();
        options.read(true);
        let file = crate::vitrine::assets::open_regular(&parent.join(name_component), options)
            .map_err(|_| INCOMPLETE)?;
        let (path_pin, path_other) = patterns.matches(name.as_bytes())?;
        let (pin, other) = patterns.matches(file)?;
        counts.add((path_pin || pin, path_other || other));
    }
    Ok(counts)
}

fn staged(dir: &Path, objects: &mut BTreeSet<String>) -> Result<(), &'static str> {
    let entries = run_git(dir, &["ls-files", "--stage", "-z"])?;
    if entries.is_empty() {
        return Ok(());
    }
    let entries = entries.strip_suffix(b"\0").ok_or(INCOMPLETE)?;
    for entry in entries.split(|&b| b == 0) {
        let head = entry.splitn(2, |&b| b == b'\t').next().ok_or(INCOMPLETE)?;
        let mut fields = std::str::from_utf8(head)
            .map_err(|_| INCOMPLETE)?
            .split(' ');
        let _mode = fields.next().ok_or(INCOMPLETE)?;
        let id = fields.next().filter(|id| oid(id)).ok_or(INCOMPLETE)?;
        if fields.next() != Some("0") || fields.next().is_some() {
            return Err(INCOMPLETE);
        }
        objects.insert(id.to_owned());
    }
    Ok(())
}

fn scan(dir: &Path, args: &[&str]) -> Result<bool, &'static str> {
    let pin = pin_env().map_err(|_| "configure o PIN com quatro dígitos ASCII")?;
    let args = crate::vitrine::options(args, &["--refs", "--padroes"])
        .map_err(|_| "argumentos inválidos")?;
    let checkout = run_git(dir, &["rev-parse", "--show-toplevel"])?;
    let checkout = PathBuf::from(
        std::str::from_utf8(&checkout)
            .map_err(|_| INCOMPLETE)?
            .trim_end_matches(['\r', '\n']),
    );
    let checkout = crate::vitrine::assets::safe_dir(&checkout).map_err(|_| INCOMPLETE)?;
    if run_git(&checkout, &["rev-parse", "--is-shallow-repository"])? != b"false\n" {
        return Err(INCOMPLETE);
    }
    let load_config = |key| -> Result<Option<Vec<u8>>, &'static str> {
        let Some(path) = args.get(key) else {
            return Ok(None);
        };
        let path = crate::vitrine::assets::absolute(Path::new(path)).map_err(|_| INCOMPLETE)?;
        let parent = crate::vitrine::assets::safe_dir(path.parent().ok_or(INCOMPLETE)?)
            .map_err(|_| INCOMPLETE)?;
        if crate::vitrine::assets::path_is_within(&parent, &checkout) {
            return Err("use arquivos de configuração fora do checkout");
        }
        let mut options = fs::OpenOptions::new();
        options.read(true);
        let file = crate::vitrine::assets::open_regular(
            &parent.join(path.file_name().ok_or(INCOMPLETE)?),
            options,
        )
        .map_err(|_| INCOMPLETE)?;
        let mut bytes = Vec::new();
        file.take(1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| INCOMPLETE)?;
        if bytes.len() > 1024 * 1024 {
            return Err(INCOMPLETE);
        }
        Ok(Some(bytes))
    };
    let literals = load_config("--padroes")?.unwrap_or_default();
    let inventory = load_config("--refs")?;
    let patterns = Patterns::new(pin.bytes(), &literals)?;
    let (ids, ref_counts) = references(&checkout, inventory.as_deref(), &patterns)?;
    let mut objects = reachable(&checkout, ids)?;
    let checkout_counts = if inventory.is_none() {
        staged(&checkout, &mut objects)?;
        let paths = run_git(
            &checkout,
            &[
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ],
        )?;
        Some(scan_checkout(&checkout, &paths, &patterns)?)
    } else {
        None
    };
    let object_counts = scan_objects(&checkout, &objects, &patterns)?;
    ref_counts.report("referências");
    object_counts.report("objetos");
    if let Some(counts) = &checkout_counts {
        counts.report("arquivos");
    }
    Ok(ref_counts.has_matches()
        || object_counts.has_matches()
        || checkout_counts.is_some_and(|counts| counts.has_matches()))
}

pub(crate) fn command(args: &[&str]) -> u8 {
    let result = env::current_dir()
        .map_err(|_| INCOMPLETE)
        .and_then(|dir| scan(&dir, args));
    match result {
        Ok(false) => 0,
        Ok(true) => 1,
        Err(error) => {
            eprintln!("verificar-exposicao: {error}");
            2
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposure_check_keeps_pin_local() {
        assert!(contains(b"um material 7462 ficticio", b"7462"));
        assert!(!contains(b"um material limpo", b"7462"));
        let git = git_command();
        assert!(
            git.get_envs()
                .any(|(key, value)| key == crate::vitrine::PIN_ENV && value.is_none())
        );
        assert_eq!(git.get_args().count(), 0);
    }
}
