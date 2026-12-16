//! Runs one program at a time, passing its output on line by line.

use crate::{Event, env};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// Stops a build from another thread.
#[derive(Default)]
pub struct Cancel {
    cancelled: AtomicBool,
    pid: Mutex<Option<u32>>,
}

impl Cancel {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Some(pid) = *self.pid.lock().unwrap() {
            kill_tree(pid);
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// A command with a current environment and plain output.
pub fn command(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .env("CARGO_TERM_COLOR", "never")
        .env("NO_COLOR", "1");
    env::refresh(&mut command);
    command
}

/// For the windowed app: without this, every program flashes a console window.
/// Not for the CLI, where sharing the console is what makes Ctrl+C work.
pub fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = command;
}

pub fn run(
    mut command: Command,
    folder: &Path,
    cancel: &Cancel,
    on_event: &(dyn Fn(Event) + Sync),
) -> Result<(), String> {
    let line = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    on_event(Event::Log { line: line.clone() });

    command
        .current_dir(folder)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);

    let mut child = {
        // Held while starting, so a cancel can't slip in unseen.
        let mut pid = cancel.pid.lock().unwrap();
        if cancel.is_cancelled() {
            return Err("cancelled".into());
        }
        let child = command
            .spawn()
            .map_err(|e| format!("couldn't start `{line}`: {e}"))?;
        *pid = Some(child.id());
        child
    };

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| forward(stdout, on_event));
        scope.spawn(|| forward(stderr, on_event));
    });
    let status = child.wait();
    *cancel.pid.lock().unwrap() = None;

    if cancel.is_cancelled() {
        return Err("cancelled".into());
    }
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("`{line}` failed ({status})")),
        Err(e) => Err(format!("`{line}` failed: {e}")),
    }
}

fn forward(output: impl Read, on_event: &(dyn Fn(Event) + Sync)) {
    let mut reader = BufReader::new(output);
    let mut bytes = Vec::new();
    while reader.read_until(b'\n', &mut bytes).is_ok_and(|n| n > 0) {
        let line = String::from_utf8_lossy(&bytes).trim_end().to_string();
        on_event(Event::Log { line });
        bytes.clear();
    }
}

/// Killing only the direct child would leave cargo and rustc running.
fn kill_tree(pid: u32) {
    #[cfg(windows)]
    let mut kill = {
        let mut kill = Command::new("taskkill");
        kill.args(["/PID", &pid.to_string(), "/T", "/F"]);
        hide_console(&mut kill);
        kill
    };
    #[cfg(not(windows))]
    let mut kill = {
        let mut kill = Command::new("kill");
        kill.args(["-KILL", "--", &format!("-{pid}")]);
        kill
    };
    let _ = kill.stdout(Stdio::null()).stderr(Stdio::null()).status();
}
