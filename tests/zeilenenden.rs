//! Textdateien im Repo haben in der Arbeitskopie nur LF (`.gitattributes`, `.editorconfig`).
//! Git wandelt CRLF zwar beim Commit um, aber die Arbeitskopie soll gar nicht erst CRLF haben.

use std::process::Command;

#[test]
fn textdateien_haben_nur_lf() {
    let ausgabe = Command::new("git")
        .args(["ls-files", "--eol"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("git muss aufrufbar sein");
    assert!(ausgabe.status.success(), "git ls-files --eol schlug fehl");

    // Zeilen wie `i/lf    w/crlf  attr/text=auto eol=lf \tSPEC.md`
    let text = String::from_utf8_lossy(&ausgabe.stdout);
    let mit_cr: Vec<&str> = text
        .lines()
        .filter(|z| z.contains("w/crlf") || z.contains("w/mixed"))
        .filter_map(|z| z.split('\t').nth(1))
        .collect();

    assert!(mit_cr.is_empty(), "CR in der Arbeitskopie: {mit_cr:?}");
}
