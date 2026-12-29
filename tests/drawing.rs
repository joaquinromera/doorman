//! What the picker is drawn with, and that browsers are not told to do so too.
#![cfg(target_os = "linux")]

mod scratch;

use doorman::{choice::Target, drawing, launch};
use scratch::Scratch;
use std::{env, fs, sync::mpsc};

const RENDERER: &str = "GSK_RENDERER";

#[test]
fn draws_without_the_gpu_unless_told_otherwise_and_tells_no_browser() {
    // SAFETY: the only test in this binary, so no other thread uses the
    // environment.
    unsafe {
        env::set_var(RENDERER, "gl");
        drawing::without_the_gpu();
    }
    assert_eq!(env::var(RENDERER).unwrap(), "gl");
    assert_eq!(renderer_a_browser_is_given(), "gl");
    // SAFETY: as above; the thread that waited for the browser may still be
    // ending, but uses no variable.
    unsafe {
        env::remove_var(RENDERER);
        drawing::without_the_gpu();
    }
    assert_eq!(env::var(RENDERER).unwrap(), "cairo");
    assert_eq!(renderer_a_browser_is_given(), "none");
}

/// What a program started for a link finds in the variable, or "none".
fn renderer_a_browser_is_given() -> String {
    let scratch = Scratch::new("drawing");
    let found = scratch.0.join("found");
    let script = format!("printf %s \"${{{RENDERER}-none}}\" >'{}'", found.display());
    let (program, args) = ("/bin/sh".into(), vec!["-c".into(), script]);
    let (tell, told) = mpsc::channel();
    let on_exit = move |ended| tell.send(ended).unwrap();
    launch::open_then(&Target::Run { program, args }, "https://x.y", on_exit).unwrap();
    told.recv().unwrap().unwrap();
    fs::read_to_string(found).unwrap()
}
