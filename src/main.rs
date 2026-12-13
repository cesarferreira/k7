use anyhow::{Context, Result, anyhow, bail};
use clap::{Parser, Subcommand};
use k7::{
    background, build_settings, cast, compare, effects, encode, frame, preview, record,
    render::Renderer,
    runner, settings,
    tape::{Command, Tape},
    theme,
};
use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

mod catalog;
mod lsp;
mod mcp;
mod studio;

const SKILL: &str = include_str!("../skills/k7/SKILL.md");

#[derive(Parser, Debug)]
#[command(
    name = "k7",
    version,
    about = "Record terminal GIFs and videos from tape scripts",
    args_conflicts_with_subcommands = true,
    after_help = "Examples:\n  k7 demo.tape\n  k7 demo.tape --preview\n  k7 demo.tape -o demo.mp4 --set Frame=macos --set Background=sonoma\n  k7 preview --set Device=macbook --set Frame=macos-seamless"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,

    /// Tape file to record (`-` reads stdin)
    tape: Option<PathBuf>,

    #[command(flatten)]
    opts: Opts,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum Format {
    Vertical,
    Square,
    Landscape,
}

#[derive(clap::Args, Debug, Default, Clone)]
struct Opts {
    /// Output file(s); overrides the tape's Output lines (.gif .mp4 .webm .svg .png .txt or dir/)
    #[arg(short, long, global = true)]
    output: Vec<PathBuf>,

    /// Animation engine (default: auto); svg converts tape animation paths to .svg
    #[arg(long, global = true, value_parser = ["auto", "svg", "native", "ffmpeg"])]
    engine: Option<String>,

    /// Output canvas: vertical (1080x1920), square (1080x1080), landscape (1920x1080)
    #[arg(long, global = true)]
    format: Option<Format>,
    /// Write dark/light SVGs plus an HTML picture snippet instead of tape outputs
    #[arg(long, global = true)]
    adaptive: bool,

    /// Apply a Studio edit list when rendering a .k7 recording
    #[arg(long, global = true)]
    edits: Option<PathBuf>,
    /// Set a shell environment variable on tape recording or capture (repeatable)
    #[arg(long = "var", global = true, value_name = "NAME=VALUE")]
    vars: Vec<String>,
    /// Read a declarative visual profile (TOML)
    #[arg(long, global = true)]
    profile: Option<PathBuf>,
    /// Apply a visual style before --set overrides (see k7 presets)
    #[arg(long, global = true)]
    preset: Option<String>,
    /// Pick a random built-in style
    #[arg(long, global = true, conflicts_with = "preset")]
    surprise_me: bool,

    /// Override a setting, e.g. --set Frame=macos (repeatable)
    #[arg(short, long = "set", value_name = "KEY=VALUE", global = true)]
    set: Vec<String>,

    /// Show an inline preview in a Kitty-graphics terminal
    #[arg(long, global = true)]
    preview: bool,

    /// Aggressively optimize GIF size (smaller palette + optional gifsicle pass)
    #[arg(long, global = true)]
    optimize: bool,

