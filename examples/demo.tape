# Record the README header with k7 examples/demo.tape.
Output public/demo.gif
Require awk
Require git
Require head
Require tput

Set Width 1120
Set Height 600
Set Margin 31
Set Padding 22
Set FontSize 22
Set Framerate 20
Set CursorBlink false
Set Theme "Catppuccin Mocha"
Set Frame "macos-seamless"
Set Title "k7 / demo.tape"
Set Background "sonoma"
Set Device "macbook"
Set Backdrop "#100e1b"
Set Easing "ease-in-out"
Set TypingSpeed 34ms
Set Keystrokes on
Set Optimize on

Env GIT_PAGER cat
Env GIT_CONFIG_COUNT "1"
Env GIT_CONFIG_KEY_0 "color.diff"
Env GIT_CONFIG_VALUE_0 "always"

Hide
Type@0ms "clear"
Enter
Wait

# Show the whole MacBook before pushing in on the cassette.
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /from tape scripts/
Show
Sleep 550ms
Zoom@1100ms 1.20 center
Sleep 1.9s

Hide
Ctrl+D
Wait
Ctrl+L
Show
Zoom@650ms reset

# Pin the historical easing change so the diff stays the same as main advances.
Type "git diff -U1 89ac8b2^! -- examples/demo.tape | head -n 10"
Sleep 150ms
Hide
Enter
Wait+Screen /[+]Set Transition 550ms/
Wait
Show
Sleep 250ms
Highlight@300ms "row 7..10"
Zoom@550ms 1.38 29% 69%
Sleep 1s
Highlight@300ms "row 9..10"
Sleep 650ms
Highlight@350ms reset
Zoom@650ms reset
Sleep 700ms

# The 3D tilt and live resize scene from tilt-and-resize.tape.
Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_info() { printf '\e[1;35m◆ k7\e[0m  terminal recorder\n\e[90m──────────────────────────────\e[0m\n\e[32m●\e[0m 3D perspective tilt\n\e[36m●\e[0m Live PTY window resize\n\e[33m●\e[0m Zero GPU required\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 300ms
Type@40ms "k7_info"
Hide
Enter
Wait+Screen /Live PTY window resize/
Wait /❯$/
Show
Sleep 500ms

Tilt@600ms -10 6
Sleep 900ms

# Scale the example's window size for the header's larger terminal font.
Resize@600ms 625 330
Sleep 1.1s

Resize@600ms reset
Tilt@600ms 0 0
Sleep 900ms

# Reopen on the same cassette frame to match the start of the loop.
Hide
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /from tape scripts/
Show
Sleep 300ms
