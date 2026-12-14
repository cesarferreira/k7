# Alternative 10: Retro Synthwave Cassette Hero
# Shows: synthwave theme, rings frame, cyberpunk animated wallpaper,
#        spinning pixel-art cassette (examples/cassette.sh), Zoom, TitleCard.

Output header-alternatives/10-synthwave-cassette.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 36
Set Padding 22
Set FontSize 21
Set Framerate 20
Set CursorBlink false
Set Theme "synthwave"
Set Frame "rings"
Set Title "k7 — ka-sept"
Set Background "cyberpunk"
Set AnimatedBackground on
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "clear"
Enter
Wait
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /from tape scripts/
Show

Sleep 500ms
Zoom@900ms 1.26 center
Sleep 1.8s

Hide
Ctrl+D
Wait
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear`
Enter
Wait /❯$/
Show
Zoom@550ms reset

Sleep 250ms
Caption "Record animated SVGs, GIFs & videos from .tape scripts"
Type "k7 --version && k7 presets"
Sleep 180ms
Enter
Wait+Screen /product-hunt/
Wait /❯$/
Sleep 1.4s
Caption ""
Sleep 350ms
