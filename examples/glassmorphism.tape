# Frosted glassmorphism window over an animated wallpaper
Output public/examples/glassmorphism.gif

Set Shell "bash"
Set FontSize 16
Set Width 880
Set Height 460
Set Padding 24
Set Framerate 20
Set Theme "Tokyo Night"
Set Frame "macos-seamless"
Set Background "aurora"
Set Title "k7 — glassmorphism + animated bg"
Set WindowOpacity 0.78
Set BackdropBlur 16
Set AnimatedBackground on
Set SmoothCursor on
Set Optimize on
Set TypingSpeed 42ms
Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Caption "WindowOpacity 0.78 + BackdropBlur 16 + AnimatedBackground"
Type "k7 backgrounds | head -n 9"
Enter
Sleep 2.0s
Caption ""
Sleep 600ms
