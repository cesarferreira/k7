use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vhs-rs"))
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vhs-rs-test-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn records_bash_session_to_text_and_png() {
    let dir = tmp("record");
    let tape = dir.join("t.tape");
    std::fs::write(
        &tape,
        format!(
            "Output {0}/out.txt\nOutput {0}/out.png\nSet Frame macos\nSet Background \"#202020\"\n\
             Hide\nType \"export X=42; clear\"\nEnter\nWait\nShow\nType \"echo value=$X\"\nEnter\nWait\n",
            dir.display()
        ),
    )
    .unwrap();
    let out = bin().arg(&tape).arg("-q").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let txt = std::fs::read_to_string(dir.join("out.txt")).unwrap();
    assert!(txt.contains("value=42"), "{txt}");
    // Hidden setup never reaches the recording.
    assert!(!txt.contains("export X=42"), "{txt}");
    assert!(std::fs::metadata(dir.join("out.png")).unwrap().len() > 1000);
}

#[test]
fn wait_timeout_fails_with_screen_context() {
    let dir = tmp("timeout");
    let tape = dir.join("t.tape");
    std::fs::write(
        &tape,
        format!(
            "Output {}/o.txt\nType \"echo nope\"\nEnter\nWait+Screen@500ms /never/\n",
            dir.display()
        ),
    )
    .unwrap();
    let out = bin().arg(&tape).output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("line 4") && err.contains("timed out") && err.contains("nope"),
        "{err}"
    );
}

#[test]
fn preview_and_validate() {
    let dir = tmp("preview");
    let png = dir.join("p.png");
    let out = bin()
        .args([
            "preview",
            "--set",
            "Device=macbook",
            "--set",
            "Frame=macos-seamless",
            "-o",
        ])
        .arg(&png)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(png.exists());

    let bad = dir.join("bad.tape");
    std::fs::write(&bad, "Set Frame \"nope\"\n").unwrap();
    let out = bin().arg("validate").arg(&bad).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown frame"));
}

#[test]
fn custom_frame_toml_roundtrips_through_cli() {
    let dir = tmp("frame");
    let out = bin().args(["frames", "windows"]).output().unwrap();
    assert!(out.status.success());
    std::fs::write(dir.join("my.toml"), &out.stdout).unwrap();
    std::fs::write(dir.join("t.tape"), "Set Frame \"my.toml\"\nType \"x\"\n").unwrap();
    let out = bin()
        .arg("validate")
        .arg(dir.join("t.tape"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
