//! The installed program, started the way a desktop starts it.
#![cfg(any(target_os = "linux", target_os = "windows"))]

#[cfg(target_os = "linux")]
use std::{
    io::{BufRead, BufReader},
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

#[cfg(target_os = "linux")]
#[test]
fn quits_at_once_when_given_nothing_it_can_open() {
    // A D-Bus session of its own. Doorman is one app per session: on a
    // shared one, a Doorman another test started, still quitting, would
    // own the name and this one would fail to register.
    let status = Command::new("dbus-run-session")
        .args(["--", env!("CARGO_BIN_EXE_doorman"), "javascript://alert(1)"])
        .status()
        .unwrap();
    assert!(status.success());
}

#[cfg(target_os = "linux")]
#[test]
fn draws_the_picker_without_the_gpu() {
    let mut start = Command::new("dbus-run-session");
    // Ended after a while, should GTK never say what it draws with.
    start.args(["--", "timeout", "--foreground", "30"]);
    start.arg(env!("CARGO_BIN_EXE_doorman"));
    start.arg("https://a.example").process_group(0);
    // No rules, so that no browser opens. The tests are run with a renderer
    // set, which would stand in for the one Doorman sets.
    start.env("XDG_CONFIG_HOME", "/nonexistent");
    start.env_remove("GSK_RENDERER");
    start.envs([("GSK_DEBUG", "renderer"), ("G_MESSAGES_DEBUG", "all")]);
    let mut session = start.stderr(Stdio::piped()).spawn().unwrap();
    let said = BufReader::new(session.stderr.take().unwrap()).lines();
    let renderer = said
        .map_while(Result::ok)
        .find(|line| line.contains("Using renderer"));
    // SAFETY: only sends a signal, to the group made for this session.
    unsafe { libc::kill(-(session.id() as i32), libc::SIGTERM) };
    session.wait().unwrap();
    let renderer = renderer.expect("GTK says what it draws with");
    assert!(renderer.contains("GskCairoRenderer"), "{renderer}");
}

#[cfg(target_os = "windows")]
mod on_windows {
    use std::{
        os::windows::process::CommandExt,
        process::{Child, Command},
        ptr::null,
        sync::{Mutex, PoisonError},
        thread,
        time::Duration,
    };
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::{
            HiDpi::{
                DPI_AWARENESS_PER_MONITOR_AWARE, GetAwarenessFromDpiAwarenessContext,
                GetWindowDpiAwarenessContext,
            },
            WindowsAndMessaging::{FindWindowW, IsIconic, IsWindowVisible, PostMessageW, WM_CLOSE},
        },
    };

    /// Held by a test that has a picker up: the next would leave its link to
    /// that one.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    /// Doorman started with `link` by a program that asks it to come up
    /// minimized, as a shortcut can, and that ends when Doorman does.
    fn doorman(link: &str) -> Child {
        let mut start = Command::new("cmd.exe");
        start.args(["/c", "start"]);
        // An empty title. The first thing without quotes is what it starts.
        start.raw_arg("\"\"").args(["/min", "/wait"]);
        start.arg(env!("CARGO_BIN_EXE_doorman")).arg(link);
        start.env("DOORMAN_TIMING", "1").spawn().unwrap()
    }

    /// Whether `start` ends well within ten seconds. If not, it is ended with
    /// the Doorman it started, or the next build could not write over that.
    fn ends_well(start: &mut Child) -> bool {
        let ended = wait_for(|| start.try_wait().unwrap());
        if ended.is_none() {
            let mut end = Command::new("taskkill.exe");
            end.args(["/f", "/t", "/pid", &start.id().to_string()]);
            end.status().unwrap();
        }
        ended.is_some_and(|status| status.success())
    }

    /// What `find` finds, looked for during ten seconds.
    fn wait_for<T>(mut find: impl FnMut() -> Option<T>) -> Option<T> {
        (0..1000).find_map(|_| {
            thread::sleep(Duration::from_millis(10));
            find()
        })
    }

    /// The picker, if it shows and is not minimized.
    fn picker() -> Option<HWND> {
        let class: Vec<u16> = "DoormanPicker\0".encode_utf16().collect();
        // SAFETY: `class` ends in a zero and outlives the call.
        unsafe {
            let picker = FindWindowW(class.as_ptr(), null());
            (IsWindowVisible(picker) != 0 && IsIconic(picker) == 0).then_some(picker)
        }
    }

    /// Whether Windows leaves `window` as drawn on a scaled screen.
    fn draws_at_its_own_scale(window: HWND) -> bool {
        // SAFETY: takes any window.
        let scaling =
            unsafe { GetAwarenessFromDpiAwarenessContext(GetWindowDpiAwarenessContext(window)) };
        scaling == DPI_AWARENESS_PER_MONITOR_AWARE
    }

    #[test]
    fn quits_at_once_when_given_nothing_it_can_open() {
        assert!(ends_well(&mut doorman("javascript://alert(1)")));
    }

    #[test]
    fn shows_a_sharp_picker_for_a_link_and_ends_when_it_is_closed() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doorman = doorman("https://example.com");
        let sharp = wait_for(picker).map(|picker| {
            let sharp = draws_at_its_own_scale(picker);
            close(picker);
            sharp
        });
        let ended = ends_well(&mut doorman);
        assert_eq!(sharp, Some(true), "none when no picker came up");
        assert!(ended);
    }

    fn close(picker: HWND) {
        // SAFETY: a message that carries nothing.
        unsafe { PostMessageW(picker, WM_CLOSE, 0, 0) };
    }

    #[test]
    fn a_second_one_leaves_its_link_to_the_first() {
        let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let mut first = doorman("https://a.example");
        let up = wait_for(picker).expect("no picker came up");
        let second_ended = ends_well(&mut doorman("https://b.example"));
        close(up);
        let next = wait_for(|| picker().filter(|&next| next != up));
        next.into_iter().for_each(close);
        let first_ended = ends_well(&mut first);
        assert!(second_ended, "two at a time");
        assert!(next.is_some(), "its link was lost");
        assert!(first_ended);
    }
}
