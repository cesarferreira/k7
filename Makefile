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

# Record the full README header.
header:
	k7 examples/demo.tape

# Re-generate all README animations and screenshots from examples/*.tape
gifs: install
	k7 examples/space-crawl.tape
	k7 examples/quickstart.tape
	k7 examples/zoom-and-caption.tape
	k7 examples/tilt-and-resize.tape
	k7 examples/scrollback.tape
	k7 examples/macbook.tape
	k7 examples/spotlight-and-hud.tape
	k7 examples/auto-zoom.tape
	k7 examples/glassmorphism.tape
	k7 examples/title-cards.tape
	k7 examples/animated-svg.tape
	k7 examples/browser.tape
	k7 examples/ipad.tape
	k7 examples/iphone.tape
	k7 compare examples/compare-left.tape examples/compare-right.tape -o public/examples/compare.svg
	$(MAKE) header

# Bump version, regenerate CHANGELOG.md, tag, publish, and push (requires cargo-release + git-cliff)
release:
	cargo release $(LEVEL) --execute --no-confirm
