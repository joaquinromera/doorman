//! Gives the program for Windows its icon and name.

fn main() {
    println!("cargo::rerun-if-changed=windows/doorman.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("windows/doorman.ico")
        // What Windows calls the program, in the Task Manager for one.
        .set("FileDescription", "Doorman")
        .set("ProductName", "Doorman")
        .compile()
        .expect("the Windows SDK brings what this needs");
}
