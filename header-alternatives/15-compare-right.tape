# Alternative 15 (Right pane for `k7 compare`): Running k7 live
# Render combined GIF with:
#   k7 compare header-alternatives/15-compare-left.tape header-alternatives/15-compare-right.tape -o header-alternatives/15-split-workflows.gif

Set Shell "bash"
Set Width 560
Set Height 520
Set Padding 20
Set Margin 26
Set FontSize 15
Set Framerate 20
Set CursorBlink false
Set Theme "Gruvbox Dark"
Set Frame "macos"
Set Title "2. render with k7"
Set Background "ventura"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt15-r && mkdir -p /tmp/k7-alt15-r && cd /tmp/k7-alt15-r"
Enter
Type@0ms `cat <<'EOF' > demo.tape`
Enter
Type@0ms `Output demo.svg`
Enter
Type@0ms `Set Theme "Catppuccin Mocha"`
Enter
Type@0ms `Set Frame "macos-seamless"`
Enter
Type@0ms `Set Background "sonoma"`
Enter
Type@0ms `Type "echo 'all tests passed!'"`
Enter
Type@0ms `Enter`
Enter
Type@0ms `Sleep 300ms`
Enter
Type@0ms `EOF`
Enter
Type@0ms `export PS1='\[\e[1;33m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Render SVG, GIF & video"
Type "k7 validate demo.tape"
Sleep 180ms
Enter
Wait+Screen /ok demo\.tape/
Wait /❯$/
Sleep 450ms

Type "k7 demo.tape"
Sleep 180ms
Enter
Wait+Screen /wrote demo\.svg/
Wait /❯$/
Sleep 600ms

Highlight@300ms "row 6..6"
Sleep 1.1s
Highlight@300ms reset
Caption ""
Sleep 600ms
