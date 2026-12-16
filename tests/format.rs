use std::time::{Duration, SystemTime, UNIX_EPOCH};

use std::path::Path;

use cujo::format::{display_dir, format_listing};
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

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(NOW)
}

fn main() {
    rsspec::run(|_| {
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
                before_each!(result: String = display_dir(Path::new("/Users/woodie/Downloads"), Path::new("/Users/woodie")));

                it!("shortens home to ~ and ends in a slash", {
                    expect(result).to(equal("~/Downloads/"));
                });
            });

            context!("with a folder outside home", {
                before_each!(result: String = display_dir(Path::new("/tmp/scans"), Path::new("/Users/woodie")));

                it!("shows the full path", {
                    expect(result).to(equal("/tmp/scans/"));
                });
            });

            context!("with home itself", {
                before_each!(result: String = display_dir(Path::new("/Users/woodie"), Path::new("/Users/woodie")));

                it!("shows ~/", {
                    expect(result).to(equal("~/"));
                });
            });
        });
    })
}