    /// Return structured data for catalog, inspection and validation commands
    #[arg(long, global = true)]
    json: bool,
    /// Only print errors
    #[arg(short, long, global = true)]
    quiet: bool,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Print shell completions
    Completions { shell: clap_complete::Shell },
    /// Serve editor diagnostics and setting completions over stdio
    Lsp,
    /// Convert compatible VHS style aliases and print the tape without executing it
    Migrate { tape: PathBuf },
    /// Extract a PNG at a playback timestamp (seconds) from a .k7 recording
    Thumbnail {
        recording: PathBuf,
        #[arg(long)]
        at: f64,
    },
    /// Execute a tape once and save its timeline and terminal screens (default: TAPE.k7)
    Capture {
        tape: PathBuf,
        /// Follow typing, shorten idle/scrolling output and hold on errors or successes
        #[arg(long)]
        smart: bool,
        /// Cap unchanged holds (milliseconds, before playback speed)
        #[arg(long)]
        max_idle: Option<std::num::NonZeroU32>,
        /// Mask common sensitive patterns in the saved recording
        #[arg(long)]
        redact: bool,
        /// Additional regex to mask; implies --redact
        #[arg(long)]
        mask: Vec<String>,
    },
    /// Flag likely sensitive lines in a tape without running it
    Audit {
        tape: PathBuf,
        #[arg(long)]
        mask: Vec<String>,
    },
    /// Render a saved .k7 recording or .cast without running shell commands
    Render { recording: PathBuf },
    /// Run trusted tapes in .k7/ and generate documentation assets
    Docs {
        #[arg(default_value = ".k7")]
        directory: PathBuf,
        /// Compare generated files with existing assets without replacing them
        #[arg(long)]
        check: bool,
        #[arg(long, default_value = "docs/assets")]
        out_dir: PathBuf,
    },
    /// Report available shell, video encoder and default font
    Doctor,
    /// Serve read-only MCP tools over stdio; optionally expose one recording
    Mcp {
        recording: Option<PathBuf>,
        /// Execute this trusted tape once at startup and share its SVG
        #[arg(long)]
        trusted_tape: Option<PathBuf>,
    },
    /// Report version and capabilities or inspect a .k7 recording
    Inspect { recording: Option<PathBuf> },
    /// Show parsed commands without executing them (may reveal private inputs)
    Explain { tape: PathBuf },
    /// Check for long fixed waits and potentially sensitive text
    Lint { tape: PathBuf },
    /// Normalize trailing whitespace and line endings; print to stdout
    Fmt { tape: PathBuf },
    /// Create a project visual profile and .k7 directory
    Init,
    /// Measure sample rendering and PNG encoding, including font loading
    Benchmark {
        #[arg(long,default_value_t=5,value_parser=clap::value_parser!(u32).range(1..=1000))]
        runs: u32,
    },
    /// Render saved .k7/.cast files concurrently (one output per input)
    Batch {
        #[arg(required = true)]
        recordings: Vec<PathBuf>,
        #[arg(long, default_value = "renders")]
        out_dir: PathBuf,
        #[arg(long,default_value="svg",value_parser=["svg","mp4","gif","webm","png"])]
        extension: String,
        #[arg(long,default_value_t=2,value_parser=clap::value_parser!(u32).range(1..=32))]
        jobs: u32,
    },
    /// Create a starter tape file
    New { name: PathBuf },
    /// Record an interactive terminal session into a `.tape` file (stdout or `-o file.tape`)
    Record {
        /// Shell to run (defaults to $SHELL or bash)
        #[arg(long)]
        shell: Option<String>,
    },
    /// Parse tapes and report errors without running them
    Validate {
        #[arg(required = true)]
        tapes: Vec<PathBuf>,
    },
    /// Run tapes in CI/check mode to verify commands & Waits succeed (optionally updating outputs)
    Check {
        #[arg(required = true)]
        tapes: Vec<PathBuf>,
        /// Also write declared Output files when checks pass
        #[arg(long)]
        update: bool,
    },
    /// Render a still of the look (frame, background, theme, device) with sample output; no shell is run
    Preview {
        /// Take settings from this tape
        tape: Option<PathBuf>,
        /// Interactive live studio: cycle themes, frames, backgrounds, devices, tilt & zoom in the terminal
        #[arg(short, long)]
        interactive: bool,
    },
    /// Interactive live studio (alias for `k7 preview --interactive`)
    Studio {
        /// Generate a standalone browser studio from a .k7 recording
        #[arg(long)]
        web: bool,
        /// Take initial settings from this tape
        tape: Option<PathBuf>,
    },
    /// Watch a tape file and re-record automatically whenever it changes
    Watch {
        /// Tape file to watch
        tape: PathBuf,
    },
    /// Record two tapes and compose them side by side into a single SVG/GIF/MP4/WebM/PNG
    Compare {
        /// Left-hand tape file
        left: PathBuf,
        /// Right-hand tape file
        right: PathBuf,
        /// Gap in pixels between the two recordings (default 24)
        #[arg(long, default_value_t = 24)]
        gap: u32,
    },
    /// List built-in themes, or pass `detect` to export your terminal's live palette
    Themes {
        /// Pass `detect` to probe your terminal's colors as a `Set Theme` JSON line
        action: Option<String>,
    },
    /// List built-in frames, or print one as TOML to customise
    Frames {
        /// Frame to print as TOML
        export: Option<String>,
    },
    /// List complete visual styles
    Presets,
    /// Write a searchable offline HTML style gallery (default gallery.html)
    Gallery {
        /// Include downloadable TOML profiles from a directory
        #[arg(long)]
        community: Option<PathBuf>,
    },
    /// List background presets
    Backgrounds,
    /// List every `Set` key
    Settings,
    /// Print the agent skill (SKILL.md), or install it for Claude Code / other agents
    Skill {
        /// Install into DIR/k7/SKILL.md (default dir: ~/.claude/skills)
        #[arg(long, value_name = "DIR", num_args = 0..=1, default_missing_value = "~/.claude/skills")]
        install: Option<String>,
    },
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<()> {
    let mut cli = Cli::parse_from(subcommand_first(std::env::args().collect()));
    if cli.opts.edits.is_some()
        && !matches!(&cli.command, Some(Cmd::Render{recording}) if recording.extension().is_some_and(|x|x=="k7"))
    {
        bail!("--edits requires k7 render FILE.k7");
    }
    if cli.opts.surprise_me {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .subsec_nanos() as usize;
        cli.opts.preset = Some(settings::PRESETS[n % settings::PRESETS.len()].0.into());
    }
    if let Some(name) = &cli.opts.preset {
        cli.opts.set.insert(0, format!("Preset={name}"));
    }
    if let Some(path) = &cli.opts.profile {
        let profile = std::fs::read_to_string(path)?.parse::<toml::Table>()?;
        let mut values = Vec::new();
        for (key, value) in profile {
            if !matches!(
                key.as_str(),
                "Theme"
                    | "Background"
                    | "Frame"
                    | "Margin"
                    | "Padding"
                    | "FontSize"
                    | "FontFamily"
                    | "Title"
                    | "Watermark"
                    | "WatermarkPosition"
                    | "WatermarkOpacity"
                    | "WindowOpacity"
                    | "BackdropBlur"
                    | "BorderRadius"
                    | "Device"
            ) {
                bail!("{key} is not a visual profile setting");
            }
            let value = match value {
                toml::Value::String(s) => s,
                toml::Value::Integer(n) => n.to_string(),
                toml::Value::Float(n) => n.to_string(),
                _ => bail!("{key} expects a string or number"),
            };
            settings::validate(&key, &value)?;
            values.push(format!("{key}={value}"));
        }
        cli.opts.set.splice(0..0, values);
    }
    if let Some(engine) = &cli.opts.engine {
        if matches!(cli.command, Some(Cmd::Compare { .. })) {
            if engine != "svg" {
                bail!("k7 compare supports --engine svg or automatic selection by extension");
            }
            encode::validate_outputs(&cli.opts.output, settings::Engine::Svg)?;
            if cli.opts.output.is_empty() && !cli.opts.preview {
                cli.opts.output.push("compare.svg".into());
            }
        }
        cli.opts.set.push(format!("Engine={engine}"));
    }
    let opts = &cli.opts;
    let log = |m: &str| {
        if !opts.quiet {
            eprintln!("{m}");
        }
    };
    if opts.json {
        use serde_json::json;
        let data = match &cli.command {
            Some(Cmd::Themes { action: None }) => json!(theme::names().collect::<Vec<_>>()),
            Some(Cmd::Settings) => json!(settings::KEYS),
            Some(Cmd::Frames { export: None }) => json!(frame::BUILTIN),
            Some(Cmd::Backgrounds) => json!(
                background::PRESETS
                    .iter()
                    .map(|p| p.name)
                    .collect::<Vec<_>>()
            ),
            Some(Cmd::Presets) => json!(settings::PRESETS.iter().map(|p| p.0).collect::<Vec<_>>()),
            Some(Cmd::Inspect { .. } | Cmd::Validate { .. }) => serde_json::Value::Null,
            _ => bail!("--json supports inspect, validate and listing commands"),
        };
        if !data.is_null() {
            println!("{data}");
            return Ok(());
        }
    }
    match cli.command {
        Some(Cmd::Lsp) => lsp::serve(),
        Some(Cmd::Completions { shell }) => {
            use clap::CommandFactory;
            clap_complete::generate(shell, &mut Cli::command(), "k7", &mut std::io::stdout());
            Ok(())
        }
        Some(Cmd::Thumbnail { recording, at }) => {
            let (rec, mut s) = k7::archive::load(&recording)?;
            let i = (at * s.framerate as f64 * s.playback_speed as f64).floor() as usize;
            if !at.is_finite() || at < 0. || i >= rec.frames.len() {
                bail!("timestamp outside recording")
            }
            for pair in &opts.set {
                let (k, v) = pair.split_once('=').context("expected KEY=VALUE")?;
                s.apply(k, v)?;
            }
            canvas(&mut s, opts);
            let mut renderer = Renderer::new(&s, recording.parent().unwrap_or(Path::new(".")))?;
            let out = match opts.output.as_slice() {
                [] => recording.with_extension("png"),
                [p] if p.extension().is_some_and(|s| s == "png") => p.clone(),
                _ => bail!("thumbnail expects one PNG output"),
            };
            encode::ensure_parent(&out)?;
            renderer
                .render_with_effects(
                    &rec.snapshots[rec.frames[i] as usize],
                    true,
                    &rec.timeline.evaluate(i),
                )
                .save_png(out)?;
            Ok(())
        }
        Some(Cmd::Migrate { tape }) => {
            let text = std::fs::read_to_string(tape)?;
            let mut parsed = Tape::parse_document(&text)?;
            let mut lines: Vec<_> = text.split('\n').map(String::from).collect();
            for (line, cmd) in &mut parsed.commands {
                let Command::Set(key, value) = cmd else {
                    continue;
                };
                let raw = &mut lines[*line - 1];
                match key.as_str() {
                    "MarginFill" => {
                        *raw = raw.replacen("MarginFill", "Background", 1);
                        *key = "Background".into();
                    }
                    "WindowBar" => {
                        let mut s = settings::Settings::default();
                        s.apply(key, value)?;
                        *raw = raw.replacen("WindowBar", "Frame", 1).replacen(
                            value.as_str(),
                            &s.frame,
                            1,
                        );
                        *value = s.frame;
                        *key = "Frame".into();
                    }
                    _ => {}
                }
            }
            let result = lines.join("\n");
            if Tape::parse_document(&result)?.commands != parsed.commands {
                bail!("cannot safely rewrite multiline settings")
            }
            print!("{result}");
            Ok(())
        }
        Some(Cmd::Mcp {
            recording,
            trusted_tape,
        }) => mcp::serve(recording.as_deref(), trusted_tape.as_deref()),
        Some(Cmd::Init) => {
            use std::io::Write;
            let mut file = std::fs::File::create_new("k7.toml")?;
            writeln!(
                file,
                "Theme = \"Catppuccin Mocha\"\nFrame = \"macos\"\nBackground = \"sequoia\"\nMargin = 48"
            )?;
            std::fs::create_dir_all(".k7")?;
            log("created k7.toml and .k7/; try k7 preview --profile k7.toml");
            Ok(())
        }
        Some(Cmd::Benchmark { runs }) => {
            let mut s = build_settings(&Tape { commands: vec![] }, &opts.set, Path::new("."))?;
            canvas(&mut s, opts);
            let mut times = Vec::new();
            for _ in 0..runs {
                let start = Instant::now();
                std::hint::black_box(still(&s, Path::new("."))?.encode_png()?);
                times.push(start.elapsed());
            }
            times.sort();
            println!(
                "PNG preview ({runs} runs): min {:.2?}, median {:.2?}, max {:.2?}",
                times[0],
                times[times.len() / 2],
                times.last().unwrap()
            );
            Ok(())
        }
        Some(Cmd::Batch {
            recordings,
            out_dir,
            extension,
            jobs,
        }) => {
            use rayon::prelude::*;
            if !opts.output.is_empty() || opts.preview || opts.adaptive {
                bail!("batch uses --out-dir and --extension, without preview or adaptive");
            }
            let mut outputs = std::collections::HashSet::new();
            let mut pairs = Vec::new();
            for path in recordings {
                if !is_cast(&path) && path.extension().is_none_or(|x| x != "k7") {
                    bail!("batch accepts .cast and .k7 inputs");
                }
                let output = out_dir
                    .join(path.file_name().context("missing filename")?)
                    .with_extension(&extension);
                if !outputs.insert(output.clone()) {
                    bail!("duplicate batch output {}", output.display());
                }
                pairs.push((path, output));
            }
            rayon::ThreadPoolBuilder::new()
                .num_threads(jobs as usize)
                .build()?
                .install(|| {
                    pairs.par_iter().try_for_each(|(input, output)| {
                        let mut options = opts.clone();
                        options.output = vec![output.clone()];
                        record_cast(input, &options, &log)
                    })
                })
        }
        Some(Cmd::Doctor) => {
            for name in ["bash", "ffmpeg", "gifsicle"] {
                println!(
                    "{name}: {}",
                    which::which(name)
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|_| "not found".into())
                );
            }
            let s = settings::Settings::default();
            println!(
                "font: {}",
                k7::font::Fonts::new(&s.font_family, s.font_size)?.family_name()
            );
            Ok(())
        }
        Some(Cmd::Inspect { recording }) => {
            use serde_json::json;
            let data = if let Some(path) = recording {
                let (rec, s) = k7::archive::load(&path)?;
                json!({"frames":rec.frames.len(),"snapshots":rec.snapshots.len(),"fps":s.framerate,"columns":s.columns,"rows":s.rows,"playback_speed":s.playback_speed})
            } else {
                json!({"version":env!("CARGO_PKG_VERSION"),"themes":theme::names().count(),"backgrounds":background::PRESETS.len(),"presets":settings::PRESETS.len()})
            };
            println!(
                "{}",
                if opts.json {
                    data.to_string()
                } else {
                    serde_json::to_string_pretty(&data)?
                }
            );
            Ok(())
        }
        Some(Cmd::Explain { tape }) => {
            for (line, c) in load(&tape)?.0.commands {
                println!("{line:4} {c:?}");
            }
            Ok(())
        }
        Some(Cmd::Fmt { tape }) => {
            let before = Tape::load(&tape)?;
            let text = std::fs::read_to_string(&tape)?;
            let formatted = text
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n");
            let after = Tape::parse(&formatted)?;
            if before.commands != after.commands {
                bail!("formatting would change tape semantics");
            }
            println!("{formatted}");
            Ok(())
        }
        Some(Cmd::Lint { tape }) => {
            let (t, base) = load(&tape)?;
            build_settings(&t, &opts.set, &base)?;
            let sensitive = k7::archive::sensitive(&[])?;
            let mut warnings = 0;
            for (line, c) in t.commands {
                let warning = match c {
                    Command::Sleep(d) if d >= Duration::from_secs(3) => {
                        "long fixed wait; consider Wait+Screen"
                    }
                    Command::Type { text, .. } | Command::Env(_, text)
                        if sensitive.is_match(&text) =>
                    {
                        "possibly sensitive input"
                    }
                    _ => continue,
                };
                warnings += 1;
                eprintln!("line {line}: {warning}");
            }
            if warnings > 0 {
                bail!("{warnings} lint warning(s)");
            }
            Ok(())
        }
        None => {
            let Some(path) = cli.tape else {
                bail!("no tape given; try `k7 new demo.tape` or `k7 --help`");
            };
            record(&path, opts, &log)
        }
        Some(Cmd::Docs {
            directory,
            out_dir,
            check,
        }) => {
            let staging = check.then(tempfile::tempdir).transpose()?;
            let dest = staging.as_ref().map_or(out_dir.as_path(), |d| d.path());
            let mut paths = std::fs::read_dir(directory)?
                .map(|e| e.map(|e| e.path()))
                .collect::<std::io::Result<Vec<_>>>()?;
            paths.retain(|p| p.extension().is_some_and(|x| x == "tape"));
            if paths.is_empty() {
                bail!("no .tape files found");
            }
            paths.sort();
            for path in paths {
                let mut options = opts.clone();
                options.output = vec![dest.join(path.file_name().unwrap()).with_extension("svg")];
                record(&path, &options, &log)?;
            }
            if let Some(dir) = staging {
                for file in std::fs::read_dir(dir.path())? {
                    let file = file?;
                    let expected = out_dir.join(file.file_name());
                    let data = std::fs::read(&expected)
                        .with_context(|| format!("reading {}", expected.display()))?;
                    if data != std::fs::read(file.path())? {
                        bail!("documentation asset changed: {}", expected.display());
                    }
                }
            }
            Ok(())
        }
        Some(Cmd::Audit { tape, mask }) => {
            let pattern = k7::archive::sensitive(&mask)?;
            let mut count = 0;
            for (i, line) in std::fs::read_to_string(tape)?.lines().enumerate() {
                if pattern.is_match(line) {
                    eprintln!("line {}: possible sensitive text", i + 1);
                    count += 1;
                }
            }
            if count > 0 {
                bail!("{count} potentially sensitive line(s)");
            }
            Ok(())
        }
        Some(Cmd::Capture {
            tape,
            smart,
            max_idle,
            redact,
            mask,
        }) => {
            let out = match opts.output.as_slice() {
                [] if tape != Path::new("-") => tape.with_extension("k7"),
                [path] if path.extension().is_some_and(|x| x == "k7") => path.clone(),
                _ => bail!("capture expects one -o file.k7"),
            };
            if out == tape {
                bail!("refusing to overwrite the input");
            }
            let (tape, base) = load_recording(&tape, opts)?;
            let mut s = build_settings(&tape, &opts.set, &base)?;
            s.auto_zoom |= smart;
            let mut renderer = Renderer::new(&s, &base)?;
            let pattern = (redact || !mask.is_empty())
                .then(|| k7::archive::sensitive(&mask))
                .transpose()?;
            if pattern.is_some()
                && tape
                    .commands
                    .iter()
                    .any(|(_, cmd)| matches!(cmd, Command::Screenshot(_)))
            {
                bail!("redacted capture cannot write Screenshot files");
            }
            let mut rec = runner::run(&tape, &s, &mut renderer, &log)?;
            if let Some(pattern) = pattern {
                k7::archive::redact(&mut rec, &pattern);
            }
            if smart {
                k7::archive::smart(&mut rec, s.framerate)?;
            }
            if let Some(ms) = max_idle {
                k7::archive::pace(
                    &mut rec,
                    (u64::from(ms.get()) * u64::from(s.framerate)).div_ceil(1000) as usize,
                );
            }
            k7::archive::save(&out, rec, &s)?;
            log(&format!("wrote {}", out.display()));
            Ok(())
        }
        Some(Cmd::Render { recording }) => {
            if !is_cast(&recording) && recording.extension().is_none_or(|x| x != "k7") {
                bail!("render accepts only .k7 or .cast recordings");
            }
            record_cast(&recording, opts, &log)
        }
        Some(Cmd::Presets) => {
            for (name, theme, frame, bg, _) in settings::PRESETS {
                println!("{name:16} {theme:20} {frame:18} {bg}");
            }
            Ok(())
        }
        Some(Cmd::Gallery { community }) => gallery(opts, community.as_deref()),
        Some(Cmd::New { name }) => {
            let path = if name.extension().is_none() {
                name.with_extension("tape")
            } else {
                name
            };
            if path.exists() {
                bail!("{} already exists", path.display());
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("demo");
            std::fs::write(
                &path,
                include_str!("../examples/template.tape").replace("demo", stem),
            )?;
            log(&format!(
                "created {} — record it with `k7 {}`",
                path.display(),
                path.display()
            ));
            Ok(())
        }
        Some(Cmd::Record { shell }) => record::run(
            shell.as_deref(),
            opts.output.first().map(PathBuf::as_path),
            &log,
        ),
        Some(Cmd::Validate { tapes }) => {
            let mut failed = 0;
            let mut reports = Vec::new();
            for t in &tapes {
                match load(t)
                    .and_then(|(tape, base)| build_settings(&tape, &opts.set, &base).map(|_| ()))
                {
                    Ok(()) if opts.json => reports.push(serde_json::json!({"path":t,"valid":true})),
                    Ok(()) => log(&format!("ok {}", t.display())),
                    Err(e) => {
                        failed += 1;
                        if opts.json {
                            reports.push(serde_json::json!({"path":t,"valid":false,"error":format!("{e:#}")}));
                        } else {
                            eprintln!("error: {}: {e:#}", t.display());
                        }
                    }
                }
            }
            if opts.json {
                println!("{}", serde_json::to_string(&reports)?);
            }
            if failed > 0 {
                bail!("{failed} tape(s) invalid");
            }
            Ok(())
        }
        Some(Cmd::Check { tapes, update }) => {
            let mut failed = 0;
            for t in &tapes {
                match check_tape(t, update, opts, &log) {
                    Ok(()) => log(&format!("pass {}", t.display())),
                    Err(e) => {
                        failed += 1;
                        eprintln!("FAIL {}: {e:#}", t.display());
                    }
                }
            }
            if failed > 0 {
                bail!("{failed} tape(s) failed check");
            }
            Ok(())
        }
        Some(Cmd::Preview { tape, interactive }) => {
            if interactive {
                let (t, base) = match tape.as_deref() {
                    Some(p) => load(p)?,
                    None => (Tape { commands: vec![] }, PathBuf::from(".")),
                };
                let settings = build_settings(&t, &opts.set, &base)?;
                preview::interactive(settings, &base, PREVIEW)
            } else {
                preview(tape.as_deref(), opts, &log)
            }
        }
        Some(Cmd::Studio { tape, web: true }) => {
            let path = tape.context("studio --web requires a .k7 recording; see k7 capture")?;
            let (rec, s) = k7::archive::load(&path)?;
            let mut clips = std::collections::BTreeMap::new();
            for (name, ..) in settings::PRESETS {
                let mut style = s.clone();
                style.apply("Preset", name)?;
                let renderer = Renderer::new(&style, Path::new("."))?;
                let svg = k7::svg::render_svg(&rec, &renderer, &style);
                clips.insert(name, preview::base64_encode(svg.as_bytes()));
            }
            let duration =
                rec.frames.len() as f64 / (s.framerate as f64 * s.playback_speed as f64).max(1.);
            let page = include_str!("studio.html")
                .replace("FRAME_COUNT", &rec.frames.len().to_string())
                .replace("SECONDS_JSON", &duration.to_string())
                .replace("CLIPS_JSON", &serde_json::to_string(&clips)?);
            let out = opts
                .output
                .first()
                .cloned()
                .unwrap_or_else(|| path.with_extension("studio.html"));
            if out.extension().is_none_or(|ext| ext != "html") {
                bail!("studio --web writes .html files");
            }
            encode::ensure_parent(&out)?;
            std::fs::write(&out, page)?;
            log(&format!("open {} in your browser", out.display()));
            Ok(())
        }
        Some(Cmd::Studio { tape, web: false }) => match tape {
            None => {
                let settings =
                    build_settings(&Tape { commands: vec![] }, &opts.set, Path::new("."))?;
                preview::interactive(settings, Path::new("."), PREVIEW)
            }
            Some(path) if is_cast(&path) => {
                let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
                let mut settings = build_settings(&Tape { commands: vec![] }, &opts.set, &base)?;
                let hdr = cast::read_header(&path)?;
                if !settings.width_set && settings.columns.is_none() {
                    settings.columns = Some(hdr.width.max(10));
                }
                if !settings.height_set && settings.rows.is_none() {
                    settings.rows = Some(hdr.height.max(2));
                }
                let renderer = Renderer::new(&settings, &base)?;
                let rec = cast::load_cast(&path, &settings, &renderer)?;
                preview::studio_timeline(rec, settings, &base)
            }
            Some(path) => {
                let (t, base) = load(&path)?;
                let settings = build_settings(&t, &opts.set, &base)?;
                let mut renderer = Renderer::new(&settings, &base)?;
                log(&format!("recording {} for studio...", path.display()));
                let rec = runner::run(&t, &settings, &mut renderer, &log)?;
                preview::studio_timeline(rec, settings, &base)
            }
        },
        Some(Cmd::Watch { tape }) => watch(&tape, opts, &log),
        Some(Cmd::Compare { left, right, gap }) => compare::run(compare::CompareOpts {
            left,
            right,
            output: opts
                .output
                .first()
                .cloned()
                .or_else(|| (!opts.preview).then(|| PathBuf::from("compare.gif"))),
            gap,
            optimize: opts.optimize,
            preview: opts.preview,
            quiet: opts.quiet,
        }),
        Some(Cmd::Themes { action: None }) => {
            use std::io::{IsTerminal, Write};
            let force = std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| v != "0");
            let no_color = std::env::var_os("NO_COLOR").is_some();
            let color = force || (std::io::stdout().is_terminal() && !no_color);
            let width = theme::names().map(str::len).max().unwrap_or(18);
            let mut out = std::io::stdout().lock();
            for n in theme::names() {
                let res = if color {
                    let t = theme::Theme::parse(n)?;
                    writeln!(out, "{}", theme::format_swatch_line(&t, width))
                } else {
                    writeln!(out, "{n}")
                };
                match res {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => return Ok(()),
                    Err(e) => return Err(e.into()),
                }
            }
            if let Err(e) = writeln!(
                out,
                "\nAlso: `Set Theme \"auto\"` (live terminal colors), `k7 themes detect` (export as JSON), or a JSON object"
            ) && e.kind() != std::io::ErrorKind::BrokenPipe
            {
                return Err(e.into());
            }
            Ok(())
        }
        Some(Cmd::Themes { action: Some(a) }) if a.eq_ignore_ascii_case("detect") => {
            let t = theme::Theme::detect_terminal()?;
            println!("Set Theme {}", t.to_json());
            Ok(())
        }
        Some(Cmd::Themes { action: Some(a) }) => {
            bail!("unknown `themes` argument `{a}` (expected `detect`)");
        }
        Some(Cmd::Frames { export: Some(name) }) => {
            let f =
                frame::Frame::builtin(&name).ok_or_else(|| anyhow!("unknown frame `{name}`"))?;
            print!("{}", f.to_toml());
            Ok(())
        }
        Some(Cmd::Frames { export: None }) => {
            for (n, about) in frame::BUILTIN {
                println!("{n:<16} {about}");
            }
            println!("\nCustomise: k7 frames macos > my.toml, edit, then `Set Frame \"my.toml\"`");
            Ok(())
        }
        Some(Cmd::Backgrounds) => {
            use std::io::{IsTerminal, Write};
            let force = std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| v != "0");
            let no_color = std::env::var_os("NO_COLOR").is_some();
            let color = force || (std::io::stdout().is_terminal() && !no_color);
            let width = background::PRESETS
                .iter()
                .map(|p| p.name.len())
                .max()
                .unwrap_or(10)
                + 2;
            let mut out = std::io::stdout().lock();
            for p in background::PRESETS {
                let res = if color {
                    writeln!(out, "{}", background::format_swatch_line(p, width))
                } else {
                    writeln!(out, "{:<width$} {}", p.name, p.about)
                };
                match res {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => return Ok(()),
                    Err(e) => return Err(e.into()),
                }
            }
            if let Err(e) = writeln!(
                out,
                "\nAlso: \"#1e1e2e\" (solid), \"#ff0080 #7928ca\" (gradient), or a path to a .png/.jpg"
            ) && e.kind() != std::io::ErrorKind::BrokenPipe
            {
                return Err(e.into());
            }
            Ok(())
        }
        Some(Cmd::Settings) => {
            for (k, about) in settings::KEYS {
                println!("{k:<14} {about}");
            }
            Ok(())
        }
        Some(Cmd::Skill { install: None }) => {
            print!("{SKILL}");
            Ok(())
        }
        Some(Cmd::Skill { install: Some(dir) }) => {
            let dir = match dir.strip_prefix("~/") {
                Some(rest) => {
                    PathBuf::from(std::env::var("HOME").context("HOME not set")?).join(rest)
                }
                None => PathBuf::from(dir),
            };
            let target = dir.join("k7");
            std::fs::create_dir_all(&target)?;
            std::fs::write(target.join("SKILL.md"), SKILL)?;
            log(&format!("installed {}", target.join("SKILL.md").display()));
            Ok(())
        }
    }
}

