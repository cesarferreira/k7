# Alternative 24: Interactive Typing, Typo Correction & Keystrokes HUD
# Shows: iceberg-dark theme, macos-seamless, nordic wallpaper, CursorShape "bar",
#        HumanTyping + deliberate Backspace/Ctrl+W editing + live Keystrokes HUD.

Output header-alternatives/24-iceberg-keystrokes.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 42
Set Padding 24
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "iceberg-dark"
Set Frame "macos-seamless"
Set Title "k7 — human typing & keystrokes HUD"
Set Background "nordic"
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set HumanTyping on
Set SmoothCursor on
Set Easing "ease-out"
Set TypingSpeed 44ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Human-paced typing with live Keystrokes HUD"
Type "k7 --helpp"
Sleep 260ms
Backspace
Sleep 180ms
Enter
Wait+Screen /Examples:/
Wait /❯$/
Sleep 600ms

Highlight@300ms "row 11..15"
Zoom@450ms 1.24 28% 72%
Sleep 1.2s

Highlight@300ms reset
Zoom@450ms reset
Caption ""
Sleep 450ms
