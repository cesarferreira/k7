#!/bin/sh
# Draw the header's cassette in an alternate screen until Enter or EOF.
printf '\033[?1049h\033[?25l'
awk -v cols="$(tput cols)" '
BEGIN {
    color[" "] = "30;30;46"
    color["s"] = "169;153;222"
    color["i"] = "151;139;197"
    color["b"] = "68;56;104"
    color["v"] = "48;41;74"
    color["l"] = "100;82;155"
    color["d"] = "22;19;39"
    color["p"] = "240;110;164"
    color["a"] = "152;232;229"
    color["G"] = "244;239;255"
    color["g"] = "201;189;241"
    color["D"] = "52;43;85"
    indent = int((cols - 60) / 2)
    if (indent < 0) indent = 0
    split("9 9 10 11 11 11 10 9", spoke_rows)
    split("9 10 10 10 9 8 8 8", spoke_cols)
}
{ pixels[NR] = $0 }
function pixel(y, x, phase, symbol) {
    if (y == spoke_rows[phase] && (x == spoke_cols[phase] || x == spoke_cols[phase] + 12))
        return "G"
    symbol = substr(pixels[y], x, 1)
    return symbol == "" ? " " : symbol
}
function draw_row(y, phase, width, x, top, bottom) {
    printf "%*s", indent, ""
    width = (y == 15 || y == 17 || y == 19) ? 33 : 52
    for (x = 1; x <= width; x++) {
        top = pixel(y, x, phase)
        bottom = pixel(y + 1, x, phase)
        if (top == " " && bottom == " ")
            printf "\033[0m "
        else
            printf "\033[38;2;%s;48;2;%sm▀", color[top], color[bottom]
    }
    if (y == 15) printf "\033[0;1;38;2;244;239;255mTerminal GIFs, SVGs & video"
    if (y == 17) printf "\033[0;38;2;201;189;241mfrom .tape scripts in Rust"
    if (y == 19) printf "\033[0;38;2;152;232;229m$ cargo install k7"
    printf "\033[0m"
    if (y < NR - 1) printf "\n"
}
END {
    for (frame = 0; ; frame++) {
        printf "\033[H"
        for (y = 1; y <= NR; y += 2) draw_row(y, frame % 8 + 1)
        fflush()
        system(frame == 0 ? "sleep 0.75" : "sleep 0.12")
    }
}' <<'PIXELS' &

  ssssssssssssssssssssssssv
 sbbbbbbbbbbbbbbbbbbbbbbbbbv     GG
sibbbbbbbbbbbbbbbbbbbbbbbbbiv    GG       aaaaaaaa
sbblllllllllllllllllllllllbbv    GG   GG  aaaaaaaa
sblllllllllllllllllllllllllbv    GG  GG        aa
sblllllllllllllllllllllllllbv    GG GG        aa
sblllldiiidddddddddiiidllllbv    GGGG        aa
sblllligggivvvvvvvigggillllbv    GG GG      aa
sblllligDgibbbbbbbigDgillllbv    GG  GG     aa
sblllligggivvvvvvvigggillllbv    GG   GG    aa
sblpppdiiidddddddddiiidppplbv    GG    GG   aa
vblppppppppppppppppppppppplbv
vblaaaaaaaaaaaaaaaaaaaaaaalbv
vbbaaaaaaaaaaaaaaaaaaaaaaabbv
vbbbbbbbbbbbbbbbbbbbbbbbbbbbv
vbbbbbbbbvvvvvvvvvvvbbbbbbbbv
vibbbbbbvvvvvvvvvvvvvbbbbbbiv
vbbbbbbvvddvvvvvvvddvvbbbbbbv
 vbbbbvvvvvvvdddvvvvvvvbbbbv
  vbbvvvvvvvvvvvvvvvvvvvbbv

PIXELS
player=$!
finish() {
    kill "$player" 2>/dev/null
    wait "$player" 2>/dev/null
    printf '\033[?25h\033[?1049l'
}
trap finish 0
trap 'exit' INT TERM
IFS= read -r input || :
