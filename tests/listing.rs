use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cujo::address::percent_encode;
use cujo::listing::{Entry, is_scan, parse_listing};
use expect::*;
use rsspec::*;

const NGINX_REPLY: &str = include_str!("fixtures/lambada.xml");
const NOW: u64 = 1797460314;

fn minutes_ago(minutes: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(NOW - minutes * 60)
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

const FOLDER_ENTRY: &str = "<D:response><D:href>/</D:href><D:propstat><D:prop>\
    <D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat></D:response>";

fn file_entry(name: &str, modified: SystemTime) -> String {
    format!(
        "<D:response><D:href>/{}</D:href><D:propstat><D:prop>\
         <D:displayname>{}</D:displayname>\
         <D:getcontentlength>7</D:getcontentlength>\
         <D:getlastmodified>{}</D:getlastmodified>\
         <D:resourcetype/></D:prop></D:propstat></D:response>",
        percent_encode(name),
        escape_xml(name),
        httpdate::fmt_http_date(modified)
    )
}

fn address_only_entry(href: &str) -> String {
    format!(
        "<D:response><D:href>{href}</D:href><D:propstat><D:prop>\
         <D:resourcetype/></D:prop></D:propstat></D:response>"
    )
}

fn multistatus_reply(entries: &[String]) -> String {
    format!(
        "<D:multistatus xmlns:D=\"DAV:\">{FOLDER_ENTRY}{}</D:multistatus>",
        entries.concat()
    )
}

fn with_namespace_prefix(xml: &str, prefix: &str) -> String {
    xml.replace("D:", &format!("{prefix}:"))
        .replace("xmlns:D=", &format!("xmlns:{prefix}="))
}

fn names(listing: &[Entry]) -> Vec<&str> {
    listing.iter().map(|entry| entry.name.as_str()).collect()
}

fn main() {
    rsspec::run(|_| {
        describe!("cujo::listing::parse_listing", {
            context!("with the reply from nginx", {
                before_each!(listing: Vec<Entry> = parse_listing(NGINX_REPLY).unwrap());

                it!("skips the folder itself", {
                    expect(&listing.len()).to(equal(2));
                });

                it!("reads the file's name and size", {
                    expect(&(listing[0].name.as_str(), listing[0].size))
                        .to(equal(("1797452567.pdf", 158751)));
                });

                it!("reads the modified date", {
                    expect(&listing[0].modified)
                        .to(equal(Some(UNIX_EPOCH + Duration::from_secs(1797452569))));
                });
            });

            context!("with several files", {
                before_each!(listing: Vec<Entry> = parse_listing(&multistatus_reply(&[
                    file_entry("older.pdf", minutes_ago(180)),
                    file_entry("newest.pdf", minutes_ago(3)),
                    file_entry("oldest.pdf", minutes_ago(9 * 1440)),
                ])).unwrap());

                it!("lists them newest first", {
                    expect(&names(listing)).to(equal(vec![
                        "newest.pdf",
                        "older.pdf",
                        "oldest.pdf",
                    ]));
                });
            });

            context!("with a name that needs encoding", {
                before_each!(listing: Vec<Entry> = parse_listing(&multistatus_reply(&[
                    file_entry("scan & one.pdf", minutes_ago(3)),
                ])).unwrap());

                it!("keeps the plain name for display", {
                    expect(&listing[0].name).to(equal("scan & one.pdf"));
                });
            });

            context!("when one entry has no date", {
                before_each!(listing: Vec<Entry> = parse_listing(&multistatus_reply(&[
                    address_only_entry("/undated.pdf"),
                    file_entry("a.pdf", minutes_ago(3)),
                ])).unwrap());

                it!("lists it last", {
                    expect(&names(listing)).to(equal(vec!["a.pdf", "undated.pdf"]));
                });
            });

            context!("when an entry has no displayname or date", {
                before_each!(listing: Vec<Entry> = parse_listing(&multistatus_reply(&[
                    address_only_entry("/scan%20one.pdf"),
                ])).unwrap());

                it!("takes the name from the address", {
                    expect(&listing[0].name).to(equal("scan one.pdf"));
                });

                it!("has no modified date", {
                    expect(&listing[0].modified).to(be_none());
                });
            });

            context!("with a different namespace prefix", {
                before_each!(listing: Vec<Entry> = parse_listing(&with_namespace_prefix(
                    &multistatus_reply(&[file_entry("a.pdf", minutes_ago(3))]),
                    "d",
                )).unwrap());

                it!("still reads it, since only the element names matter", {
                    expect(&names(listing)).to(equal(vec!["a.pdf"]));
                });
            });

            context!("when the reply isn't XML", {
                // Regression: an HTML error page used to parse as an empty listing.
                before_each!(result: Result<Vec<Entry>, String> = parse_listing("<html><body>405 Not Allowed"));

                it!("returns an error", {
                    expect(result).to(equal(Err("unreadable listing".to_string())));
                });
            });
        });

        describe!("cujo::listing::is_scan", {
            context!("with a scan's name", {
                before_each!(result: bool = is_scan("1797452567.pdf"));

                it!("is a scan", {
                    expect(result).to(be_true());
                });
            });

            context!("with an uploaded PDF", {
                before_each!(result: bool = is_scan("Tax bills.pdf"));

                it!("is not a scan", {
                    expect(result).to(be_false());
                });
            });

            context!("with nine digits", {
                before_each!(result: bool = is_scan("179745256.pdf"));

                it!("is not a scan", {
                    expect(result).to(be_false());
                });
            });

            context!("with ten digits and another extension", {
                before_each!(result: bool = is_scan("1797452567.txt"));

                it!("is not a scan", {
                    expect(result).to(be_false());
                });
            });
        });
    })
}
