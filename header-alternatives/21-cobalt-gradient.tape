# Alternative 21: Electric Custom Gradient + Cobalt2 + 3D Tilt + Cargo Test Vibe
# Shows: Custom 2-stop hex gradient ("#0ea5e9 #7c3aed"), Cobalt2 theme, macos frame,
#        3D Tilt, Keystrokes HUD, crisp green test summary + Spotlight + Zoom.

Output header-alternatives/21-cobalt-gradient.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 44
Set Padding 26
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Cobalt2"
Set Frame "macos"
Set Title "k7 — custom gradients & 3D tilt"
Set Background "#0ea5e9 #7c3aed"
Set SmoothCursor on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;33m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_ship() { printf '\e[1;36m  Compiling\e[0m k7 v0.5.0\n  \e[1;32mFinished\e[0m release [optimized] in 4.2s\n  \e[1;36mRunning\e[0m 78 tests...\n\n  test parser::tape_commands ... \e[1;32mok\e[0m\n  test runner::smooth_cursor ... \e[1;32mok\e[0m\n  test svg::vector_animation ... \e[1;32mok\e[0m\n\n  \e[1;32mtest result: ok.\e[0m 78 passed; 0 failed\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Custom hex gradients, 3D tilt & native speed"
Type "k7_ship"
Sleep 160ms
Enter
Wait+Screen /78 passed/
Wait /❯$/
Sleep 500ms

Tilt@550ms 5 -8
Highlight@300ms "row 9..9"
Zoom@450ms 1.24 28% 72%
Sleep 1.2s

Highlight@300ms reset
Zoom@450ms reset
Tilt@500ms reset
Caption ""
Sleep 450ms
