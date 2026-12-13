# 3D Tilt & Live Resize — perspective tilt and live PTY reflow mid-recording.
Output public/examples/tilt-and-resize.gif

Set Shell "bash"
Set FontSize 16
Set Width 800
Set Height 460
Set Padding 22
Set Margin 30
Set Framerate 24
Set TypingSpeed 40ms
Set Theme "Rose Pine"
Set Frame "macos"
Set Background "sunset"
Set BorderRadius 12
Set Transition 550ms
Set Easing "ease-in-out"

Hide
Type `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type `k7_info() { printf '\e[1;35m◆ k7\e[0m  terminal recorder\n\e[90m──────────────────────────────\e[0m\n\e[32m●\e[0m 3D perspective tilt\n\e[36m●\e[0m Live PTY window resize\n\e[33m●\e[0m Zero GPU required\n'; }`
Enter
Type "clear"
Enter
Sleep 250ms
Show

Sleep 300ms
Type "k7_info"
Enter
Sleep 500ms

Tilt@600ms -10 6
Sleep 900ms

Resize@600ms 540 280
Sleep 1.1s

Resize@600ms reset
Tilt@600ms 0 0
Sleep 900ms
