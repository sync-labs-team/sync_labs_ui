use std::path::Path;
use std::process::ExitCode;
use sync_labs_ui_check_cli::app::{Cli, Fatal, parse};
use sync_labs_ui_check_cli::process::{cargo_build, list_scenes, run_captured};
use sync_labs_ui_check_cli::run::{
    CAPTURE_TIMEOUT, ProcessCapturer, prepare, run_matrix, warning_lines,
};

fn go(cli: Cli) -> Result<u8, Fatal> {
    match cli {
        Cli::Scenes(app) => {
            let exe = cargo_build(&app, None, &mut |c| run_captured(c, None))?;
            for s in list_scenes(&exe)? {
                println!("{s}");
            }
            Ok(0)
        }
        Cli::Run(app, req) => {
            let p = prepare(&app, None)?;
            let out = Path::new(&app.app).join("target/ui-check");
            let capturer = ProcessCapturer::new(&p.exe, &out, CAPTURE_TIMEOUT)
                .map_err(|e| Fatal::Io(e.to_string()))?
                .with_visibility_trace(p.config.visibility_trace);
            let report = run_matrix(&p, &req, &capturer, &|n, t| eprintln!("capture {n}/{t}"))?;
            eprint!("{}", warning_lines(&report));
            println!("{}", sync_labs_ui_check::summary_text(&report));
            Ok(u8::from(report.summary.blocking))
        }
        Cli::View(app, req) => {
            let out = sync_labs_ui_check_cli::mcp::view(&app, &req, false)?;
            println!("{}\nPNG: {}", out.outline, out.png_path);
            Ok(0)
        }
        Cli::Mcp(app) => sync_labs_ui_check_cli::mcp::serve(app).map(|_| 0),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = parse(&refs).map_err(Fatal::Usage).and_then(go);
    ExitCode::from(result.unwrap_or_else(|e| {
        eprintln!("{e}");
        2
    }))
}
