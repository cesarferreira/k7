# Alternative 14: Ultra-Clean Minimalist Lavender (No Title Bar + AutoZoom)
# Shows: rose-pine-dawn theme, minimal frame (no chrome), lavender wallpaper,
#        AutoZoom, HumanTyping, SmoothCursor — pure minimalist focus.

Output header-alternatives/14-lavender-minimal.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 48
Set Padding 30
Set FontSize 20
Set Framerate 24
Set CursorBlink false
Set Theme "rose-pine-dawn"
Set Frame "minimal"
Set Background "lavender"
Set AutoZoom on
Set HumanTyping on
Set SmoothCursor on
Set Easing "ease-out"
Set TypingSpeed 44ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 450ms
Type "k7 --version"
Sleep 200ms
Enter
Wait+Screen /k7 /
Wait /❯$/
Sleep 1.1s

Type "k7 presets"
Sleep 200ms
Enter
Wait+Screen /product-hunt/
Wait /❯$/
Sleep 1.8s
