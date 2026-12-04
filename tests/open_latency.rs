//! The time from picking a Chrome row until Chrome asks for the page, from a
//! cold start, with a real Chrome kept headless and away from your profiles.
//! It cannot see whether the window comes forward, nor time Safari.

use doorman::{choice::Target, chromium, launch};
use std::{
    env, fs,
    io::{BufRead, BufReader, ErrorKind},
    net::TcpListener,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// A local cold start takes under a second; shared CI machines are slower.
const BUDGET: Duration = Duration::from_secs(3);
const GIVE_UP: Duration = Duration::from_secs(30);

#[test]
#[ignore = "starts a real browser; CI runs it"]
fn chrome_asks_for_the_page_within_its_budget() {
    let scratch = env::temp_dir().join(format!("doorman-latency-{}", std::process::id()));
    let target = headless_chrome(&scratch);
    let mut times: Vec<_> = (0..5)
        .map(|run| time_open(&target, &scratch, run))
        .collect();
    println!("picked to page requested: {times:?}");
    times.sort();
    let _ = fs::remove_dir_all(&scratch);
    assert!(
        times[2] < BUDGET,
        "median {:?}, budget {BUDGET:?}",
        times[2]
    );
}

/// The Chrome row Doorman offers, told to stay unseen and to use `scratch`.
fn headless_chrome(scratch: &Path) -> Target {
    let applications = if cfg!(target_os = "macos") {
        "/Applications"
    } else {
        "/usr/bin"
    };
    let found = chromium::choices(Path::new(applications), scratch);
    let chrome = found.into_iter().find(|choice| choice.browser == "Chrome");
    let mut target = chrome.expect("Chrome is not installed").target;
    let Target::Run { args, .. } = &mut target else {
        panic!("Chrome is not run as a program");
    };
    let data = format!("--user-data-dir={}", scratch.join("data").display());
    args.extend(["--headless=new".into(), "--no-first-run".into(), data]);
    target
}

fn time_open(target: &Target, scratch: &Path, run: usize) -> Duration {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/run{run}", listener.local_addr().unwrap());
    let started = Instant::now();
    launch::open(target, &url).unwrap();
    wait_for_request(&listener, &format!("GET /run{run} "), started);
    let took = started.elapsed();
    quit_chrome_using(scratch);
    took
}

fn wait_for_request(listener: &TcpListener, line_start: &str, started: Instant) {
    while started.elapsed() < GIVE_UP {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(GIVE_UP)).unwrap();
                let mut line = String::new();
                // A connection opened ahead of need sends nothing.
                let _ = BufReader::new(stream).read_line(&mut line);
                if line.starts_with(line_start) {
                    return;
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(5)),
            Err(e) => panic!("no connection: {e}"),
        }
    }
    panic!("Chrome never asked for the page");
}

/// Only the Chrome started here has `scratch` in its arguments.
fn quit_chrome_using(scratch: &Path) {
    let _ = Command::new("pkill").arg("-f").arg(scratch).status();
    thread::sleep(Duration::from_secs(1));
}