/// Let flags precede the subcommand (`k7 -q preview`): clap would
/// otherwise read `preview` as the tape path.
fn subcommand_first(mut args: Vec<String>) -> Vec<String> {
    use clap::CommandFactory;
    let cmd = Cli::command();
    let names: Vec<&str> = cmd
        .get_subcommands()
        .map(|c| c.get_name())
        .chain(["help"])
        .collect();
    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            break;
        }
        if names.contains(&a.as_str()) {
            let sub = args.remove(i);
            args.insert(1, sub);
            break;
        }
        if !a.starts_with('-') {
            break; // a tape path
        }
        // Options with a value: skip it.
        if matches!(
            a.as_str(),
            "-o" | "--output"
                | "-s"
                | "--set"
                | "--engine"
                | "--preset"
                | "--format"
                | "--profile"
                | "--edits"
                | "--var"
        ) {
            i += 1;
        }
        i += 1;
    }
    args
}

fn load_recording(path: &Path, opts: &Opts) -> Result<(Tape, PathBuf)> {
    let (mut tape, base) = load(path)?;
    for pair in &opts.vars {
        let (name, value) = pair.split_once('=').context("--var expects NAME=VALUE")?;
        if name.is_empty()
            || !name
                .bytes()
                .enumerate()
                .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
        {
            bail!("invalid variable name {name}")
        }
        tape.commands
            .push((0, Command::Env(name.into(), value.into())));
    }
    Ok((tape, base))
}

