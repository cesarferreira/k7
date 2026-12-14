# Alternative 22: iPhone Device Mockup (Pocket Terminal Hero)
# Shows: Device "iphone", MaterialOcean theme, minimal frame, big-sur wallpaper,
#        compact vertical layout with ANSI color bar + `k7 --version` & `k7 presets`.

Output header-alternatives/22-iphone-pocket.gif

Set Shell "bash"
Set Width 520
Set Height 760
Set Margin 22
Set Padding 18
Set FontSize 15
Set Framerate 20
Set CursorBlink false
Set Theme "MaterialOcean"
Set Frame "minimal"
Set Background "big-sur"
Set Device "iphone"
Set Backdrop "#0b0f19"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 38ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms `palette() { for c in 41 43 42 46 44 45; do printf '\e[%sm   \e[0m' "$c"; done; echo; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Type "k7 --version"
Sleep 160ms
Enter
Wait+Screen /k7 /
Wait /❯$/
Sleep 400ms

Type "palette"
Sleep 160ms
Enter
Wait /❯$/
Sleep 450ms

Type `k7 presets | awk '{print $1, "-", $2}'`
Sleep 180ms
Enter
Wait+Screen /product-hunt/
Wait /❯$/
Sleep 600ms

Highlight@300ms "row 6..10"
Zoom@450ms 1.18 35% 42%
Sleep 1.1s

Highlight@300ms reset
Zoom@450ms reset
Sleep 450ms
