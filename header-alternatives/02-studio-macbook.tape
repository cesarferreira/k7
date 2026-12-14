# Alternative 02: Studio MacBook Product Shot + 3D Tilt + Zoom + Live Resize
# Shows: Device "macbook", Catppuccin Mocha, Sequoia wallpaper, Zoom,
#        Highlight/Spotlight, 3D Tilt, Live PTY Resize, Watermark, Keystrokes HUD.

Output header-alternatives/02-studio-macbook.gif

Set Shell "bash"
Set Width 1120
Set Height 600
Set Margin 30
Set Padding 22
Set FontSize 19
Set Framerate 20
Set CursorBlink false
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Title "k7 — studio"
Set Background "sequoia"
Set Device "macbook"
Set Backdrop "#0d1117"
Set SmoothCursor on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Watermark "k7"
Set WatermarkPosition "top-right"
Set WatermarkOpacity 0.55
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_card() { printf '\e[1;35m◆ k7\e[0m  \e[90mv0.5.0 - terminal recorder in Rust\e[0m\n\e[90m────────────────────────────────────────────\e[0m\n  \e[32m●\e[0m  358 themes, 8 frames, 21 wallpapers\n  \e[36m●\e[0m  Animated SVG, GIF, MP4, WebM & .cast\n  \e[33m●\e[0m  Zoom, 3D tilt, spotlight & live resize\n  \e[35m●\e[0m  MacBook, iPad, iPhone & browser frames\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 500ms
Type "k7_card"
Sleep 180ms
Enter
Wait+Screen /browser frames/
Wait /❯$/
Sleep 600ms

# Push in and spotlight the feature list
Zoom@500ms 1.32 center
Highlight@300ms "row 3..6"
Sleep 1.2s

Highlight@300ms reset
Zoom@500ms reset
Sleep 350ms

# 3D perspective tilt + live PTY resize
Tilt@550ms -9 8
Sleep 750ms
Resize@550ms 620 320
Sleep 1.1s

Resize@550ms reset
Tilt@550ms reset
Sleep 600ms

Type "k7 presets"
Sleep 180ms
Enter
Wait+Screen /product-hunt/
Wait /❯$/
Sleep 1.3s
