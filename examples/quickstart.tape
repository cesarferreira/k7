# Quickstart — minimal tape using Columns/Rows sizing and Catppuccin Mocha.
Output public/examples/quickstart.gif

Set Shell "bash"
Set FontSize 16
Set Columns 64
Set Rows 12
Set Padding 22
Set Margin 28
Set Framerate 20
Set TypingSpeed 45ms
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sonoma"
Set BorderRadius 12

Hide
Type `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type `about() { printf '\e[32m✓\e[0m VHS-compatible .tape\n\e[36m✓\e[0m Single Rust binary\n\e[35m✓\e[0m Zoom, 3D tilt, captions & live resize\n'; }`
Enter
Type "clear"
Enter
Sleep 250ms
Show

Sleep 350ms
Type "echo 'Hello from k7!'"
Enter
Sleep 600ms
Type "about"
Enter
Sleep 1.8s
