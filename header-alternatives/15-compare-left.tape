# Alternative 15 (Left pane for `k7 compare`): The .tape script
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
Set Theme "Midnight"
Set Frame "macos-seamless"
Set Title "1. write demo.tape"
Set Background "midnight"
Set SmoothCursor on
Set Easing "ease-in-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt15-l && mkdir -p /tmp/k7-alt15-l && cd /tmp/k7-alt15-l"
Enter
Type@0ms `cat <<'EOF' > demo.tape`
Enter
Type@0ms `Output demo.svg`
Enter
Type@0ms `Output demo.gif`
Enter
Type@0ms `Set Theme "Catppuccin Mocha"`
Enter
Type@0ms `Set Frame "macos-seamless"`
Enter
Type@0ms `Set Background "sonoma"`
Enter
Type@0ms `Type "cargo test"`
Enter
Type@0ms `Enter`
Enter
Type@0ms `Zoom@400ms 1.4 cursor`
Enter
Type@0ms `EOF`
Enter
Type@0ms `export PS1='\[\e[1;36m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Write a simple .tape"
Type "cat demo.tape"
Sleep 180ms
Enter
Wait+Screen /Zoom@400ms/
Wait /❯$/
Sleep 800ms

Highlight@300ms "row 4..6"
Sleep 1.3s
Highlight@300ms reset
Caption ""
Sleep 1.2s
