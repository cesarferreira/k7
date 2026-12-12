# Automatic cursor-following zoom, humanized typing cadence, and smooth cursor glide
Output public/examples/auto-zoom.gif

Set Shell "bash"
Set FontSize 16
Set Width 880
Set Height 460
Set Padding 24
Set Framerate 24
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sequoia"
Set Title "k7 — auto-zoom + human typing"
Set AutoZoom on
Set HumanTyping on
Set SmoothCursor on
Set Optimize on
Set TypingSpeed 48ms
Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;36m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Caption "AutoZoom follows the cursor while typing"
Type "k7 themes | head -n 8"
Enter
Sleep 1.4s

Caption "Idle pauses smoothly zoom back out"
Type "echo 'HumanTyping + SmoothCursor + AutoZoom'"
Enter
Sleep 1.4s
Caption ""
Sleep 400ms
