use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, SystemTime};

use cujo::address::{percent_decode, percent_encode};
use expect_rust::*;
use rsspec::*;

const OLDER_SCAN: &str = "1797452567.pdf";
const NEWER_SCAN: &str = "1797460314.pdf";
const UPLOAD: &str = "Tax & bills.pdf";

// A stand-in for the scan server: a plain HTTP server on a free local port
// that answers the three requests cujo makes, against a temporary folder.
// PROPFIND lists the folder the way nginx does (the folder itself first,
// then each file's name, size and date), GET sends a file and DELETE removes
// one. Each connection gets one request and is then closed, which is all
// cujo needs; anything else gets a 405.
fn start_server(root: PathBuf) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer(stream, &root);
        }
    });
    address
}

fn answer(mut stream: TcpStream, root: &Path) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request_line = String::new();
    reader.read_line(&mut request_line).unwrap();
    let mut header = String::new();
    while reader.read_line(&mut header).unwrap() > 2 {
        header.clear();
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let name = percent_decode(parts.next().unwrap_or("/").trim_start_matches('/'));
    let path = root.join(&name);
    let (status, body) = match method {
        "PROPFIND" => ("207 Multi-Status", listing(root).into_bytes()),
        "GET" => match fs::read(&path) {
            Ok(bytes) => ("200 OK", bytes),
            Err(_) => ("404 Not Found", Vec::new()),
        },
        "DELETE" => match fs::remove_file(&path) {
            Ok(()) => ("204 No Content", Vec::new()),
            Err(_) => ("404 Not Found", Vec::new()),
        },
        _ => ("405 Method Not Allowed", Vec::new()),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(&body).unwrap();
}

fn listing(root: &Path) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\" ?>\n<D:multistatus xmlns:D=\"DAV:\">\
         <D:response><D:href>/</D:href><D:propstat><D:prop>\
         <D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat></D:response>",
    );
    for name in files_in(root) {
        let meta = fs::metadata(root.join(&name)).unwrap();
        xml.push_str(&format!(
            "<D:response><D:href>/{}</D:href><D:propstat><D:prop>\
             <D:getcontentlength>{}</D:getcontentlength>\
             <D:getlastmodified>{}</D:getlastmodified>\
             <D:resourcetype></D:resourcetype></D:prop></D:propstat></D:response>",
            percent_encode(&name),
            meta.len(),
            httpdate::fmt_http_date(meta.modified().unwrap())
        ));
    }
    xml + "</D:multistatus>"
}

fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| !name.starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

fn fresh_dir(label: &str) -> PathBuf {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("cujo-spec-{}-{n}-{label}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(dir: &Path, name: &str, size: usize, minutes_ago: u64) {
    let file = fs::File::create(dir.join(name)).unwrap();
    (&file).write_all(&vec![b'x'; size]).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(minutes_ago * 60))
        .unwrap();
}

#[derive(PartialEq)]
enum Setup {
    Fresh,
    AlreadyDownloaded,
    NoServer,
}

#[derive(Debug, Clone)]
struct Outcome {
    stdout: String,
    stderr: String,
    code: Option<i32>,
    on_server: Vec<String>,
    downloaded: Vec<String>,
}

fn run_cujo(args: &[&str], setup: Setup) -> Outcome {
    let server_dir = fresh_dir("server");
    let home = fresh_dir("home");
    let downloads = home.join("Downloads");
    fs::create_dir_all(&downloads).unwrap();
    put(&server_dir, OLDER_SCAN, 2000, 120);
    put(&server_dir, NEWER_SCAN, 3000, 3);
    put(&server_dir, UPLOAD, 7, 60);
    if setup == Setup::AlreadyDownloaded {
        put(&downloads, OLDER_SCAN, 2000, 120);
        put(&downloads, NEWER_SCAN, 3000, 3);
    }
    let address = if setup == Setup::NoServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().to_string()
    } else {
        start_server(server_dir.clone())
    };
    let output = Command::new(env!("CARGO_BIN_EXE_cujo"))
        .args(args)
        .args(["-s", &address])
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Outcome {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        code: output.status.code(),
        on_server: files_in(&server_dir),
        downloaded: files_in(&downloads),
    }
}

fn first_column(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .skip(1)
        .map(|line| line.split("  ").next().unwrap_or(""))
        .collect()
}

fn main() {
    rsspec::run(|_| {
        describe!("cujo, run against a WebDAV server", {
            context!("with no command", {
                before_each!(outcome: Outcome = run_cujo(&[], Setup::Fresh));

                it!("names the server first", {
                    expect(&outcome.stdout).to(contain_substring("Available files at 127.0.0.1:"));
                });

                it!("lists every file, newest first", {
                    expect(&first_column(&outcome.stdout))
                        .to(equal(vec![NEWER_SCAN, UPLOAD, OLDER_SCAN]));
                });
            });

            context!("with fetch", {
                before_each!(outcome: Outcome = run_cujo(&["fetch"], Setup::Fresh));

                it!("downloads every scan to the Downloads folder", {
                    expect(&outcome.downloaded).to(equal(vec![OLDER_SCAN, NEWER_SCAN]));
                });

                it!("leaves every file on the server", {
                    expect(&outcome.on_server).to(equal(vec![OLDER_SCAN, NEWER_SCAN, UPLOAD]));
                });
            });

            context!("with fetch, when the scans are already downloaded", {
                before_each!(outcome: Outcome = run_cujo(&["fetch"], Setup::AlreadyDownloaded));

                it!("skips them", {
                    expect(&outcome.stdout)
                        .to(contain_substring(&format!("Skipping {NEWER_SCAN}")));
                });
            });

            context!("with move", {
                before_each!(outcome: Outcome = run_cujo(&["move"], Setup::Fresh));

                it!("downloads every scan", {
                    expect(&outcome.downloaded).to(equal(vec![OLDER_SCAN, NEWER_SCAN]));
                });

                it!("leaves only the upload on the server", {
                    expect(&outcome.on_server).to(equal(vec![UPLOAD]));
                });
            });

            context!("with delete -y", {
                before_each!(outcome: Outcome = run_cujo(&["delete", "-y"], Setup::Fresh));

                it!("leaves only the upload on the server", {
                    expect(&outcome.on_server).to(equal(vec![UPLOAD]));
                });

                it!("downloads nothing", {
                    expect(&outcome.downloaded).to(be_empty());
                });
            });

            context!("with delete, and nobody to answer", {
                before_each!(outcome: Outcome = run_cujo(&["delete"], Setup::Fresh));

                it!("refuses without -y", {
                    expect(&outcome.stderr).to(contain_substring("pass -y"));
                });

                it!("leaves every file on the server", {
                    expect(&outcome.on_server).to(equal(vec![OLDER_SCAN, NEWER_SCAN, UPLOAD]));
                });
            });

            context!("with a server that isn't there", {
                before_each!(outcome: Outcome = run_cujo(&[], Setup::NoServer));

                it!("says it couldn't reach it", {
                    expect(&outcome.stderr).to(contain_substring("couldn't reach 127.0.0.1:"));
                });

                it!("exits with a failure", {
                    expect(&outcome.code).to(equal(Some(1)));
                });
            });
        });
    })
}
