# Alternative 12: Windows 11 Frame + Warm Desert + VHS Migration
# Shows: Ayu Mirage theme, windows frame, desert wallpaper,
#        `k7 migrate` converting a VHS tape + `k7 validate`.

Output header-alternatives/12-windows-fluent.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 42
Set Padding 24
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "Ayu Mirage"
Set Frame "windows"
Set Title "PowerShell — k7"
Set Background "desert"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt12 && mkdir -p /tmp/k7-alt12 && cd /tmp/k7-alt12"
Enter
Type@0ms `printf 'Output demo.gif\nSet WindowBar Colorful\nSet MarginFill "#1e1e2e"\nType "echo hello"\nEnter\n' > vhs.tape`
Enter
Type@0ms `export PS1='\[\e[1;33m\]PS>\[\e[0m\] '`
Enter
Type@0ms "clear"
Enter
Wait /PS>$/
Show

Sleep 350ms
Caption "Drop-in VHS compatibility — migrate existing tapes in 1 command"
Type "k7 migrate vhs.tape > k7.tape && cat k7.tape"
Sleep 180ms
Enter
Wait+Screen /Enter/
Wait /PS>$/
Sleep 750ms

Highlight@300ms "row 3..4"
Zoom@450ms 1.22 28% 34%
Sleep 1.1s

Highlight@300ms reset
Zoom@450ms reset
Sleep 300ms

Caption "Validate and render anywhere"
Type "k7 validate k7.tape"
Sleep 160ms
Enter
Wait+Screen /ok k7\.tape/
Wait /PS>$/
Sleep 1.2s
Caption ""
Sleep 350ms
