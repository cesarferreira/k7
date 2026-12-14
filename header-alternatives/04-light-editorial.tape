# Alternative 04: Crisp Light Mode Editorial
# Shows: GitHub Light theme, macos-light frame, porcelain wallpaper,
#        real .tape file inspection with Highlight/Spotlight + Zoom + Captions + real k7 render.

Output header-alternatives/04-light-editorial.gif

Set Shell "bash"
Set Width 1100
Set Height 580
Set Padding 28
Set Margin 46
Set FontSize 18
Set Framerate 20
Set CursorBlink false
Set Theme "GitHub Light"
Set Frame "macos-light"
Set Title "demo.tape — k7"
Set Background "porcelain"
Set SmoothCursor on
Set Easing "ease-out"
Set TypingSpeed 36ms
Set Optimize on
Env CLICOLOR_FORCE "1"

Hide
Type@0ms "rm -rf /tmp/k7-alt4 && mkdir -p /tmp/k7-alt4 && cd /tmp/k7-alt4"
Enter
Type@0ms `cat <<'EOF' > demo.tape`
Enter
Type@0ms `Output demo.svg`
Enter
Type@0ms `Set Theme "GitHub Light"`
Enter
Type@0ms `Set Frame "macos-light"`
Enter
Type@0ms `Set Background "porcelain"`
Enter
Type@0ms `Type "echo 'Hello from k7!'"`
Enter
Type@0ms `Enter`
Enter
Type@0ms `Sleep 300ms`
Enter
Type@0ms `EOF`
Enter
Type@0ms `export PS1='\[\e[1;34m\]❯ \[\e[0m\]'`
Enter
Type@0ms "clear"
Enter
Wait /❯$/
Show

Sleep 350ms
Caption "Write a plain-text .tape script"
Type "cat demo.tape"
Sleep 180ms
Enter
Wait+Screen /Sleep 300ms/
Wait /❯$/
Sleep 650ms

Caption "Style with built-in themes, frames & wallpapers"
Highlight@300ms "row 3..5"
Zoom@450ms 1.24 28% 36%
Sleep 1.2s

Highlight@300ms reset
Zoom@450ms reset
Sleep 300ms

Caption "Render natively in Rust — no browser needed"
Type "k7 demo.tape"
Sleep 180ms
Enter
Wait+Screen /wrote demo.svg/
Wait /❯$/
Sleep 1.5s
Caption ""
Sleep 400ms
