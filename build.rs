//! Bettet App-Icon und VERSIONINFO in die Exe ein (SPEC 2.4). Braucht `rc.exe` aus dem
//! Windows SDK; fehlt es, bricht der Build ab (SPEC 2.1).

fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/app-icon.ico")
        .set("FileDescription", "Rusty Pomodoro Overlay")
        .set("ProductName", "Rusty Pomodoro Overlay")
        .set("CompanyName", "ckroeger")
        .set("LegalCopyright", "© ckroeger")
        .set("OriginalFilename", "rusty-pomodoro-overlay.exe");
    if let Err(fehler) = res.compile() {
        panic!(
            "App-Icon und VERSIONINFO ließen sich nicht einbetten: {fehler}\n\
             Gebraucht wird rc.exe aus dem Windows SDK (Visual Studio Build Tools mit \
             „Desktopentwicklung mit C++“)."
        );
    }
}
