# Alternative 08: Stealth Hacker Terminal (Matrix + Rings + Obsidian)
# Shows: matrix theme, rings frame, obsidian wallpaper, Watermark, Keystrokes HUD,
#        `k7 doctor`, `k7 audit`, and `k7 lint` diagnostics.

Output header-alternatives/08-hacker-matrix.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 40
Set Padding 26
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "matrix"
Set Frame "rings"
Set Title "k7 // diagnostics & audit"
Set Background "obsidian"
Set SmoothCursor on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Watermark "k7 v0.5"
Set WatermarkPosition "top-right"
Set WatermarkOpacity 0.55
Set Easing "ease-out"
Set TypingSpeed 34ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt8 && mkdir -p /tmp/k7-alt8 && cd /tmp/k7-alt8"
Enter
Type@0ms `printf 'Output demo.svg\nType "echo ready"\nEnter\nSleep 500ms\n' > clean.tape`
Enter
Type@0ms `export PS1='\[\e[1;32m\]$ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /\$$/
Show

Sleep 350ms
Type "k7 doctor"
Sleep 150ms
Enter
Wait+Screen /font:/
Wait /\$$/
Sleep 600ms

Type "k7 audit clean.tape && k7 validate clean.tape"
Sleep 150ms
Enter
Wait+Screen /ok clean\.tape/
Wait /\$$/
Sleep 450ms

Highlight@300ms "row 7..7"
Zoom@450ms 1.24 25% 62%
Sleep 1.2s

Highlight@300ms reset
Zoom@450ms reset
Sleep 600ms
