use std::time::{Duration, SystemTime, UNIX_EPOCH};

use std::path::{MAIN_SEPARATOR as SEP, PathBuf};

use cujo::format::{age, display_dir, format_listing};
use cujo::listing::Entry;
use expect_rust::*;
use rsspec::*;

const NOW: u64 = 1797452567 + 2 * 60 * 60;

fn entry(name: &str, size: u64, seconds: u64) -> Entry {
    Entry {
        name: name.to_string(),
        size,
        modified: Some(UNIX_EPOCH + Duration::from_secs(seconds)),
    }
}

fn modified(at: Option<SystemTime>) -> Entry {
    Entry {
        name: "a.pdf".to_string(),
        size: 7,
        modified: at,
    }
}

fn minutes_from_now(minutes: i64) -> Option<SystemTime> {
    Some(UNIX_EPOCH + Duration::from_secs((NOW as i64 + minutes * 60) as u64))
}

fn home() -> PathBuf {
    std::env::temp_dir().join("woodie")
}

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(NOW)
}

fn main() {
    rsspec::run(|_| {
        describe!("cujo::format::age", {
            context!("for a scan from 3 minutes ago", {
                before_each!(result: String = age(&modified(minutes_from_now(-3)), now()));

                it!("uses humane-rust's wording", {
                    expect(result).to(equal("3 minutes ago"));
                });
            });

            context!("when the server's clock is ahead of this computer's", {
                before_each!(result: String = age(&modified(minutes_from_now(3)), now()));

                it!("says \"in 3 minutes\" rather than \"ago\"", {
                    expect(result).to(equal("in 3 minutes"));
                });
            });

            context!("with no date", {
                before_each!(result: String = age(&modified(None), now()));

                it!("falls back to \"an unknown time\"", {
                    expect(result).to(equal("an unknown time"));
                });
            });
        });

        describe!("cujo::format::format_listing", {
            context!("with two scans from two hours ago", {
                before_each!(result: String = format_listing(
                    "10.0.1.111",
                    &[entry("1797452567.pdf", 158751, 1797452567), entry("1797452537.pdf", 282399, 1797452537)],
                    now(),
                ));

                it!(
                    "names the server, then shows each name, size and age, like the browser page",
                    {
                        expect(result).to(equal(
                            "Available files at 10.0.1.111\n\
                         1797452567.pdf  159 KB  about 2 hours ago\n\
                         1797452537.pdf  282 KB  about 2 hours ago\n",
                        ));
                    }
                );
            });

            context!("with names and sizes of different widths", {
                before_each!(result: String = format_listing(
                    "10.0.1.111",
                    &[entry("1797452567.pdf", 158751, NOW - 600), entry("notes.txt", 42, NOW - 3 * 86400)],
                    now(),
                ));

                it!("lines up the columns", {
                    expect(result).to(equal(
                        "Available files at 10.0.1.111\n\
                         1797452567.pdf    159 KB  10 minutes ago\n\
                         notes.txt       42 bytes  3 days ago\n",
                    ));
                });
            });

            context!("with nothing on the server", {
                before_each!(result: String = format_listing("10.0.1.111", &[], now()));

                it!("says there are no files", {
                    expect(result).to(equal("No files at 10.0.1.111\n"));
                });
            });
        });
        describe!("cujo::format::display_dir", {
            context!("with the Downloads folder", {
                before_each!(result: String = display_dir(&home().join("Downloads"), &home()));

                it!("shortens home to ~ and ends in a separator", {
                    expect(result).to(equal(format!("~{SEP}Downloads{SEP}")));
                });
            });

            context!("with a folder outside home", {
                before_each!(result: String = display_dir(&std::env::temp_dir().join("scans"), &home()));

                it!("shows the full path", {
                    expect(result).to(equal(format!(
                        "{}{SEP}",
                        std::env::temp_dir().join("scans").display()
                    )));
                });
            });

            context!("with home itself", {
                before_each!(result: String = display_dir(&home(), &home()));

                it!("shows ~ and a separator", {
                    expect(result).to(equal(format!("~{SEP}")));
                });
            });
        });
    })
}
