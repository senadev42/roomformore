use builder::{Cancel, Event, Options, Status};
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "usage: rfm build [--quick] <folder>...

Pulls each Tauri or Vite project and builds its Windows installer.

  --quick  skip the slow final optimisation, for test builds";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let quick = args.iter().any(|arg| arg == "--quick");
    args.retain(|arg| arg != "--quick");

    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["build", ref folders @ ..] if !folders.is_empty() => build_all(folders, quick),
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
fn build_all(folders: &[&str], quick: bool) -> ExitCode {
    let options = Options {
        quick,
        ..Options::default()
    };
    let mut results = Vec::new();
    for folder in folders {
        let started = Instant::now();
        let path = builder::parse_path(folder);
        let result = builder::build(&path, &options, &Cancel::default(), &|event| match event {
            Event::Log { line } => println!("{line}"),
            Event::Step {
                step,
                status: Status::Running,
            } => println!("\n== {folder}: {step:?}"),
            Event::Step { .. } => {}
        });
        results.push((folder, result, started.elapsed().as_secs()));
    }

    println!();
    let mut code = ExitCode::SUCCESS;
    for (folder, result, secs) in results {
        match result {
            Ok(installer) => println!(
                "ok      {folder} ({secs}s)\n        {}",
                installer.display()
            ),
            Err(error) => {
                println!("failed  {folder} ({secs}s): {error}");
                code = ExitCode::FAILURE;
            }
        }
    }
    code
}
