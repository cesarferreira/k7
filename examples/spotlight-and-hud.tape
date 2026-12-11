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
Set TypingSpeed 30ms

Hide
Type "export PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Caption "Keystroke HUD + Row Spotlight"
Type "printf '  1  PASS  render::zoom_and_tilt       (1.2ms)\n  2  PASS  audio::synth_thock_wav      (0.8ms)\n  3  FAIL  encode::palette_overflow    (4.1ms)\n  4  PASS  compare::side_by_side       (2.3ms)\n'"
Enter
Sleep 450ms

Caption "Spotlight the failing test"
Highlight@350ms "row 5..5"
Sleep 1.3s

Highlight@350ms "row 3..6"
Caption "Widen spotlight across all results"
Sleep 1.1s

Highlight@350ms "reset"
Caption ""
Ctrl+L
Sleep 500ms