fn load(path: &Path) -> Result<(Tape, PathBuf)> {
    if path == Path::new("-") {
        let mut src = String::new();
        std::io::stdin().read_to_string(&mut src)?;
        return Ok((Tape::parse(&src).context("in <stdin>")?, PathBuf::from(".")));
    }
    let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let base = if base.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        base
    };
    Ok((Tape::load(path)?, base))
}

fn tape_outputs(tape: &Tape, opts: &Opts, engine: settings::Engine) -> Result<Vec<PathBuf>> {
    let mut outputs = opts.output.clone();
    if outputs.is_empty() {
        for (_, cmd) in &tape.commands {
            if let Command::Output(path) = cmd {
                let mut out = path.clone();
                if engine == settings::Engine::Svg
                    && matches!(
                        encode::kind_of(path)?,
                        encode::Kind::Gif | encode::Kind::Mp4 | encode::Kind::Webm
                    )
                {
                    out.set_extension("svg");
                }
                if !outputs.contains(&out) {
                    outputs.push(out);
                }
            }
        }
    }
    encode::validate_outputs(&outputs, engine)?;
    Ok(outputs)
}

fn check_tape(path: &Path, update: bool, opts: &Opts, log: &dyn Fn(&str)) -> Result<()> {
    let (tape, base) = load(path)?;
    let mut settings = build_settings(&tape, &opts.set, &base)?;
    if opts.optimize {
        settings.optimize = true;
    }
    let outputs = tape_outputs(&tape, opts, settings.engine)?;
    let mut renderer = Renderer::new(&settings, &base)?;
    let rec = runner::run(&tape, &settings, &mut renderer, &|_| {})?;
    if update {
        if !outputs.is_empty() {
            encode::write_outputs(&rec, &mut renderer, &outputs, &settings, &base, log)?;
        }
    } else {
        for o in &outputs {
            let p = if o.is_absolute() {
                o.clone()
            } else {
                base.join(o)
            };
            if !p.exists() {
                bail!("missing output {} (run `k7 check --update`)", o.display());
            }
            if matches!(encode::kind_of(o)?, encode::Kind::Text) {
                let existing = std::fs::read_to_string(&p)
                    .with_context(|| format!("reading {}", p.display()))?;
                let last_text = rec
                    .snapshots
                    .last()
                    .map(|s| s.contents())
                    .unwrap_or_default();
                let last_line = last_text
                    .lines()
                    .rev()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("")
                    .trim();
                if !last_line.is_empty() && !existing.contains(last_line) {
                    bail!(
                        "output {} is out of date (run `k7 check --update`)",
                        o.display()
                    );
                }
            }
        }
    }
    Ok(())
}

