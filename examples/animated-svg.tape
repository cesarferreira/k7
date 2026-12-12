# Self-contained animated SVG (pure vector, zero ffmpeg)
Output public/examples/animated-svg.svg

Set Shell "bash"
Set FontSize 15
Set Width 840
Set Height 420
Set Padding 20
Set Framerate 15
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "ocean"
Set Title "k7 — animated SVG"
Set TypingSpeed 45ms
Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;34m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Type "k7 --version && echo 'Pure vector animated SVG — crisp at any zoom!'"
Enter
Sleep 1.4s
