use std::process::ExitCode;

use cujo::{USAGE, parse};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match parse(&args) {
        Ok(invocation) => {
            println!("{invocation:?}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("cujo: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
