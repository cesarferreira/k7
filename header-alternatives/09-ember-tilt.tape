# Alternative 09: Dramatic 3D Tilt + Warm Ember Glassmorphism
# Shows: Gruvbox Dark theme, ember wallpaper, WindowOpacity + BackdropBlur + AnimatedBackground,
#        3D Tilt sweep left -> right -> level, Highlight, Spring easing.

Output header-alternatives/09-ember-tilt.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 44
Set Padding 26
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Gruvbox Dark"
Set Frame "macos-seamless"
Set Title "k7 — native Rust renderer"
Set Background "ember"
Set WindowOpacity 0.84
Set BackdropBlur 14
Set AnimatedBackground on
Set SmoothCursor on
Set Easing "spring"
Set TypingSpeed 34ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;33m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_why() { printf '\e[1;33m  k7 vs browser recorders\e[0m\n\e[90m  ────────────────────────────────────────\e[0m\n  \e[32m✓\e[0m  No Chromium, no ttyd, no headless DOM\n  \e[32m✓\e[0m  Real PTY + native Rust vector/raster\n  \e[32m✓\e[0m  Pure-vector animated SVG (zero ffmpeg)\n  \e[32m✓\e[0m  358 themes, 8 frames, 21 wallpapers\n  \e[32m✓\e[0m  Zoom, 3D tilt, spotlight & glass blur\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Tilt@500ms 5 -9
Sleep 450ms
Type "k7_why"
Sleep 160ms
Enter
Wait+Screen /glass blur/
Wait /❯$/
Sleep 700ms

Tilt@650ms -5 9
Highlight@350ms "row 3..7"
Sleep 1.2s

Highlight@350ms reset
Tilt@600ms reset
Zoom@500ms 1.18 center
Sleep 900ms

Zoom@500ms reset
Sleep 450ms
