use cujo::args::{Command, Invocation, parse};
use expect_rust::*;
use rsspec::*;

fn plain(command: Command) -> Result<Invocation, String> {
    Ok(Invocation {
        command,
        server: None,
        dir: None,
        yes: false,
    })
}

fn main() {
    rsspec::run(|_| {
        describe!("cujo::args::parse", {
            context!("with no arguments", {
                before_each!(result: Result<Invocation, String> = parse(&[]));

                it!("lists what's on the server", {
                    expect(result).to(equal(plain(Command::List)));
                });
            });

            context!("with fetch", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch"]));

                it!("fetches", {
                    expect(result).to(equal(plain(Command::Fetch)));
                });
            });

            context!("with move", {
                before_each!(result: Result<Invocation, String> = parse(&["move"]));

                it!("moves", {
                    expect(result).to(equal(plain(Command::Move)));
                });
            });

            context!("with delete", {
                before_each!(result: Result<Invocation, String> = parse(&["delete"]));

                it!("deletes, after asking", {
                    expect(result).to(equal(plain(Command::Delete)));
                });
            });

            context!("with help", {
                before_each!(result: Result<Invocation, String> = parse(&["help"]));

                it!("shows the help", {
                    expect(result).to(equal(plain(Command::Help)));
                });
            });

            context!("with --help", {
                before_each!(result: Result<Invocation, String> = parse(&["--help"]));

                it!("shows the help", {
                    expect(result).to(equal(plain(Command::Help)));
                });
            });

            context!("with -s and no command", {
                before_each!(result: Result<Invocation, String> = parse(&["-s", "10.0.1.111"]));

                it!("lists that server", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::List,
                        server: Some("10.0.1.111".to_string()),
                        dir: None,
                        yes: false,
                    })));
                });
            });

            context!("with -s after a command", {
                before_each!(result: Result<Invocation, String> = parse(&["move", "-s", "localhost:8080"]));

                it!("uses that server", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::Move,
                        server: Some("localhost:8080".to_string()),
                        dir: None,
                        yes: false,
                    })));
                });
            });

            context!("with fetch and -o", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch", "-o", "scans"]));

                it!("saves to that directory", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::Fetch,
                        server: None,
                        dir: Some("scans".to_string()),
                        yes: false,
                    })));
                });
            });

            context!("with delete and -y", {
                before_each!(result: Result<Invocation, String> = parse(&["delete", "-y"]));

                it!("deletes without asking", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::Delete,
                        server: None,
                        dir: None,
                        yes: true,
                    })));
                });
            });

            context!("with a misspelled command", {
                before_each!(result: Result<Invocation, String> = parse(&["fecth"]));

                it!("names it", {
                    expect(result).to(equal(Err("unknown command fecth".to_string())));
                });
            });

            context!("with a file name after the command", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch", "1797452567.pdf"]));

                it!("says it wasn't expected", {
                    expect(result).to(equal(Err("unexpected 1797452567.pdf".to_string())));
                });
            });

            context!("with -o on delete", {
                before_each!(result: Result<Invocation, String> = parse(&["delete", "-o", "scans"]));

                it!("says -o only goes with fetch or move", {
                    expect(result).to(equal(Err("-o only goes with fetch or move".to_string())));
                });
            });

            context!("with -y on move", {
                before_each!(result: Result<Invocation, String> = parse(&["move", "-y"]));

                it!("says -y only goes with delete", {
                    expect(result).to(equal(Err("-y only goes with delete".to_string())));
                });
            });

            context!("with -s and no address", {
                before_each!(result: Result<Invocation, String> = parse(&["-s"]));

                it!("asks for the address", {
                    expect(result).to(equal(Err("-s needs an address".to_string())));
                });
            });

            context!("with -o followed by another option", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch", "-o", "-s", "10.0.1.111"]));

                it!("asks for the directory", {
                    expect(result).to(equal(Err("-o needs a directory".to_string())));
                });
            });

            context!("with an unknown option", {
                before_each!(result: Result<Invocation, String> = parse(&["-x"]));

                it!("names it", {
                    expect(result).to(equal(Err("unknown option -x".to_string())));
                });
            });
        });
    })
}