fn is_cast(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("cast"))
}

fn canvas(s: &mut settings::Settings, opts: &Opts) {
    if let Some(format) = opts.format {
        (s.width, s.height) = match format {
            Format::Vertical => (1080, 1920),
            Format::Square => (1080, 1080),
            Format::Landscape => (1920, 1080),
        };
        s.columns = None;
        s.rows = None;
    }
}

fn adaptive(
    path: &Path,
    opts: &Opts,
    rec: &runner::Recording,
    s: &settings::Settings,
    base: &Path,
    log: &dyn Fn(&str),
) -> Result<()> {
    let target = opts.output.first().map_or(path, PathBuf::as_path);
    let stem = target
        .file_stem()
        .and_then(|s| s.to_str())
        .context("expected a filename")?;
    if !stem
        .chars()
        .all(|c| c.is_alphanumeric() || "-_. ".contains(c))
    {
        bail!("use a simple output name with --adaptive");
    }
    for (mode, theme) in [("dark", "Catppuccin Mocha"), ("light", "GitHub Light")] {
        let mut style = s.clone();
        style.apply("Theme", theme)?;
        let out = target.with_file_name(format!("{stem}-{mode}.svg"));
        let mut renderer = Renderer::new(&style, base)?;
        encode::write_outputs(rec, &mut renderer, &[out], &style, base, log)?;
    }
    std::fs::write(
        target.with_file_name(format!("{stem}.picture.html")),
        format!(
            r#"<picture>
  <source media="(prefers-color-scheme: dark)" srcset="{stem}-dark.svg">
  <img src="{stem}-light.svg" alt="{stem} terminal demo">
</picture>
"#
        ),
    )?;
    Ok(())
}

