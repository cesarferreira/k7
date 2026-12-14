# Alternative 07: iPad Pro Device Mockup + Colorful Scrollback Navigation
# Shows: Device "ipad", Rose Pine theme, macos-seamless frame, monterey wallpaper,
#        `k7 backgrounds` color swatches, ScrollUp / ScrollDown, Keystrokes HUD.

Output header-alternatives/07-ipad-pro.gif

Set Shell "bash"
Set Width 1100
Set Height 640
Set Margin 28
Set Padding 20
Set FontSize 16
Set Framerate 20
Set CursorBlink false
Set Theme "Rose Pine"
Set Frame "macos-seamless"
Set Title "k7 — 21 built-in wallpapers"
Set Background "monterey"
Set Device "ipad"
Set Backdrop "#120e1c"
Set SmoothCursor on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 400ms
Caption "21 built-in wallpapers with live color swatches"
Type "k7 backgrounds"
Sleep 180ms
Enter
Wait+Screen /obsidian/
Wait /❯$/
Sleep 700ms

Caption "Smooth scrollback through terminal history"
ScrollUp@70ms 10
Sleep 850ms
ScrollDown@70ms 10
Sleep 850ms

Caption ""
Sleep 400ms
