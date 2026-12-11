# Left side of `k7 compare` (Dark theme)
Set Shell "bash"
Set FontSize 15
Set Width 480
Set Height 360
Set Padding 20
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "graphite"
Set Title "Catppuccin Mocha"
Set TypingSpeed 40ms

Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Type "k7 themes | head -n 6"
Enter
Sleep 1.2s