fn record_cast(path: &Path, opts: &Opts, log: &dyn Fn(&str)) -> Result<()> {
    let base = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let (saved, mut settings) = if is_cast(path) {
        let header = cast::read_header(path)?;
        let mut settings = settings::Settings::default();
        if header.width > 0 {
            settings.columns = Some(header.width);
        }
        if header.height > 0 {
            settings.rows = Some(header.height);
        }
        if let Some(title) = header.title {
            settings.title = title;
        }
        (None, settings)
    } else {
        let (mut rec, mut s) = k7::archive::load(path)?;
        if let Some(path) = &opts.edits {
            let edits: studio::EditList = serde_json::from_reader(std::fs::File::open(path)?)?;
            edits.apply(&mut rec, &mut s)?;
        }
        (Some(rec), s)
    };
    let grid = settings.columns.zip(settings.rows);
    for o in &opts.set {
        let (k, v) = o
            .split_once('=')
            .ok_or_else(|| anyhow!("--set expects KEY=VALUE, got `{o}`"))?;
        settings
            .apply(k.trim(), v)
            .with_context(|| format!("--set {o}"))?;
    }
    if opts.optimize {
        settings.optimize = true;
    }
    canvas(&mut settings, opts);
    let mut outputs = opts.output.clone();
    if outputs.is_empty() && !opts.preview {
        outputs.push(path.with_extension(settings.engine.default_extension()));
    }
    encode::validate_outputs(&outputs, settings.engine)?;
    let mut renderer = Renderer::new(&settings, &base)?;
    if let (Some(_), Some((cols, rows))) = (opts.format, grid) {
        while renderer.layout.cols < cols || renderer.layout.rows < rows {
            if settings.font_size <= 4.0 {
                bail!(
                    "recorded grid {cols}x{rows} does not fit this format; reduce padding or choose a wider format"
                );
            }
            let scale = (renderer.layout.cols as f32 / cols as f32)
                .min(renderer.layout.rows as f32 / rows as f32);
            settings.font_size = (settings.font_size * scale).floor().max(4.0);
            renderer = Renderer::new(&settings, &base)?;
        }
    }
    log(&format!(
        "importing {} ({}x{} px, {}x{} cells, {} {}px)",
        path.display(),
        renderer.layout.width,
        renderer.layout.height,
        renderer.layout.cols,
        renderer.layout.rows,
        renderer.font_name(),
        settings.font_size
    ));
    let rec = match saved {
        Some(rec) => rec,
        None => cast::load_cast(path, &settings, &renderer)?,
    };
    log(&format!(
        "loaded {} frames ({:.1}s), {} distinct",
        rec.frames.len(),
        rec.frames.len() as f32 / settings.framerate as f32,
        rec.snapshots.len()
    ));
    if opts.adaptive {
        return adaptive(path, opts, &rec, &settings, &base, log);
    }
    if !outputs.is_empty() {
        encode::write_outputs(&rec, &mut renderer, &outputs, &settings, &base, log)?;
    }
    if opts.preview {
        preview::play_recording(&rec, &mut renderer, &settings)?;
    }
    Ok(())
}

