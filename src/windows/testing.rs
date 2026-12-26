//! What the tests of the Windows front end share.

mod canvas;
pub mod on_screen;
mod scratch_registry;

pub use canvas::Canvas;
pub use scratch_registry::ScratchRegistry;

use doorman::choice::{Choice, Target};
use std::{
    env, fs,
    path::PathBuf,
    process,
    sync::{
        Mutex, MutexGuard, PoisonError,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

/// Held by a test that others could disturb: one that shows a window takes
/// the keyboard from another's, and a handle freed can be given out again.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    // A test that failed while holding it left nothing half done in it.
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What `wait` gives, when it comes within a quarter of a minute. A window
/// that never ends its wait would otherwise hang the tests, not fail them.
pub fn in_time<T>(wait: impl FnOnce() -> T) -> T {
    let (done, waited) = mpsc::channel::<()>();
    let watch = thread::spawn(move || {
        // Dropped when `wait` is over, which ends this wait too.
        let ended = waited.recv_timeout(Duration::from_secs(15));
        let late = ended == Err(RecvTimeoutError::Timeout);
        late.then(|| process::exit(1));
    });
    let given = wait();
    drop(done);
    watch.join().unwrap();
    given
}

/// What `find` finds, looked for during ten seconds.
pub fn wait_for<T>(mut find: impl FnMut() -> Option<T>) -> Option<T> {
    (0..1000).find_map(|_| {
        thread::sleep(Duration::from_millis(10));
        find()
    })
}

/// The profile `title` of a browser named Browser that `program` starts.
pub fn choice(title: &str, program: &str) -> Choice {
    Choice {
        browser: "Browser".into(),
        profile: Some(title.into()),
        app: program.into(),
        picture: None,
        target: Target::Run {
            program: program.into(),
            args: vec![],
        },
        id: title.into(),
    }
}

/// A file of its own with a picture of 64 by 64 for each of `colors`, one
/// under the other: a bitmap, which Windows tells by what is in it.
pub fn photo_file(name: &str, colors: &[u32]) -> PathBuf {
    let (side, tall) = (64_u32, 64 * colors.len() as u32);
    let header = 54;
    let sizes = [header + side * tall * 4, 0, header, 40, side, tall];
    let mut file = b"BM".to_vec();
    file.extend(sizes.iter().flat_map(|size| size.to_le_bytes()));
    // One plane of 32 bits, and nothing more to say.
    file.extend([1, 0, 32, 0]);
    file.extend([0; 24]);
    // From the bottom line up.
    let pixels = colors.iter().rev().flat_map(|c| vec![*c; 64 * 64]);
    file.extend(pixels.flat_map(u32::to_le_bytes));
    let path = env::temp_dir().join(format!("doorman-{name}-{}.png", process::id()));
    fs::write(&path, file).unwrap();
    path
}
