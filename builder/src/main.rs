use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "usage: rfm build <folder>...

Pulls each Tauri project and builds its Windows installer.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["build", ref folders @ ..] if !folders.is_empty() => build_all(folders),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// One at a time: they share a cargo target folder. A failure doesn't stop the rest.
fn build_all(folders: &[&str]) -> ExitCode {
    let mut results = Vec::new();
    for folder in folders {
        let started = Instant::now();
        let result = builder::build(&builder::windows_path(folder), |step| {
            println!("\n== {folder}: {step}");
        });
        results.push((folder, result, started.elapsed().as_secs()));
    }

    println!();
    let mut code = ExitCode::SUCCESS;
    for (folder, result, secs) in results {
        match result {
            Ok(installers) => {
                println!("ok      {folder} ({secs}s)");
                for installer in installers {
                    println!("        {}", installer.display());
                }
            }
            Err(error) => {
                println!("failed  {folder} ({secs}s): {error}");
                code = ExitCode::FAILURE;
            }
        }
    }
    code
}
