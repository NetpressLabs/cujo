#[derive(Debug, PartialEq)]
pub enum Command {
    List,
    Fetch,
    Move,
    Delete,
    Help,
}

#[derive(Debug, PartialEq)]
pub struct Invocation {
    pub command: Command,
    pub server: Option<String>,
    pub dir: Option<String>,
    pub yes: bool,
}

pub fn parse(args: &[&str]) -> Result<Invocation, String> {
    let mut command = None;
    let mut server = None;
    let mut dir = None;
    let mut yes = false;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "-s" => server = Some(value_for("-s", "an address", rest.next())?),
            "-o" => dir = Some(value_for("-o", "a directory", rest.next())?),
            "-y" => yes = true,
            "-h" | "--help" => command = Some(Command::Help),
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
            word if command.is_some() => return Err(format!("unexpected {word}")),
            "fetch" => command = Some(Command::Fetch),
            "move" => command = Some(Command::Move),
            "delete" => command = Some(Command::Delete),
            "help" => command = Some(Command::Help),
            word => return Err(format!("unknown command {word}")),
        }
    }

    let command = command.unwrap_or(Command::List);
    if dir.is_some() && !matches!(command, Command::Fetch | Command::Move) {
        return Err("-o only goes with fetch or move".to_string());
    }
    if yes && command != Command::Delete {
        return Err("-y only goes with delete".to_string());
    }

    Ok(Invocation {
        command,
        server,
        dir,
        yes,
    })
}

fn value_for(flag: &str, what: &str, value: Option<&&str>) -> Result<String, String> {
    match value {
        Some(value) if !value.starts_with('-') => Ok(value.to_string()),
        _ => Err(format!("{flag} needs {what}")),
    }
}

pub const USAGE: &str = "Usage: cujo [fetch | move | delete] [-s ADDRESS] [-o DIR] [-y]";

pub const HELP: &str = "\
NAME
    cujo - fetch scans from a scan server

SYNOPSIS
    cujo [fetch | move | delete] [-s ADDRESS] [-o DIR] [-y]

COMMANDS
    (none)   List what's on the server
    fetch    Download every scan to ~/Downloads/
    move     Download every scan, then delete it from the server
    delete   Delete every scan from the server, after asking
    help     Show this help

OPTIONS
    -s ADDRESS   Use, and remember, a different server
    -o DIR       Save scans in DIR instead of ~/Downloads/
    -y           Delete without asking

SCANS
    A scan is a file named like 1797452567.pdf (ten digits, .pdf), the
    names the server gives emailed scans. Other files are listed but
    never fetched, moved or deleted.

    Fetching skips scans already in the directory, and move deletes a
    scan only once its download is complete.

FILES
    ~/.config/cujo/server   The remembered server address";
