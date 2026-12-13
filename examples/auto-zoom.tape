# Automatic cursor-following zoom, humanized typing cadence, and smooth cursor glide
Output public/examples/auto-zoom.svg
Require grep

Set Shell "bash"
Set FontSize 18
Set Width 880
Set Height 428
Set Padding 24
Set Framerate 60
Set CursorBlink false
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sequoia"
Set Title "k7 — AutoZoom"
Set AutoZoom on
Set HumanTyping on
Set SmoothCursor on
Set TypingSpeed 52ms
Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;36m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Sleep 550ms
Type "k7 --version"
Sleep 240ms
Enter
Sleep 1.45s

Type "k7 backgrounds | grep -E 'ocean|sunset|forest|aurora'"
Sleep 280ms
Enter
Sleep 2.25s
