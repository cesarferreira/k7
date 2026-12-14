# Alternative 18: Swiss Monochrome Noir (Graphite + Snazzy + TitleCard + Underline Cursor)
# Shows: TitleCard, Snazzy theme, minimal frame, graphite vignette,
#        CursorShape "underline", Watermark, Spotlight + subtle Zoom.

Output header-alternatives/18-graphite-noir.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Margin 46
Set Padding 28
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Snazzy"
Set Frame "minimal"
Set Background "graphite"
Set Watermark "github.com/cesarferreira/k7"
Set WatermarkPosition "bottom-right"
Set WatermarkOpacity 0.45
Set SmoothCursor on
Set Easing "ease-out"
Set TypingSpeed 38ms
Set Optimize on
Env CLICOLOR_FORCE "1"

TitleCard@1.4s "k7" "Terminal recordings, refined."

Hide
Type@0ms `export PS1='\[\e[1;37m\]› \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /›$/
Show

Sleep 350ms
Type "k7 --version"
Sleep 160ms
Enter
Wait+Screen /k7 /
Wait /›$/
Sleep 450ms

Type "k7 presets"
Sleep 160ms
Enter
Wait+Screen /product-hunt/
Wait /›$/
Sleep 550ms

Highlight@300ms "row 4..8"
Zoom@450ms 1.20 34% 48%
Sleep 1.1s

Highlight@300ms reset
Zoom@450ms reset
Sleep 450ms
