# Alternative 23: Ultra-Crisp Pure White Alabaster (No Chrome + Pastel Gradient)
# Shows: Alabaster light theme, Frame "none" (borderless), custom pastel gradient,
#        HumanTyping, SmoothCursor — pure Swiss typography.

Output header-alternatives/23-alabaster-swiss.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 48
Set Padding 32
Set FontSize 20
Set Framerate 20
Set CursorBlink false
Set Theme "Alabaster"
Set Frame "none"
Set Background "#e0e7ff #fce7f3"
Set HumanTyping on
Set SmoothCursor on
Set Easing "ease-out"
Set TypingSpeed 40ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt23 && mkdir -p /tmp/k7-alt23 && cd /tmp/k7-alt23"
Enter
Type@0ms `export PS1='\[\e[1;34m\]→ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /→$/
Show

Sleep 400ms
Type "k7 new demo.tape"
Sleep 180ms
Enter
Wait+Screen /created demo\.tape/
Wait /→$/
Sleep 500ms

Type "k7 validate demo.tape"
Sleep 180ms
Enter
Wait+Screen /ok demo\.tape/
Wait /→$/
Sleep 500ms

Type "k7 demo.tape"
Sleep 180ms
Enter
Wait+Screen /wrote /
Wait /→$/
Sleep 1.3s