fn with_preview_progress<T>(
    enabled: bool,
    phase: &str,
    log: &dyn Fn(&str),
    work: impl FnOnce(&dyn Fn(&str)) -> Result<T>,
) -> Result<T> {
    if !enabled {
        return work(log);
    }
    let inline = std::io::stderr().is_terminal();
    let clear = if inline { "\r\x1b[2K" } else { "" };
    let interval = Duration::from_secs(if inline { 1 } else { 2 });
    std::thread::scope(|scope| {
        let (done, stop) = mpsc::channel::<()>();
        scope.spawn(move || {
            let start = Instant::now();
            while let Err(RecvTimeoutError::Timeout) = stop.recv_timeout(interval) {
                let elapsed = start.elapsed().as_secs();
                let status = format!("{phase} ({elapsed}s elapsed)");
                if inline {
                    eprint!("{clear}{status}");
                } else {
                    eprintln!("{status}");
                }
            }
            if inline {
                eprint!("{clear}");
            }
        });
        let result = work(&|message| log(&format!("{clear}{message}")));
        drop(done);
        result
    })
}

fn record(path: &Path, opts: &Opts, log: &dyn Fn(&str)) -> Result<()> {
    if is_cast(path) || path.extension().is_some_and(|x| x == "k7") {
        return record_cast(path, opts, log);
    }
    let (tape, base) = load_recording(path, opts)?;
    let mut settings = build_settings(&tape, &opts.set, &base)?;
    if opts.optimize {
        settings.optimize = true;
    }
    canvas(&mut settings, opts);
    let mut outputs = if opts.adaptive || (opts.preview && opts.output.is_empty()) {
        Vec::new()
    } else {
        tape_outputs(&tape, opts, settings.engine)?
    };
    if outputs.is_empty() && !opts.preview {
        outputs.push(PathBuf::from("out").with_extension(settings.engine.default_extension()));
    }
    let mut renderer = Renderer::new(&settings, &base)?;
    log(&format!(
        "recording {} ({}x{} px, {}x{} cells, font {} at {} px)",
        path.display(),
        renderer.layout.width,
        renderer.layout.height,
        renderer.layout.cols,
        renderer.layout.rows,
        renderer.font_name(),
        settings.font_size
    ));
    let progress = opts.preview && !opts.quiet;
    let rec = with_preview_progress(progress, "recording preview", log, |log| {
        runner::run(&tape, &settings, &mut renderer, log)
    })?;
    log(&format!(
        "captured {} frames ({:.1}s), {} distinct",
        rec.frames.len(),
        rec.frames.len() as f32 / settings.framerate as f32,
        rec.snapshots.len()
    ));
    if opts.adaptive {
        return adaptive(path, opts, &rec, &settings, &base, log);
    }
    if !outputs.is_empty() {
        if opts.preview {
            log("writing requested outputs");
        }
        with_preview_progress(progress, "writing outputs", log, |log| {
            encode::write_outputs(&rec, &mut renderer, &outputs, &settings, &base, log)
        })?;
    }
    if opts.preview {
        log("opening terminal preview (q to quit)");
        preview::play_recording(&rec, &mut renderer, &settings)?;
    }
    Ok(())
}

