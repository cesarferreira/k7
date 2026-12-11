use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_k7"))
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("k7-test-{}-{name}", std::process::id()));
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

#[test]
fn effects_zoom_tilt_caption_and_live_resize() {
    let dir = tmp("effects");
    let tape = dir.join("fx.tape");
    std::fs::write(
        &tape,
        format!(
            "Output {0}/fx.txt\nOutput {0}/fx.png\n\
             Set Width 1000\nSet Height 600\nSet Frame macos\nSet Background ocean\n\
             Set Easing spring\nSet Transition 150ms\n\
             Hide\nType \"clear\"\nEnter\nWait\nShow\n\
             Caption \"Before resize\"\n\
             Type \"echo before=$(tput cols)x$(tput lines)\"\nEnter\nWait\n\
             Resize@100ms 640 360\n\
             Sleep 120ms\n\
             Type \"echo after=$(tput cols)x$(tput lines)\"\nEnter\nWait\n\
             Zoom@100ms 1.4 cursor\n\
             Tilt@100ms 6 -10\n\
             Caption@1s \"After resize\"\n\
             Sleep 150ms\n",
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
    let txt = std::fs::read_to_string(dir.join("fx.txt")).unwrap();
    assert!(txt.contains("before="), "{txt}");
    assert!(txt.contains("after="), "{txt}");
    // Verify the PTY actually changed dimensions after Resize.
    let before = txt
        .lines()
        .find_map(|l| l.strip_prefix("before="))
        .unwrap()
        .trim();
    let after = txt
        .lines()
        .find_map(|l| l.strip_prefix("after="))
        .unwrap()
        .trim();
    assert_ne!(before, after, "expected Resize to change PTY dimensions");
    assert!(std::fs::metadata(dir.join("fx.png")).unwrap().len() > 1000);
}

#[test]
fn preview_flag_rejects_non_tty_stdout() {
    let out = bin().args(["preview", "--preview"]).output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("interactive terminal"), "{err}");
}

#[test]
fn tape_preview_reports_recording_progress_and_resolved_font() {
    let tape = tmp("preview-progress").join("progress.tape");
    std::fs::write(&tape, "Set FontFamily \"Missing Test Font\"\nSleep 2.2s\n").unwrap();
    let out = bin().arg(&tape).arg("--preview").output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && err.contains("interactive terminal"),
        "{err}"
    );
    let recording = err.lines().next().unwrap();
    assert!(
        recording.contains("font ")
            && !recording.contains("unknown")
            && !recording.contains("Missing Test Font"),
        "{err}"
    );
    let progress = err
        .find("recording preview (")
        .unwrap_or_else(|| panic!("{err}"));
    let captured = err.find("captured ").expect(&err);
    assert!(progress < captured, "{err}");
}

#[test]
fn scroll_up_and_columns_rows() {
    let dir = tmp("scroll");
    let tape = dir.join("scroll.tape");
    std::fs::write(
        &tape,
        format!(
            "Output {0}/out.txt\n\
             Set Columns 50\n\
             Set Rows 10\n\
             Set Framerate 20\n\
             Set TypingSpeed 5ms\n\
             Hide\n\
             Type \"seq 1 40\"\nEnter\nWait\n\
             Show\n\
             Sleep 100ms\n\
             ScrollUp@10ms 35\n\
             Sleep 100ms\n",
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
    // After scrolling up 35 lines from a 40-line output in a 10-row terminal,
    // early lines should reappear in the captured transcript.
    assert!(txt.contains("\n1\n") || txt.starts_with("1\n"), "{txt}");
}

#[test]
fn spotlight_hud_watermark_subtitles_and_devices() {
    let dir = tmp("hud-subs");
    let tape = dir.join("hud.tape");
    std::fs::write(
        &tape,
        format!(
            "Output {0}/out.png\n\
             Output {0}/out.srt\n\
             Output {0}/out.vtt\n\
             Output {0}/out.chapters\n\
             Set Width 640\n\
             Set Height 360\n\
             Set Framerate 20\n\
             Set TypingSpeed 5ms\n\
             Set Keystrokes on\n\
             Set Watermark \"k7.dev\"\n\
             Set WatermarkOpacity 0.5\n\
             Caption \"Intro\"\n\
             Type \"echo hi\"\n\
             Enter\n\
             Wait\n\
             Highlight@100ms \"row 1..2\"\n\
             Caption \"Spotlight\"\n\
             Sleep 150ms\n",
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
    assert!(std::fs::metadata(dir.join("out.png")).unwrap().len() > 1000);
    let srt = std::fs::read_to_string(dir.join("out.srt")).unwrap();
    assert!(srt.contains("Intro") && srt.contains("Spotlight"), "{srt}");
    let vtt = std::fs::read_to_string(dir.join("out.vtt")).unwrap();
    assert!(
        vtt.starts_with("WEBVTT") && vtt.contains("Spotlight"),
        "{vtt}"
    );
    let ch = std::fs::read_to_string(dir.join("out.chapters")).unwrap();
    assert!(
        ch.contains("00:00 Intro") && ch.contains("Spotlight"),
        "{ch}"
    );

    for (dev, extra) in [
        (
            "iphone",
            vec![
                "--set",
                "Width=440",
                "--set",
                "Height=820",
                "--set",
                "FontSize=14",
            ],
        ),
        ("ipad", vec![]),
        ("browser", vec![]),
    ] {
        let png = dir.join(format!("{dev}.png"));
        let res = bin()
            .args(["preview", "--set", &format!("Device={dev}")])
            .args(&extra)
            .args(["-o"])
            .arg(&png)
            .arg("-q")
            .output()
            .unwrap();
        assert!(
            res.status.success(),
            "{dev}: {}",
            String::from_utf8_lossy(&res.stderr)
        );
        assert!(std::fs::metadata(&png).unwrap().len() > 1000);
    }
}

#[test]
fn compare_composes_two_tapes_to_png() {
    let dir = tmp("compare");
    let left = dir.join("left.tape");
    let right = dir.join("right.tape");
    let out_png = dir.join("side.png");
    let body = "Set Width 320\nSet Height 240\nSet Framerate 15\nSet TypingSpeed 5ms\nType \"echo ok\"\nEnter\nWait\nSleep 100ms\n";
    std::fs::write(&left, body).unwrap();
    std::fs::write(&right, body).unwrap();
    let res = bin()
        .args(["compare"])
        .arg(&left)
        .arg(&right)
        .args(["-o"])
        .arg(&out_png)
        .arg("-q")
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );
    assert!(std::fs::metadata(&out_png).unwrap().len() > 1000);
}
