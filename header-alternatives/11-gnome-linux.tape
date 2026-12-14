# Alternative 11: Linux / GNOME Native Developer Look
# Shows: One Dark theme, gnome frame, forest wallpaper, Keystrokes HUD,
#        `k7 inspect --json` capabilities + Spotlight + Zoom.

Output header-alternatives/11-gnome-linux.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 42
Set Padding 24
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "One Dark"
Set Frame "gnome"
Set Title "k7 — Linux & Rust CLI"
Set Background "forest"
Set SmoothCursor on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Easing "ease-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;32m\]cesar@dev\[\e[0m\]:\[\e[1;34m\]~/k7\[\e[0m\]$ '`
Enter
Type@0ms "clear"
Enter
Wait /\$$/
Show

Sleep 350ms
Caption "Native Rust binary for Linux, macOS & Windows"
Type "k7 frames"
Sleep 160ms
Enter
Wait+Screen /gnome/
Wait /\$$/
Sleep 700ms

Highlight@300ms "row 9..9"
Zoom@450ms 1.25 30% 66%
Sleep 1.1s

Highlight@300ms reset
Zoom@450ms reset
Sleep 300ms

Caption "Inspect capabilities or recordings as JSON"
Type "k7 inspect --json | head -n 4"
Sleep 160ms
Enter
Wait+Screen /version/
Wait /\$$/
Sleep 1.2s
Caption ""
Sleep 350ms
