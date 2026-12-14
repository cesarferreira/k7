# Alternative 19: Classic Editorial Paper (Solarized Light + Paper + AutoZoom)
# Shows: Solarized Light theme, macos-light frame, paper wallpaper,
#        AutoZoom, Keystrokes HUD, real `k7 fmt` + `k7 validate`.

Output header-alternatives/19-solarized-paper.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 42
Set Padding 24
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "Solarized Light"
Set Frame "macos-light"
Set Title "k7 — format & validate"
Set Background "paper"
Set AutoZoom on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set SmoothCursor on
Set Easing "ease-out"
Set TypingSpeed 40ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt19 && mkdir -p /tmp/k7-alt19 && cd /tmp/k7-alt19"
Enter
Type@0ms `printf 'Output   demo.svg\nSet   Theme "Solarized Light"\nType "echo hello"\nEnter\n' > messy.tape`
Enter
Type@0ms `export PS1='\[\e[1;34m\]$ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /\$$/
Show

Sleep 400ms
Type "k7 fmt messy.tape"
Sleep 180ms
Enter
Wait+Screen /Enter/
Wait /\$$/
Sleep 900ms

Type "k7 validate messy.tape"
Sleep 180ms
Enter
Wait+Screen /ok messy\.tape/
Wait /\$$/
Sleep 1.3s
