use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::SystemTime;

use cujo::args::{Command, HELP, Invocation, USAGE, parse};
use cujo::config::{home, save_server, saved_server};
use cujo::format::{display_dir, format_listing};
use cujo::listing::Entry;
use cujo::server::{Download, Server};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let invocation = match parse(&args) {
        Ok(invocation) => invocation,
        Err(message) => {
            eprintln!("cujo: {message}\n{USAGE}\nRun `cujo help` for more.");
            return ExitCode::from(2);
        }
    };
    match run(invocation) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("cujo: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(invocation: Invocation) -> Result<(), String> {
    if invocation.command == Command::Help {
        println!("{HELP}");
        return Ok(());
    }

    let saved = saved_server();
    let address = match invocation.server.clone().or(saved.clone()) {
        Some(address) => address,
        None => ask_for_address()?,
    };
    let server = Server::new(&address);
    let entries = server.list()?;
    if saved.as_deref() != Some(address.as_str()) {
        save_server(&address)?;
    }

    let scans: Vec<&Entry> = entries.iter().filter(|entry| entry.is_scan()).collect();
    match invocation.command {
        Command::List if entries.is_empty() => println!("No files on {address}"),
        Command::List => print!("{}", format_listing(&entries, SystemTime::now())),
        _ if scans.is_empty() => println!("No scans on {address}"),
        Command::Fetch => fetch(&server, &scans, invocation.dir, false)?,
        Command::Move => fetch(&server, &scans, invocation.dir, true)?,
        Command::Delete => delete(&server, &scans, &address, invocation.yes)?,
        Command::Help => {}
    }
    Ok(())
}

fn ask_for_address() -> Result<String, String> {
    if !io::stdin().is_terminal() {
        return Err("no server yet: run cujo once in a terminal, or pass -s ADDRESS".to_string());
    }
    let answer = prompt("What address: ")?;
    if answer.is_empty() {
        return Err("no address given".to_string());
    }
    Ok(answer)
}

fn fetch(
    server: &Server,
    scans: &[&Entry],
    dir: Option<String>,
    then_delete: bool,
) -> Result<(), String> {
    let dir = dir
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("Downloads"));
    fs::create_dir_all(&dir).map_err(|e| format!("can't use {}: {e}", dir.display()))?;
    let shown = display_dir(&dir, &home());
    for scan in scans {
        let verb = if then_delete { "Moving" } else { "Downloading" };
        match server.download(scan, &dir)? {
            Download::Saved => println!("{verb} {} to {shown}", scan.name),
            Download::AlreadyThere if then_delete => {
                println!("{verb} {} (already in {shown})", scan.name)
            }
            Download::AlreadyThere => println!("Skipping {}, already in {shown}", scan.name),
        }
        if then_delete {
            server.delete(&scan.name)?;
        }
    }
    Ok(())
}

fn delete(server: &Server, scans: &[&Entry], address: &str, yes: bool) -> Result<(), String> {
    if !yes {
        if !io::stdin().is_terminal() {
            return Err("delete asks first: pass -y to delete without asking".to_string());
        }
        for scan in scans {
            println!("{}", scan.name);
        }
        let count = match scans.len() {
            1 => "1 scan".to_string(),
            n => format!("{n} scans"),
        };
        let answer = prompt(&format!("Delete {count} from {address}? [y/N] "))?;
        if !matches!(answer.to_lowercase().as_str(), "y" | "yes") {
            println!("Nothing deleted");
            return Ok(());
        }
    }
    for scan in scans {
        println!("Deleting {}", scan.name);
        server.delete(&scan.name)?;
    }
    Ok(())
}

fn prompt(question: &str) -> Result<String, String> {
    print!("{question}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    Ok(answer.trim().to_string())
}
