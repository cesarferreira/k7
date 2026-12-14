# Alternative 01: Frosted Glassmorphism + Animated Aurora + Real k7 Workflow
# Shows: WindowOpacity, BackdropBlur, AnimatedBackground, SmoothCursor,
#        HumanTyping, Keystrokes HUD, Captions, Spotlight, and real k7 commands.

Output header-alternatives/01-glass-aurora.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Padding 26
Set Margin 44
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Tokyo Night"
Set Frame "macos-seamless"
Set Title "k7 — frosted glass & aurora"
Set Background "aurora"
Set WindowOpacity 0.80
Set BackdropBlur 16
Set AnimatedBackground on
Set SmoothCursor on
Set HumanTyping on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Easing "ease-in-out"
Set TypingSpeed 38ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt1 && mkdir -p /tmp/k7-alt1 && cd /tmp/k7-alt1"
Enter
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "1. Scaffold a tape in one command"
Type "k7 new launch"
Sleep 180ms
Enter
Wait+Screen /created/
Wait /❯$/
Sleep 900ms

Caption "2. Validate syntax before recording"
Type "k7 validate launch.tape"
Sleep 180ms
Enter
Wait+Screen /ok /
Wait /❯$/
Sleep 850ms

Caption "3. Render an instant styled preview"
Type "k7 preview --preset cinematic -o hero.png"
Sleep 180ms
Enter
Wait+Screen /wrote hero.png/
Wait /❯$/
Sleep 450ms

Highlight@350ms "row 6..6"
Zoom@450ms 1.25 32% 55%
Sleep 1.2s

Highlight@350ms reset
Zoom@450ms reset
Caption "Zero browser | Pure Rust | Animated SVG, GIF & MP4"
Sleep 1.4s
Caption ""
Sleep 400ms
