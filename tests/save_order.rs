//! Saving the order of the rows, in a home folder of the test's own.

use doorman::{
    choice::{Choice, Target},
    save_order,
};
use std::{env, fs};

#[test]
fn saves_the_order_in_the_config_folder() {
    let home = env::temp_dir().join(format!("doorman-home-{}", std::process::id()));
    // SAFETY: the only test in this binary, so no other thread reads these.
    unsafe {
        env::set_var("HOME", &home);
        env::remove_var("XDG_CONFIG_HOME");
    }
    let (program, args) = ("browser".into(), vec![]);
    let choice = Choice {
        browser: "Chrome".into(),
        profile: Some("Work".into()),
        app: String::new(),
        picture: None,
        target: Target::Run { program, args },
        id: "Chrome profile Default".into(),
    };
    let file = home.join(if cfg!(target_os = "macos") {
        "Library/Application Support/Doorman/order.txt"
    } else {
        ".config/doorman/order.txt"
    });
    save_order(std::slice::from_ref(&choice));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "Chrome profile Default\n"
    );
    // A folder in the way: the failure is only reported.
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    save_order(&[choice]);
    fs::remove_dir_all(home).unwrap();
}
