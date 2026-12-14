#!/bin/sh
set -eu

command -v agent-browser >/dev/null || {
    echo 'Studio screenshot requires agent-browser. Run npm install -g agent-browser && agent-browser install' >&2
    exit 1
}

tmp=$(mktemp -d)
browser() { agent-browser --session "k7-studio-$$" "$@"; }
trap 'browser close >/dev/null 2>&1 || :; rm -rf "$tmp"' EXIT

k7 capture examples/quickstart.tape -o "$tmp/demo.k7"
k7 studio --web "$tmp/demo.k7" -o "$tmp/studio.html"
browser open "file://$tmp/studio.html"
browser set viewport 1280 820 1.5
browser find role button click --name cinematic
# Pause on the completed command output, then wait for the replacement SVG.
browser eval 'const slider = document.querySelector("footer input");
    slider.value = slider.max - 5;
    slider.dispatchEvent(new Event("input"));
    document.querySelector("main img").decode()'
browser screenshot "$tmp/studio.png"
mv "$tmp/studio.png" public/studio.png
