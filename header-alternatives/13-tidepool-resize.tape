# Alternative 13: Tidepool Live PTY Reflow & Format Matrix
# Shows: Monokai Pro theme, macos frame, animated tidepool wallpaper,
#        dramatic live PTY Resize animations (compact -> wide -> reset).

Output header-alternatives/13-tidepool-resize.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 40
Set Padding 24
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Monokai Pro"
Set Frame "macos"
Set Title "k7 — live PTY resize & formats"
Set Background "tidepool"
Set AnimatedBackground on
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_formats() { printf '\e[1;33mFORMAT   ENGINE      NOTES\e[0m\n\e[90m────────────────────────────────────────────\e[0m\n\e[32m.svg\e[0m     pure Rust   self-contained vector\n\e[36m.gif\e[0m     ffmpeg/Rust optimized 128-color\n\e[35m.mp4\e[0m     ffmpeg      H.264 + typing SFX\n\e[34m.webm\e[0m    ffmpeg      VP9 web video\n\e[33m.cast\e[0m    native      asciinema v2 import/export\n\e[37m.srt\e[0m     native      subtitles + chapters\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Every format from one .tape script"
Type "k7_formats"
Sleep 160ms
Enter
Wait+Screen /chapters/
Wait /❯$/
Sleep 700ms

Caption "Live PTY resize sends SIGWINCH mid-recording"
Resize@550ms 680 340
Sleep 1.0s

Resize@550ms 980 320
Sleep 1.0s

Resize@550ms reset
Caption ""
Sleep 700ms
