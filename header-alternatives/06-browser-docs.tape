# Alternative 06: Browser Window Mockup + Capture-Once Offline Render Pipeline
# Shows: Device "browser", Nord theme, minimal frame, nordic wallpaper,
#        real `k7 capture` -> `k7 render --preset apple` workflow.

Output header-alternatives/06-browser-docs.gif

Set Shell "bash"
Set Width 1120
Set Height 600
Set Margin 28
Set Padding 22
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "Nord"
Set Frame "minimal"
Set Title "docs.k7.dev — capture & render"
Set Background "nordic"
Set Device "browser"
Set Backdrop "#0f172a"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt6 && mkdir -p /tmp/k7-alt6 && cd /tmp/k7-alt6"
Enter
Type@0ms `printf 'Set Width 800\nSet Height 400\nType "echo hello k7"\nEnter\nSleep 200ms\n' > demo.tape`
Enter
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Capture once into a portable .k7 recording"
Type "k7 capture demo.tape -o demo.k7"
Sleep 180ms
Enter
Wait+Screen /demo\.k7/
Wait /❯$/
Sleep 600ms

Caption "Re-render offline in any preset — no shell rerun"
Type "k7 render demo.k7 --preset apple -o hero.svg"
Sleep 180ms
Enter
Wait+Screen /wrote hero\.svg/
Wait /❯$/
Sleep 450ms

Highlight@300ms "row 6..6"
Zoom@450ms 1.24 28% 58%
Sleep 1.1s

Highlight@300ms reset
Zoom@450ms reset
Caption ""
Sleep 500ms
