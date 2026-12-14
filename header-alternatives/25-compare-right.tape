# Alternative 25 (Right pane for `k7 compare`): Windows 11 Desert Look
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
Set Theme "PaleNightHC"
Set Frame "windows"
Set Title "Windows 11 — PaleNight + Desert"
Set Background "desert"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;33m\]PS>\[\e[0m\] '`
Enter
Type@0ms "clear"
Enter
Wait /PS>$/
Show

Sleep 350ms
Caption "Windows 11 native frame"
Type "k7 --version"
Sleep 160ms
Enter
Wait+Screen /k7 /
Wait /PS>$/
Sleep 400ms

Type "k7 presets"
Sleep 160ms
Enter
Wait+Screen /product-hunt/
Wait /PS>$/
Sleep 650ms

Highlight@300ms "row 4..8"
Sleep 1.2s
Highlight@300ms reset
Caption ""
Sleep 600ms
