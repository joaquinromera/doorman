//! Stand-ins the GTK tests share. They need a display: see scripts/headless.sh.

use doorman::choice::{Choice, Picture, Target};
use gtk::{gdk, gio, glib, prelude::*};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

pub fn choice(title: &str, picture: Option<Picture>) -> Choice {
    let (program, args) = ("/usr/bin/true".into(), vec![]);
    Choice {
        browser: "Chrome".into(),
        profile: Some(title.into()),
        app: "/usr/bin/google-chrome-stable".into(),
        picture,
        target: Target::Run { program, args },
        id: format!("Chrome profile {title}"),
    }
}

/// A started application of its own, apart from any Doorman running.
pub fn application() -> gtk::Application {
    // GTK exports each application once per name in a process.
    static STARTED: AtomicUsize = AtomicUsize::new(0);
    let id = STARTED.fetch_add(1, Ordering::Relaxed);
    let id = format!("io.github.joaquinromera.Doorman.Test{id}");
    let app = gtk::Application::builder().application_id(id);
    let app = app.flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.register(gio::Cancellable::NONE).unwrap();
    app
}

/// A one-pixel picture on disk.
pub fn png(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("doorman-{name}-{}.png", std::process::id()));
    let pixel = glib::Bytes::from_static(&[0, 0, 0, 255]);
    let texture = gdk::MemoryTexture::new(1, 1, gdk::MemoryFormat::R8g8b8a8, &pixel, 4);
    texture.save_to_png(&path).unwrap();
    path
}
