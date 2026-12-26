//! Gives the program for Windows its icon, name and manifest.

/// Asks for the newer of the two sets of controls Windows has. The search
/// field of the older one cannot say what it is for while empty.
#[cfg(windows)]
const MANIFEST: &str = r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0" processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
</assembly>
"#;

fn main() {
    println!("cargo::rerun-if-changed=windows/doorman.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("windows/doorman.ico")
        // What Windows calls the program, in the Task Manager for one.
        .set("FileDescription", "Doorman")
        .set("ProductName", "Doorman")
        .set_manifest(MANIFEST)
        .compile()
        .expect("the Windows SDK brings what this needs");
}
