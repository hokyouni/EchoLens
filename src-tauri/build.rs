fn main() {
    #[cfg(target_os = "macos")]
    add_command_line_tools_swift_rpath();

    tauri_build::build()
}

#[cfg(target_os = "macos")]
fn add_command_line_tools_swift_rpath() {
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}
