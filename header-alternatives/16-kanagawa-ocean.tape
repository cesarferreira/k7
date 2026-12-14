# Alternative 16: Japanese Woodblock Kanagawa + Ocean Glass + Bar Cursor
# Shows: Kanagawa theme, ocean animated wallpaper, glassmorphism, CursorShape "bar",
#        real `k7 explain` on a tape script + Spotlight + Zoom.

Output header-alternatives/16-kanagawa-ocean.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 42
Set Padding 24
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "Kanagawa"
Set Frame "macos-seamless"
Set Title "k7 — explain & inspect"
Set Background "ocean"
Set WindowOpacity 0.88
Set BackdropBlur 12
Set AnimatedBackground on
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt16 && mkdir -p /tmp/k7-alt16 && cd /tmp/k7-alt16"
Enter
Type@0ms `printf 'Output demo.svg\nSet Theme "Kanagawa"\nSet Background "ocean"\nType "cargo build --release"\nEnter\nZoom@400ms 1.4 cursor\nSleep 1s\n' > demo.tape`
Enter
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Understand any .tape before running it"
Type "k7 explain demo.tape"
Sleep 180ms
Enter
Wait+Screen /Sleep/
Wait /❯$/
Sleep 700ms

Highlight@300ms "row 4..7"
Zoom@450ms 1.24 28% 48%
Sleep 1.2s

Highlight@300ms reset
Zoom@450ms reset
Caption ""
Sleep 450ms
