# Alternative 20: MacBook Pro + Sonoma Waves + Spinning Cassette -> Quickstart
# Shows: Device "macbook", tokyonight-storm, macos-seamless, sonoma wallpaper,
#        spinning pixel-art cassette (examples/cassette.sh) + Zoom -> `k7 new` & `k7 validate`.

Output header-alternatives/20-sonoma-macbook-cassette.gif

Set Shell "bash"
Set Width 1160
Set Height 640
Set Margin 26
Set Padding 22
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "tokyonight-storm"
Set Frame "macos-seamless"
Set Title "k7 — ka-sept"
Set Background "sonoma"
Set Device "macbook"
Set Backdrop "#090d16"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt20 && mkdir -p /tmp/k7-alt20"
Enter
Type@0ms "clear"
Enter
Wait
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /from tape scripts/
Show

Sleep 450ms
Zoom@850ms 1.28 center
Sleep 1.5s

Hide
Ctrl+D
Wait
Type@0ms `cd /tmp/k7-alt20 && export PS1='\[\e[1;36m\]❯ \[\e[0m\]'; clear`
Enter
Wait /❯$/
Show
Zoom@500ms reset

Sleep 250ms
Caption "Scaffold, validate & render in seconds"
Type "k7 new hero.tape && k7 validate hero.tape"
Sleep 180ms
Enter
Wait+Screen /ok hero\.tape/
Wait /❯$/
Sleep 1.3s
Caption ""
Sleep 350ms
