//! The time from picking a Chrome row until Chrome asks for the page, from a
//! cold start, with a real Chrome kept headless and away from your profiles.
//! It cannot see whether the window comes forward, nor time Safari.

use doorman::{choice::Target, chromium, launch};
use std::{
    env, fs,
    io::{BufRead, BufReader},
    net::TcpListener,
    path::Path,
    process::Command,
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

/// A local cold start takes under a second; shared CI machines are slower.
const BUDGET: Duration = Duration::from_secs(3);
// The first start of Chrome on a fresh machine can take very long.
const GIVE_UP: Duration = Duration::from_secs(120);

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
// Linux has no other kind of target than Run.
#[allow(irrefutable_let_patterns)]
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
    // A real keychain would put up a prompt nobody on CI can answer.
    // A virtual machine has no GPU to wait for.
    let flags = [
        "--headless=new",
        "--no-first-run",
        "--use-mock-keychain",
        "--disable-gpu",
        "--enable-logging",
    ];
    args.extend(flags.map(String::from).into_iter().chain([data]));
    target
}

fn time_open(target: &Target, scratch: &Path, run: usize) -> Duration {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/run{run}", listener.local_addr().unwrap());
    let asked = requests_for(listener, format!("GET /run{run} "));
    let started = Instant::now();
    launch::open(target, &url).unwrap();
    if asked.recv_timeout(GIVE_UP).is_err() {
        let log = fs::read_to_string(scratch.join("data/chrome_debug.log")).unwrap_or_default();
        let tail: Vec<_> = log.lines().rev().take(40).collect();
        panic!(
            "Chrome never asked for the page; running:\n{}\nits log, newest first:\n{}",
            processes(),
            tail.join("\n")
        );
    }
    let took = started.elapsed();
    quit_chrome_using(scratch);
    took
}

/// Hears of each request on `listener` starting with `line_start`.
fn requests_for(listener: TcpListener, line_start: String) -> Receiver<()> {
    let (heard, asked) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (heard, line_start) = (heard.clone(), line_start.clone());
            // Chrome may open a spare connection that sends nothing, so each
            // is read apart.
            thread::spawn(move || {
                let mut line = String::new();
                let _ = BufReader::new(stream).read_line(&mut line);
                if line.starts_with(&line_start) {
                    let _ = heard.send(());
                }
            });
        }
    });
    asked
}

/// The Chrome processes there are, to tell why one never asked.
fn processes() -> String {
    let listed = Command::new("pgrep").args(["-fil", "chrome"]).output();
    let listed = listed.map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    let lines = listed.unwrap_or_default();
    let short = |line: &str| line.chars().take(400).collect::<String>();
    lines
        .lines()
        .take(6)
        .map(short)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Only the Chrome started here has `scratch` in its arguments.
fn quit_chrome_using(scratch: &Path) {
    let _ = Command::new("pkill").arg("-f").arg(scratch).status();
    thread::sleep(Duration::from_secs(1));
}
