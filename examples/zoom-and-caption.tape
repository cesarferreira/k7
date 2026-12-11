# Zoom & Captions — non-blocking camera focus pull with bottom subtitle overlay.
Output public/examples/zoom-and-caption.gif

Set Shell "bash"
Set FontSize 16
Set Width 800
Set Height 460
Set Padding 22
Set Margin 28
Set Framerate 24
Set TypingSpeed 40ms
Set Theme "Tokyo Night"
Set Frame "macos"
Set Background "aurora"
Set BorderRadius 12
Set Transition 500ms
Set Easing "ease-out"

Hide
Type `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type `build() { printf '\e[1;34m   Compiling\e[0m k7 v0.1.0\n\e[1;32m    Finished\e[0m release [optimized] in 4.21s\n\e[1;32m     Running\e[0m 46 tests — \e[1;32m46 passed\e[0m, 0 failed\n'; }`
Enter
Type "clear"
Enter
Sleep 250ms
Show

Sleep 300ms
Caption "Run a build and pull focus onto the summary"
Type "build"
Enter
Sleep 500ms

Zoom@550ms 1.45 34% 38%
Caption "Zoom smoothly into any region — or follow the cursor"
Sleep 1.8s

Zoom@550ms 1
Caption ""
Sleep 800ms
