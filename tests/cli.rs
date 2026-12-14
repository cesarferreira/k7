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
fn redacted_capture_caps_holds_before_writing() {
    let dir = tmp("mask");
    std::fs::write(
        dir.join("mask.tape"),
        "Set Framerate 20\nType \"echo demo@example.org\"\nEnter\nWait\nSleep 1s\n",
    )
    .unwrap();
    let audit = bin()
        .current_dir(&dir)
        .args(["audit", "mask.tape"])
        .output()
        .unwrap();
    assert!(!audit.status.success());
    assert!(!String::from_utf8_lossy(&audit.stderr).contains("demo@example.org"));
    let out = bin()
        .current_dir(&dir)
        .args(["capture", "mask.tape", "--redact", "--max-idle", "100"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let data = std::fs::read_to_string(dir.join("mask.k7")).unwrap();
    assert!(!data.contains("demo@example.org"));
    let (rec, _) = k7::archive::load(&dir.join("mask.k7")).unwrap();
    assert!(
        rec.frames
            .iter()
            .rev()
            .take_while(|i| Some(*i) == rec.frames.last())
            .count()
            <= 2
    );
}

#[test]
fn semantic_targets_and_assertions() {
    let dir = tmp("focus");
    let script = "Type \"echo passed\"\nEnter\nWait\nAssert /passed/\nAssertNot /failed/\nFocus /passed/\nSpotlight /passed/\nHold 100ms\n";
    for (extra, success) in [
        ("", true),
        ("AssertNot /passed/", false),
        ("Focus /missing/", false),
    ] {
        std::fs::write(dir.join("f.tape"), format!("{script}{extra}")).unwrap();
        let out = bin()
            .current_dir(&dir)
            .args(["check", "f.tape"])
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            success,
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn docs_check_preserves_baselines() {
    let dir = tmp("docs-check");
    std::fs::write(dir.join("demo.tape"), "Sleep 100ms\n").unwrap();
    let docs = |args: &[&str]| {
        bin()
            .current_dir(&dir)
            .args(["docs", "."])
            .args(args)
            .output()
            .unwrap()
    };
    assert!(docs(&[]).status.success());
    let check = docs(&["--check"]);
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let asset = dir.join("docs/assets/demo.svg");
    std::fs::write(&asset, "baseline").unwrap();
    assert!(!docs(&["--check"]).status.success());
    assert_eq!(std::fs::read_to_string(asset).unwrap(), "baseline");
}

#[test]
fn frame_export_preserves_repeats_and_changes_across_chunks() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("demo.cast"),
        r#"{"version":2,"width":20,"height":5}
[0,"o","first"]
[1.3,"o"," second"]
"#,
    )
    .unwrap();
    let out = bin()
        .current_dir(dir.path())
        .args([
            "demo.cast",
            "--set",
            "Framerate=50",
            "--set",
            "CursorBlink=false",
        ])
        .args([
            "--engine", "native", "-o", "frames", "-o", "demo.gif", "-o", "last.png",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let frames = dir.path().join("frames");
    let frame = |n| std::fs::read(frames.join(format!("frame-{n:05}.png"))).unwrap();
    assert_eq!(frames.read_dir().unwrap().count(), 90);
    assert_eq!(frame(1), frame(65));
    assert_ne!(frame(65), frame(66));
    assert_eq!(
        frame(66),
        std::fs::read(dir.path().join("last.png")).unwrap()
    );
    let gif = std::fs::File::open(dir.path().join("demo.gif")).unwrap();
    let mut decoder = gif::DecodeOptions::new().read_info(gif).unwrap();
    assert_eq!(decoder.read_next_frame().unwrap().unwrap().delay, 130);
    assert_eq!(decoder.read_next_frame().unwrap().unwrap().delay, 50);
    assert!(decoder.read_next_frame().unwrap().is_none());
}

#[test]
fn vertical_import_keeps_wide_rows() {
    let dir = tmp("vertical");
    let line = "x".repeat(118) + "!";
    std::fs::write(
        dir.join("wide.cast"),
        format!(
            r#"{{"version":2,"width":120,"height":24}}
[0.01,"o","{line}"]
"#
        ),
    )
    .unwrap();
    let result = bin()
        .current_dir(&dir)
        .args([
            "render",
            "wide.cast",
            "--format",
            "vertical",
            "-o",
            "wide.txt",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        std::fs::read_to_string(dir.join("wide.txt"))
            .unwrap()
            .contains(&line)
    );
}

#[test]
fn adaptive_docs_run_once() {
    let dir = tmp("adaptive");
    std::fs::create_dir_all(dir.join(".k7")).unwrap();
    std::fs::write(
        dir.join(".k7/demo.tape"),
        "Type \"echo done >> runs\"\nEnter\nWait\n",
    )
    .unwrap();
    let out = bin()
        .current_dir(&dir)
        .args(["docs", "--adaptive"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(std::fs::read_to_string(dir.join("runs")).unwrap(), "done\n");
    let assets = dir.join("docs/assets");
    let html = std::fs::read_to_string(assets.join("demo.picture.html")).unwrap();
    for file in ["demo-light.svg", "demo-dark.svg"] {
        assert!(html.contains(file) && assets.join(file).exists());
    }
}

#[test]
fn smart_capture_focuses_on_results_and_preserves_output_over_budget() {
    let dir = tmp("smart");
    std::fs::write(
        dir.join("smart.tape"),
        r#"Set Framerate 10
Set Columns 30
Set Rows 5
Type "sleep 0.2; echo SUCCESS"
Enter
Wait
Sleep 500ms
"#,
    )
    .unwrap();
    let run = |args: &[&str]| bin().current_dir(&dir).args(args).output().unwrap();
    let out = run(&["capture", "smart.tape", "--smart"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (rec, _) = k7::archive::load(&dir.join("smart.k7")).unwrap();
    assert!((0..rec.frames.len()).any(|i| matches!(
        rec.timeline.evaluate(i).zoom_focus_to,
        k7::effects::ZoomFocus::Row(_)
    )));
    std::fs::write(dir.join("out.gif"), b"previous").unwrap();
    let out = run(&[
        "render",
        "smart.k7",
        "--engine",
        "native",
        "--set",
        "MaxBytes=1",
        "-o",
        "out.gif",
    ]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("over MaxBytes"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(std::fs::read(dir.join("out.gif")).unwrap(), b"previous");
}

#[test]
fn studio_edits_cut_and_retime_captions() {
    let dir = tmp("studio");
    std::fs::write(
        dir.join("cut.tape"),
        "Set Framerate 10
Sleep 2s
",
    )
    .unwrap();
    let run = |args: &[&str]| bin().current_dir(&dir).args(args).output().unwrap();
    assert!(run(&["capture", "cut.tape"]).status.success());
    let (rec, _) = k7::archive::load(&dir.join("cut.k7")).unwrap();
    for (start, ok) in [(9, false), (12, true)] {
        let edits = serde_json::json!({"frames":rec.frames.len(),"preset":"apple","clips":[
            {"start":5,"end":10,"zoom":1,"x":0.5,"y":0.5,"caption":""},
            {"start":start,"end":16,"zoom":2,"x":0.2,"y":0.3,"caption":"Example"}
        ]});
        std::fs::write(dir.join("edit.json"), edits.to_string()).unwrap();
        let out = run(&["render", "cut.k7", "--edits", "edit.json", "-o", "cut.srt"]);
        assert_eq!(
            out.status.success(),
            ok,
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert!(
        std::fs::read_to_string(dir.join("cut.srt"))
            .unwrap()
            .contains("00:00:00,500 --> 00:00:00,900\nExample")
    );
}

#[test]
fn replay_needs_no_tape_or_shell() {
    let dir = tmp("replay");
    std::fs::write(dir.join("one.tape"), "Output ignored.png\nSet Columns 50\nSet Rows 12\nType \"echo ok >> runs; echo visible\"\nEnter\nWait\nSleep 200ms\n").unwrap();
    let run = |args: &[&str]| {
        let out = bin().current_dir(&dir).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    run(&["capture", "one.tape"]);
    std::fs::remove_file(dir.join("one.tape")).unwrap();
    run(&[
        "render", "one.k7", "--preset", "minimal", "-o", "out.txt", "-o", "out.svg",
    ]);
    assert!(!dir.join("ignored.png").exists());
    assert_eq!(std::fs::read_to_string(dir.join("runs")).unwrap(), "ok\n");
    assert!(
        std::fs::read_to_string(dir.join("out.txt"))
            .unwrap()
            .contains("visible")
    );
    assert!(
        std::fs::read_to_string(dir.join("out.svg"))
            .unwrap()
            .contains("<svg")
    );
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
    let svg = bin()
        .current_dir(&dir)
        .args(["compare", "left.tape", "right.tape", "--engine", "svg"])
        .output()
        .unwrap();
    assert!(
        svg.status.success(),
        "{}",
        String::from_utf8_lossy(&svg.stderr)
    );
    let pair = std::fs::read_to_string(dir.join("compare.svg")).unwrap();
    for side in ["left", "right"] {
        assert!(pair.contains(&format!(r##"href="#{side}-s0""##)));
        assert!(pair.contains(&format!("@keyframes {side}f0")));
    }
}

#[test]
fn engine_selection_respects_tape_and_cli_outputs() {
    let dir = tmp("engines");
    std::fs::write(
        dir.join("demo.tape"),
        "Set Engine svg
Output demo.gif
Output demo.mp4
Output demo.txt
Type \"hi\"
Sleep 100ms
",
    )
    .unwrap();
    let run = |args: &[&str]| {
        bin()
            .current_dir(&dir)
            .args(args)
            .arg("demo.tape")
            .output()
            .unwrap()
    };
    let out = run(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        std::fs::read_to_string(dir.join("demo.svg"))
            .unwrap()
            .contains("<svg")
    );
    assert!(dir.join("demo.txt").exists());
    assert!(!dir.join("demo.gif").exists());
    assert!(run(&["check"]).status.success());
    assert!(!run(&["-o", "bad.gif"]).status.success());
    assert!(!run(&["--engine", "native"]).status.success());
    assert!(
        !run(&["--engine", "ffmpeg", "-o", "bad.svg"])
            .status
            .success()
    );
    assert!(
        run(&["--engine", "native", "-o", "native.gif"])
            .status
            .success()
    );
    assert!(
        std::fs::read(dir.join("native.gif"))
            .unwrap()
            .starts_with(b"GIF")
    );
}

#[test]
fn svg_cast_native_gif_and_check_workflow() {
    let dir = tmp("v04_outputs");
    let tape = dir.join("demo.tape");
    let gif = dir.join("demo.gif");
    let svg = dir.join("demo.svg");
    let cast = dir.join("demo.cast");
    let txt = dir.join("demo.txt");
    let from_cast = dir.join("from_cast.png");

    std::fs::write(
        &tape,
        format!(
            r#"
Output "{}"
Output "{}"
Output "{}"
Output "{}"
Set Shell "bash"
Set Width 480
Set Height 240
Set Framerate 15
Set TypingSpeed 5ms
Set HumanTyping on
Set SmoothCursor on
Set WindowOpacity 0.9
Set BackdropBlur 8
Set Frame "macos"
Set Background "Sonoma"
TitleCard@200ms "k7 v0.4" "smoke test"
Type "echo v04_ok"
Enter
Wait
Sleep 150ms
"#,
            gif.display(),
            svg.display(),
            cast.display(),
            txt.display()
        ),
    )
    .unwrap();

    // Force pure-Rust GIF encoder (no ffmpeg needed for GIF)
    let res = bin()
        .env("K7_NATIVE_GIF", "1")
        .arg(&tape)
        .arg("-q")
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "record failed: {}",
        String::from_utf8_lossy(&res.stderr)
    );

    let gif_bytes = std::fs::read(&gif).unwrap();
    assert!(gif_bytes.starts_with(b"GIF89a"), "expected GIF89a header");
    let svg_str = std::fs::read_to_string(&svg).unwrap();
    assert!(svg_str.starts_with("<svg ") && svg_str.contains("v04_ok"));
    let cast_str = std::fs::read_to_string(&cast).unwrap();
    assert!(cast_str.contains("\"version\":2"));

    // Re-render .cast directly into a PNG
    let res = bin()
        .arg(&cast)
        .args(["-o"])
        .arg(&from_cast)
        .arg("-q")
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "cast render failed: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    assert!(std::fs::metadata(&from_cast).unwrap().len() > 1000);

    // `k7 check` should fail if a committed text output is stale, and pass after --update
    let check_tape = dir.join("check.tape");
    let check_txt = dir.join("check.txt");
    std::fs::write(
        &check_tape,
        format!(
            "Output \"{}\"\nSet Shell \"bash\"\nSet Width 360\nSet Height 180\nSet Framerate 15\nSet TypingSpeed 5ms\nHide\nType \"export PS1='$ '\" \nEnter\nSleep 100ms\nType \"clear\"\nEnter\nSleep 100ms\nShow\nType \"echo stable_check\"\nEnter\nSleep 150ms\n",
            check_txt.display()
        ),
    )
    .unwrap();
    std::fs::write(&check_txt, "stale content\n").unwrap();

    let fail = bin()
        .args(["check"])
        .arg(&check_tape)
        .arg("-q")
        .output()
        .unwrap();
    assert!(!fail.status.success(), "expected stale check to fail");

    let upd = bin()
        .args(["check", "--update"])
        .arg(&check_tape)
        .arg("-q")
        .output()
        .unwrap();
    assert!(
        upd.status.success(),
        "update failed: {}",
        String::from_utf8_lossy(&upd.stderr)
    );
    assert!(
        std::fs::read_to_string(&check_txt)
            .unwrap()
            .contains("stable_check")
    );
}
