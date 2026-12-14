# Alternative 17: Dusk Sunset Frosted Glass + Live ANSI Progress Bar
# Shows: Horizon theme, rings frame, animated sunset wallpaper, WindowOpacity 0.80,
#        BackdropBlur 16, spring easing, live ANSI progress animation + Zoom.

Output header-alternatives/17-sunset-glass-card.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 44
Set Padding 26
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Horizon"
Set Frame "rings"
Set Title "k7 — zero-dependency renderer"
Set Background "sunset"
Set WindowOpacity 0.80
Set BackdropBlur 16
Set AnimatedBackground on
Set SmoothCursor on
Set Easing "spring"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_demo_bar() { printf '\e[1;36m  recording\e[0m hero.tape (1200x600, 20 fps)\n'; for p in 15 35 60 85 100; do filled=$((p/4)); empty=$((25-filled)); bar=$(printf '%0.s█' $(seq 1 $filled)); pad=$(printf '%0.s░' $(seq 1 $empty)); printf '\r  \e[35m%s\e[90m%s\e[0m  \e[1m%3d%%\e[0m' "$bar" "$pad" "$p"; sleep 0.14; done; printf '\n\n  \e[1;32m✓ wrote hero.svg\e[0m  \e[90m(18 KB pure vector, 0 browser, 0 ffmpeg)\e[0m\n  \e[1;32m✓ wrote hero.gif\e[0m  \e[90m(340 KB optimized 128-color)\e[0m\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Fast native rendering with frosted glassmorphism"
Type "k7_demo_bar"
Sleep 160ms
Enter
Wait+Screen /optimized 128-color/
Wait /❯$/
Sleep 500ms

Highlight@300ms "row 4..5"
Zoom@450ms 1.24 32% 52%
Sleep 1.2s

Highlight@300ms reset
Zoom@450ms reset
Caption ""
Sleep 450ms
