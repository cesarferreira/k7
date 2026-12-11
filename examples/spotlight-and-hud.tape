# Keystroke HUD, row spotlight, and corner watermark
Output public/examples/spotlight-and-hud.gif
Output public/examples/spotlight-and-hud.srt

Set Shell "bash"
Set FontSize 16
Set Width 920
Set Height 480
Set Padding 24
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sonoma"
Set Title "k7 — spotlight + keystroke HUD"
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set Watermark "k7.dev"
Set WatermarkPosition "top-right"
Set WatermarkOpacity 0.65
Set Optimize on
Set TypingSpeed 45ms
Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Caption "Keystroke HUD + Row Spotlight"
Type "k7 backgrounds | head -n 9"
Enter
Sleep 600ms

Caption "Spotlight a single row"
Highlight@350ms "row 4..4"
Sleep 1.3s

Caption "Highlight a range of rows"
Highlight@350ms "row 2..5"
Sleep 1.2s

Highlight@350ms "reset"
Caption ""
Ctrl+L
Sleep 500ms
