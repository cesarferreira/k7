# Alternative 25 (Left pane for `k7 compare`): macOS Sequoia Look
# Render combined GIF with:
#   k7 compare header-alternatives/25-compare-left.tape header-alternatives/25-compare-right.tape -o header-alternatives/25-compare-os-frames.gif

Set Shell "bash"
Set Width 600
Set Height 520
Set Padding 18
Set Margin 24
Set FontSize 13
Set Framerate 20
Set CursorBlink false
Set Theme "Catppuccin Macchiato"
Set Frame "macos-seamless"
Set Title "macOS — Catppuccin + Sequoia"
Set Background "sequoia"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;32m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "macOS seamless frame"
Type "k7 --version"
Sleep 160ms
Enter
Wait+Screen /k7 /
Wait /❯$/
Sleep 400ms

Type "k7 presets"
Sleep 160ms
Enter
Wait+Screen /product-hunt/
Wait /❯$/
Sleep 650ms

Highlight@300ms "row 4..8"
Sleep 1.2s
Highlight@300ms reset
Caption ""
Sleep 600ms
