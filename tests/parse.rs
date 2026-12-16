use cujo::{Command, Invocation, parse};
use expect_rust::*;
use rsspec::*;

fn main() {
    rsspec::run(|_| {
        describe!("cujo::parse", {
            context!("with no arguments", {
                before_each!(result: Result<Invocation, String> = parse(&[]));

                it!("lists from the remembered server", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::List,
                        server: None,
                        dir: None,
                    })));
                });
            });

            context!("with a command", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch"]));

                it!("uses the remembered server", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::Fetch,
                        server: None,
                        dir: None,
                    })));
                });
            });

            context!("with a command and a server", {
                before_each!(result: Result<Invocation, String> = parse(&["clean", "10.0.1.111"]));

                it!("names the server", {
                    expect(result).to(equal(Ok(Invocation {
                        command: Command::Clean,
                        server: Some("10.0.1.111".to_string()),
                        dir: None,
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
                    })));
                });
            });

            context!("with a misspelled command", {
                before_each!(result: Result<Invocation, String> = parse(&["fecth"]));

                it!("names it rather than taking it for a server", {
                    expect(result).to(equal(Err("unknown command fecth".to_string())));
                });
            });

            context!("with -o on a command other than fetch", {
                before_each!(result: Result<Invocation, String> = parse(&["list", "-o", "scans"]));

                it!("says -o only goes with fetch", {
                    expect(result).to(equal(Err("-o only goes with fetch".to_string())));
                });
            });

            context!("with -o and no directory", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch", "-o"]));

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

            context!("with more than a command and a server", {
                before_each!(result: Result<Invocation, String> = parse(&["fetch", "a", "b"]));

                it!("says there are too many arguments", {
                    expect(result).to(equal(Err("too many arguments".to_string())));
                });
            });
        });
    })
}
