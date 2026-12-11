# Scrollback — smooth ScrollUp and ScrollDown through terminal history.
Output public/examples/scrollback.gif

Set Shell "bash"
Set FontSize 15
Set Columns 62
Set Rows 12
Set Padding 20
Set Margin 26
Set Framerate 20
Set TypingSpeed 35ms
Set Theme "Dracula"
Set Frame "macos"
Set Background "ocean"
Set BorderRadius 12

Hide
Type "export PS1='\[\e[1;32m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Type `for i in $(seq -w 1 32); do printf '\e[90m12:00:%s\e[0m  \e[32mINFO\e[0m  processed job #\e[1;36m%s\e[0m\n' "$i" "$i"; done`
Enter
Sleep 300ms
Show

Sleep 600ms
ScrollUp@35ms 20
Sleep 900ms
ScrollDown@35ms 20
Sleep 800ms