fn watch(path: &Path, opts: &Opts, log: &dyn Fn(&str)) -> Result<()> {
    if !path.exists() {
        bail!("{} does not exist", path.display());
    }
    let mtime = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let mut last = mtime(path);
    log(&format!("watching {} (Ctrl+C to stop)...", path.display()));
    if let Err(e) = record(path, opts, log) {
        eprintln!("error: {e:#}");
    }
    loop {
        std::thread::sleep(std::time::Duration::from_millis(250));
        let cur = mtime(path);
        if cur != last {
            last = cur;
            log(&format!(
                "\nchange detected in {}, re-recording...",
                path.display()
            ));
            if let Err(e) = record(path, opts, log) {
                eprintln!("error: {e:#}");
            }
        }
    }
}

const PREVIEW: &str = "\x1b[1;34m>\x1b[0m echo \"hello from k7\"\r\nhello from k7\r\n\
\x1b[1;34m>\x1b[0m ls\r\n\x1b[1;34msrc\x1b[0m  \x1b[1;34mskills\x1b[0m  Cargo.toml  README.md  \x1b[1;32mrecord.sh\x1b[0m\r\n\
\x1b[1;34m>\x1b[0m git status --short\r\n \x1b[31mM\x1b[0m src/render.rs\r\n\x1b[32m??\x1b[0m demo.tape\r\n\
\x1b[1;34m>\x1b[0m ";

fn preview(tape: Option<&Path>, opts: &Opts, log: &dyn Fn(&str)) -> Result<()> {
    let (tape, base) = match tape {
        Some(p) => load(p)?,
        None => (Tape { commands: vec![] }, PathBuf::from(".")),
    };
    let mut settings = build_settings(&tape, &opts.set, &base)?;
    canvas(&mut settings, opts);
    let pix = still(&settings, &base)?;
    if opts.preview {
        if let Some(out) = opts.output.first() {
            encode::ensure_parent(out)?;
            pix.save_png(out)?;
            log(&format!("wrote {}", out.display()));
        }
        return preview::show_still(&pix.encode_png()?, pix.width(), pix.height());
    }
    let out = opts
        .output
        .first()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("preview.png"));
    encode::ensure_parent(&out)?;
    pix.save_png(&out)?;
    log(&format!("wrote {}", out.display()));
    Ok(())
}

fn still(settings: &settings::Settings, base: &Path) -> Result<tiny_skia::Pixmap> {
    let mut renderer = Renderer::new(settings, base)?;
    let l = &renderer.layout;
    let mut p = vt100::Parser::new(
        std::num::NonZeroU16::new(l.rows).expect("rows"),
        std::num::NonZeroU16::new(l.cols).expect("cols"),
        0,
    );
    p.process(PREVIEW.as_bytes());
    let fx = effects::FrameEffects {
        zoom_scale: settings.zoom.scale,
        zoom_focus_from: settings.zoom.focus,
        zoom_focus_to: settings.zoom.focus,
        zoom_focus_t: 1.0,
        tilt: settings.tilt,
        window_size: None,
        caption: settings.caption.clone().map(|t| (t, 1.0)),
        highlight: match settings.highlight {
            effects::HighlightSpec::None => None,
            effects::HighlightSpec::Rows { start, end } => Some((start as f32, end as f32, 1.0)),
        },
        keystrokes: Vec::new(),
        ..Default::default()
    };
    Ok(renderer.render_with_effects(p.screen(), true, &fx))
}

fn gallery(opts: &Opts, community: Option<&Path>) -> Result<()> {
    use std::fmt::Write;
    let out = opts
        .output
        .first()
        .map_or(Path::new("gallery.html"), PathBuf::as_path);
    let mut html = String::from(include_str!("gallery.html"));
    if let Some(dir) = community {
        catalog::append(dir, &mut html)?;
    }
    for (key, names) in [
        (
            "Preset",
            settings::PRESETS.iter().map(|p| p.0).collect::<Vec<_>>(),
        ),
        (
            "Background",
            background::PRESETS.iter().map(|p| p.name).collect(),
        ),
        ("Theme", theme::names().collect()),
    ] {
        for name in names {
            let label = name.replace('&', "&amp;").replace('<', "&lt;");
            write!(html, "<article>")?;
            if key == "Theme" {
                let t = theme::Theme::parse(name)?;
                write!(
                    html,
                    "<pre style='background:{};color:{}'>❯ k7 demo.tape<br>",
                    t.bg.to_hex(),
                    t.fg.to_hex()
                )?;
                for c in t.ansi {
                    write!(html, "<i style='background:{}'></i>", c.to_hex())?;
                }
                html.push_str("</pre>");
            } else {
                let mut s = settings::Settings::default();
                for (k, v) in [
                    ("Width", "480"),
                    ("Height", "270"),
                    ("FontSize", "12"),
                    ("Frame", "macos"),
                    (key, name),
                ] {
                    s.apply(k, v)?;
                }
                s.margin = Some(s.margin.unwrap_or(48) / 2);
                let png = still(&s, Path::new("."))?.encode_png()?;
                write!(
                    html,
                    "<img alt='' src='data:image/png;base64,{}'>",
                    preview::base64_encode(&png)
                )?;
            }
            write!(html, "<code>Set {key} &quot;{label}&quot;</code></article>")?;
        }
    }
    encode::ensure_parent(out)?;
    html.push_str("</main></html>");
    std::fs::write(out, html)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::subcommand_first;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn preset_overrides_can_be_refined() {
        for (name, _, frame, bg, _) in super::settings::PRESETS {
            let mut s = super::settings::Settings::default();
            s.apply("Preset", name).unwrap();
            s.apply("Theme", "Nord").unwrap();
            assert_eq!(s.theme.name, "Nord");
            assert_eq!(s.frame, *frame);
            assert_eq!(s.background.as_deref(), Some(*bg));
        }
    }

    #[test]
    fn flags_may_precede_subcommands() {
        assert_eq!(
            subcommand_first(v(&["k7", "-q", "--set", "Frame=macos", "preview"])),
            v(&["k7", "preview", "-q", "--set", "Frame=macos"])
        );
        // A tape path is left alone, even one named like a subcommand value.
        assert_eq!(
            subcommand_first(v(&["k7", "-o", "themes", "demo.tape"])),
            v(&["k7", "-o", "themes", "demo.tape"])
        );
    }
}
