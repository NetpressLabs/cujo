use std::time::{Duration, UNIX_EPOCH};

use cujo::listing::{Entry, is_scan, parse_listing};
use expect_rust::*;
use rsspec::*;

const LAMBADA: &str = include_str!("fixtures/lambada.xml");

const UPLOAD: &str = r#"<?xml version="1.0" encoding="utf-8" ?>
<D:multistatus xmlns:D="DAV:">
<D:response><D:href>/</D:href><D:propstat><D:prop>
<D:resourcetype><D:collection/></D:resourcetype>
</D:prop></D:propstat></D:response>
<D:response><D:href>/Tax%20%26%20bills.pdf</D:href><D:propstat><D:prop>
<D:displayname>Tax &amp; bills.pdf</D:displayname>
<D:getcontentlength>1200</D:getcontentlength>
<D:getlastmodified>Tue, 15 Dec 2026 08:00:00 GMT</D:getlastmodified>
<D:resourcetype></D:resourcetype>
</D:prop></D:propstat></D:response>
</D:multistatus>"#;

fn at(seconds: u64) -> Option<std::time::SystemTime> {
    Some(UNIX_EPOCH + Duration::from_secs(seconds))
}

fn main() {
    rsspec::run(|_| {
        describe!("cujo::listing::parse_listing", {
            context!("with the scan server's reply", {
                before_each!(result: Result<Vec<Entry>, String> = parse_listing(LAMBADA));

                it!(
                    "lists each scan, newest first, without the folder itself",
                    {
                        expect(result).to(equal(Ok(vec![
                            Entry {
                                name: "1797452567.pdf".to_string(),
                                size: 158751,
                                modified: at(1797452569),
                            },
                            Entry {
                                name: "1797452537.pdf".to_string(),
                                size: 282399,
                                modified: at(1797452541),
                            },
                        ])));
                    }
                );
            });

            context!("with an uploaded file whose name needs escaping", {
                before_each!(result: Result<Vec<Entry>, String> = parse_listing(UPLOAD));

                it!("decodes the name from its address", {
                    expect(result).to(equal(Ok(vec![Entry {
                        name: "Tax & bills.pdf".to_string(),
                        size: 1200,
                        modified: at(1797321600),
                    }])));
                });
            });

            context!("with a reply that isn't XML", {
                before_each!(result: Result<Vec<Entry>, String> = parse_listing("<html><body></div>"));

                it!("says it can't read it", {
                    expect(result).to(be_err());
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
