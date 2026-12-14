# Alternative 03: Product Launch Reel (TitleCard -> AutoZoom + Emoji/Ligatures -> OutroCard)
# Shows: TitleCard, OutroCard, AutoZoom, HumanTyping, SmoothCursor,
#        Ligatures, Color Emoji, Dracula+ on Big Sur wallpaper.

Output header-alternatives/03-product-launch.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Padding 26
Set Margin 40
Set FontSize 20
Set Framerate 24
Set CursorBlink false
Set Theme "Dracula+"
Set Frame "macos-seamless"
Set Title "k7 — cargo install k7"
Set Background "big-sur"
Set AutoZoom on
Set HumanTyping on
Set SmoothCursor on
Set Ligatures on
Set Easing "spring"
Set TypingSpeed 44ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;32m\]❯ \[\e[0m\]'`
Enter
Type@0ms `show_demo() { printf '\n  \e[1;36mfn\e[0m \e[1;33mrender\e[0m(tape: &Tape) -> Result<Demo> {\n      tape.fps >= 24 && tape.browser != true\n  }\n\n  \e[1;32m✓\e[0m Rendered \e[1mdemo.svg\e[0m  (31 KB - pure vector) ✨\n  \e[1;32m✓\e[0m Rendered \e[1mdemo.gif\e[0m  (optimized - 24fps) 🚀\n  \e[1;32m✓\e[0m Rendered \e[1mdemo.mp4\e[0m  (H.264 + thock SFX) 🔥\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

TitleCard@1.6s "k7" "Animated SVGs, GIFs & videos from .tape scripts"

Sleep 400ms
Type "k7 --version"
Sleep 200ms
Enter
Wait+Screen /k7 /
Wait /❯$/
Sleep 1.1s

Type "show_demo"
Sleep 200ms
Enter
Wait+Screen /thock SFX/
Wait /❯$/
Sleep 1.8s

OutroCard@1.7s "cargo install k7" "Zero browser | Pure Rust | VHS compatible"
