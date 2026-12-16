use cujo::address::{base_url, file_url, percent_decode};
use expect_rust::*;
use rsspec::*;

fn main() {
    rsspec::run(|_| {
        describe!("cujo::address::base_url", {
            context!("with an IP address", {
                before_each!(result: String = base_url("10.0.1.111"));

                it!("uses plain HTTP", {
                    expect(result).to(equal("http://10.0.1.111/"));
                });
            });

            context!("with a host and port", {
                before_each!(result: String = base_url("localhost:8080"));

                it!("keeps the port", {
                    expect(result).to(equal("http://localhost:8080/"));
                });
            });

            context!("with a full URL and a trailing slash", {
                before_each!(result: String = base_url("https://scans.example.com/"));

                it!("keeps the scheme and ends in one slash", {
                    expect(result).to(equal("https://scans.example.com/"));
                });
            });
        });

        describe!("cujo::address::file_url", {
            context!("with a scan", {
                before_each!(result: String = file_url("http://10.0.1.111/", "1797452567.pdf"));

                it!("appends the name as it is", {
                    expect(result).to(equal("http://10.0.1.111/1797452567.pdf"));
                });
            });

            context!("with spaces and an ampersand in the name", {
                before_each!(result: String = file_url("http://10.0.1.111/", "Tax & bills.pdf"));

                it!("percent-encodes them", {
                    expect(result).to(equal("http://10.0.1.111/Tax%20%26%20bills.pdf"));
                });
            });
        });

        describe!("cujo::address::percent_decode", {
            context!("with encoded spaces", {
                before_each!(result: String = percent_decode("Tax%20bills.pdf"));

                it!("decodes them", {
                    expect(result).to(equal("Tax bills.pdf"));
                });
            });

            context!("with a stray percent sign", {
                before_each!(result: String = percent_decode("100%.pdf"));

                it!("leaves it alone", {
                    expect(result).to(equal("100%.pdf"));
                });
            });
        });
    })
}
