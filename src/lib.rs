#[derive(Debug, PartialEq)]
pub enum Command {
    List,
    Fetch,
    Clean,
}

#[derive(Debug, PartialEq)]
pub struct Invocation {
    pub command: Command,
    pub server: Option<String>,
    pub dir: Option<String>,
}

pub const USAGE: &str = "\
Usage: cujo [command] [server]

Commands:
  list    List the scans on the server (the default)
  fetch   Download every new scan, then quit
  clean   Delete the scans already downloaded from the server

Options:
  -o DIR  Save fetched scans in DIR instead of the current directory

The server is remembered, so it only needs naming once.";

pub fn parse(args: &[&str]) -> Result<Invocation, String> {
    let mut positionals = Vec::new();
    let mut dir = None;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "-o" => match rest.next() {
                Some(&value) => dir = Some(value.to_string()),
                None => return Err("-o needs a directory".to_string()),
            },
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
            _ => positionals.push(arg),
        }
    }

    let command = match positionals.first() {
        None | Some(&"list") => Command::List,
        Some(&"fetch") => Command::Fetch,
        Some(&"clean") => Command::Clean,
        Some(other) => return Err(format!("unknown command {other}")),
    };
    if positionals.len() > 2 {
        return Err("too many arguments".to_string());
    }
    if dir.is_some() && command != Command::Fetch {
        return Err("-o only goes with fetch".to_string());
    }

    Ok(Invocation {
        command,
        server: positionals.get(1).map(|server| server.to_string()),
        dir,
    })
}
