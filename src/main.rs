//! debclick: double-click a .deb to install it with `sudo apt install`.
//!
//! When launched from a file manager (no terminal attached), it re-launches
//! itself inside a terminal window so sudo can prompt for your password and
//! you can see apt's output. Arguments are passed straight to the processes,
//! never through a shell, so odd file names can't inject commands.

use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const IN_TERMINAL_FLAG: &str = "--in-terminal";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    let (in_terminal, files): (bool, Vec<&String>) = match args.first() {
        Some(a) if a == IN_TERMINAL_FLAG => (true, args.iter().skip(1).collect()),
        _ => (false, args.iter().collect()),
    };

    if files.is_empty() {
        eprintln!("usage: debclick <package.deb> [more.deb ...]");
        return ExitCode::from(2);
    }

    if !in_terminal && !io::stdin().is_terminal() {
        return relaunch_in_terminal(&files);
    }

    let code = install(&files);
    wait_for_enter();
    code
}

/// Turn file manager arguments (paths or file:// URIs) into absolute paths.
fn resolve(arg: &str) -> Result<PathBuf, String> {
    let raw = match arg.strip_prefix("file://") {
        Some(rest) => percent_decode(rest),
        None => arg.to_string(),
    };
    let path = Path::new(&raw)
        .canonicalize()
        .map_err(|e| format!("{raw}: {e}"))?;
    if !path.is_file() {
        return Err(format!("{}: not a file", path.display()));
    }
    if path.extension().and_then(|e| e.to_str()) != Some("deb") {
        return Err(format!("{}: not a .deb file", path.display()));
    }
    Ok(path)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(b) = u8::from_str_radix(hex, 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn install(files: &[&String]) -> ExitCode {
    let mut paths = Vec::new();
    for f in files {
        match resolve(f) {
            Ok(p) => paths.push(p),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    println!("Installing:");
    for p in &paths {
        println!("  {}", p.display());
    }
    println!();

    // Absolute paths make apt treat the arguments as local files.
    let status = Command::new("sudo")
        .arg("apt")
        .arg("install")
        .args(&paths)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("\n✔ Installed successfully.");
            ExitCode::SUCCESS
        }
        Ok(s) => {
            eprintln!("\n✘ apt exited with {s}.");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("\n✘ Could not run sudo: {e}");
            ExitCode::FAILURE
        }
    }
}

fn wait_for_enter() {
    print!("\nPress Enter to close this window...");
    let _ = io::stdout().flush();
    let _ = io::stdin().lock().lines().next();
}

/// Re-run this program inside a terminal emulator.
fn relaunch_in_terminal(files: &[&String]) -> ExitCode {
    let me = match env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            notify(&format!("Cannot find own executable: {e}"));
            return ExitCode::FAILURE;
        }
    };

    // Each entry: terminal binary and the arguments that precede the command.
    let terminals: &[(&str, &[&str])] = &[
        ("ptyxis", &["--"]),
        ("gnome-terminal", &["--wait", "--"]),
        ("kgx", &["--"]),
        ("xdg-terminal-exec", &[]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("x-terminal-emulator", &["-e"]),
        ("xterm", &["-e"]),
    ];

    for (term, prefix) in terminals {
        let result = Command::new(term)
            .args(*prefix)
            .arg(&me)
            .arg(IN_TERMINAL_FLAG)
            .args(files)
            .spawn();
        if result.is_ok() {
            return ExitCode::SUCCESS;
        }
    }

    notify("No terminal emulator found to run apt in.");
    ExitCode::FAILURE
}

fn notify(msg: &str) {
    eprintln!("{msg}");
    let _ = Command::new("notify-send")
        .arg("debclick")
        .arg(msg)
        .status();
}
