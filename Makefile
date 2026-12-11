.PHONY: all build build-release install clean test ci check fmt lint run demo header gifs release

LEVEL ?= minor

# Default target
all: check build test

# Build debug version
build:
	cargo build

# Build release version
build-release:
	cargo build --release

# Install release binary to ~/.cargo/bin
install:
	CARGO_INCREMENTAL=0 cargo install --path . --locked --bins --force

# Clean build artifacts
clean:
	cargo clean

# Run tests (requires cargo-nextest)
test:
	cargo nextest run --no-tests=pass

# Mirror the CI workflow: fmt check, clippy, tests
ci: lint test

# Run clippy and check
check:
	cargo check
	cargo clippy -- -D warnings

# Format code
fmt:
	cargo fmt

# Lint (check formatting)
lint:
	cargo fmt -- --check
	cargo clippy -- -D warnings

# Run with arguments (usage: make run ARGS="--hello")
run:
	cargo run -- $(ARGS)

# Quick demo
demo: install
	@echo "=== k7 demo ==="
	k7 --help

# Dissolve between the aligned terminal windows, then play the original resize clip.
header:
	@set -eu; \
		tmp=$$(mktemp -d); \
		trap 'rm -rf "$$tmp"' 0; \
		clip=public/examples/tilt-and-resize.gif; \
		k7 examples/demo.tape -o "$$tmp/intro.gif"; \
		length=$$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$$tmp/intro.gif"); \
		frames=$$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 "$$tmp/intro.gif"); \
		delay=$$(ffprobe -v error -select_streams v:0 -show_entries packet=duration_time -of csv=p=0 "$$clip" | awk 'END {printf "%.0f", $$1 * 100}'); \
		ffmpeg -v error -i "$$tmp/intro.gif" -i "$$clip" \
			-filter_complex "[0:v]format=gbrp,setsar=1,split=3[intro][intro_colors][last]; \
				[1:v]scale=1120:-2:flags=neighbor,crop=1120:600,format=gbrp,setsar=1,split=3[outro][outro_colors][first]; \
				[last]trim=start_frame=$$((frames - 1)),setpts=PTS-STARTPTS,tpad=stop_mode=clone:stop_duration=0.4,fps=20,trim=end_frame=8[bridge_start]; \
				[first]trim=end_frame=1,setpts=PTS-STARTPTS,tpad=stop_mode=clone:stop_duration=0.4,fps=20,trim=end_frame=8[bridge_end]; \
				[bridge_start][bridge_end]xfade=duration=0.4:offset=0,split[bridge][bridge_colors]; \
				[intro_colors]palettegen=reserve_transparent=0[intro_palette]; \
				[bridge_colors]palettegen=reserve_transparent=0[bridge_palette]; \
				[outro_colors]palettegen=reserve_transparent=0[outro_palette]; \
				[intro_palette][bridge_palette][outro_palette]concat=n=3:v=1:a=0,setpts='if(eq(N,0),0,($$length+0.4*(N-1))/TB)'[palette]; \
				[intro][bridge][outro]concat=n=3:v=1:a=0[frames]; \
				[frames][palette]paletteuse=new=1:dither=none:diff_mode=rectangle" \
			-fps_mode passthrough -loop 0 -final_delay "$$delay" "$$tmp/demo.gif"; \
		mv "$$tmp/demo.gif" public/demo.gif

# Re-generate all README GIFs and screenshots from examples/*.tape
gifs: install
	k7 examples/quickstart.tape
	k7 examples/zoom-and-caption.tape
	k7 examples/tilt-and-resize.tape
	k7 examples/scrollback.tape
	k7 examples/macbook.tape
	k7 examples/spotlight-and-hud.tape
	k7 examples/browser.tape
	k7 examples/ipad.tape
	k7 examples/iphone.tape
	k7 compare examples/compare-left.tape examples/compare-right.tape -o public/examples/compare.gif --optimize
	$(MAKE) header

# Bump version, regenerate CHANGELOG.md, tag, publish, and push (requires cargo-release + git-cliff)
release:
	cargo release $(LEVEL) --execute --no-confirm
