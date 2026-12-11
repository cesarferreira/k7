# Record the intro. Run make header to append the original resize clip.
Output demo-intro.gif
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
Set Zoom "1.20 center"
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

# Pull back from the cassette to reveal the MacBook.
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /from tape scripts/
Show
Sleep 550ms
Tilt@650ms 5 -13 1.5
Sleep 700ms
Zoom@1100ms reset
Tilt@1100ms reset
Sleep 2.45s

Hide
Ctrl+D
Wait
Ctrl+L
Show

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

# Match the empty terminal at the start of the resize clip.
Hide
Type@0ms `PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear`
Enter
Wait /❯$/
Show
Zoom@550ms 1.21 50% 48.5%
Sleep 600ms
