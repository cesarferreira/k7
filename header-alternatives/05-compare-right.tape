# Alternative 05 (Right pane for `k7 compare`): Sakura Light
# Render combined GIF with:
#   k7 compare header-alternatives/05-compare-left.tape header-alternatives/05-compare-right.tape -o header-alternatives/05-cyber-compare.gif

Set Shell "bash"
Set Width 560
Set Height 520
Set Padding 20
Set Margin 26
Set FontSize 16
Set Framerate 20
Set CursorBlink false
Set Theme "Catppuccin Latte"
Set Frame "macos-light"
Set Title "light / sakura"
Set Background "sakura"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 38ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms `k7_themes() { printf '  \e[36m●\e[0m Tokyo Night    \e[90mcyberpunk\e[0m\n  \e[35m●\e[0m Catppuccin     \e[90msonoma\e[0m\n  \e[32m●\e[0m Dracula+       \e[90mbig-sur\e[0m\n  \e[33m●\e[0m Nord           \e[90maurora\e[0m\n  \e[34m●\e[0m GitHub Light   \e[90mporcelain\e[0m\n'; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Light: Catppuccin Latte + sakura"
Type "k7 --version"
Sleep 180ms
Enter
Wait+Screen /k7 /
Wait /❯$/
Sleep 500ms

Type "k7_themes"
Sleep 180ms
Enter
Wait+Screen /porcelain/
Wait /❯$/
Sleep 600ms

Highlight@300ms "row 4..6"
Sleep 1.1s
Highlight@300ms reset

Type "k7 doctor"
Sleep 180ms
Enter
Wait+Screen /font:/
Wait /❯$/
Caption ""
Sleep 1.2s
