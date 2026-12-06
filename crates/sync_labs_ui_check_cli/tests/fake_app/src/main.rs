use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let var = |k: &str| std::env::var(k).ok();
    if let Some(log) = var("FAKE_LOG") {
        let mut line = args.join(" ");
        for (k, v) in std::env::vars().filter(|(k, _)| k.starts_with("RUNE_")) {
            line.push_str(&format!(" {k}={v}"));
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(f, "{line}");
        }
    }
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    if args.iter().any(|a| a == "--list-scenes") {
        // default has an empty entry on purpose: the judge must drop blank lines
        for s in var("FAKE_SCENES").unwrap_or("alpha,,beta".into()).split(',') {
            print!("{s}\r\n");
        }
        return;
    }
    let scene = after("--scene").unwrap_or_default();
    if var("FAKE_HANG_SCENE").as_deref() == Some(scene.as_str()) {
        std::thread::sleep(std::time::Duration::from_secs(600));
    }
    if var("FAKE_CRASH_SCENE").as_deref() == Some(scene.as_str()) {
        std::process::exit(3);
    }
    if var("FAKE_STDOUT_NOISE").as_deref() == Some("1") {
        println!("noise noise noise");
    }
    if var("FAKE_FLOOD").as_deref() == Some("1") {
        let chunk = vec![b'x'; 1 << 20];
        let _ = std::io::stdout().write_all(&chunk);
        let _ = std::io::stderr().write_all(&chunk);
        return;
    }
    if let Some(g) = var("FAKE_GPU") {
        eprintln!("rune: GPU \"{g}\" (wgpu; Vulkan, DiscreteGpu, ...)");
    }
    if let Some(path) = var("RUNE_MOTION_GATE") {
        let _ = std::fs::write(path, var("FAKE_MOTION").unwrap_or_default());
    }
    for (flag, env) in [("--tree", "FAKE_TREE"), ("--snap", "FAKE_PNG"), ("--trace", "FAKE_TRACE")] {
        if let (Some(dst), Some(src)) = (after(flag), var(env)) {
            let _ = std::fs::copy(src, dst);
        }
    }
    if let Some(dir) = var("FAKE_PROOF_BLOCK") {
        let _ = std::fs::create_dir(dir);
    }
}
