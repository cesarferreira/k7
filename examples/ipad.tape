# iPad Pro device mockup
Output public/examples/ipad.png

Set Shell "bash"
Set FontSize 16
Set Width 960
Set Height 640
Set Padding 24
Set Theme "Dracula"
Set Frame "macos"
Set Device "ipad"
Set Background "aurora"
Set Title "iPad Pro — terminal"

Hide
Type "export PS1='\[\e[1;32m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Type "printf 'k7 v0.3.0 — iPad Pro mockup\n\n  ✓ Zoom, 3D Tilt, Resize, Caption\n  ✓ Keystroke HUD & Row Spotlight\n  ✓ MacBook, iPad, iPhone & Browser frames\n'"
Enter
Sleep 400ms
