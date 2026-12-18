# Record the README hero promo GIF with: k7 examples/demo.tape (or `make header`).
Output public/demo.gif
Require awk
Require tput

Set Width 960
Set Height 520
Set Margin 26
Set Padding 18
Set FontSize 18
Set Framerate 15
Set CursorBlink false
Set Theme "Catppuccin Mocha"
Set Frame "macos-seamless"
Set Title "k7 — demo.tape"
Set Background "sonoma"
Set WindowOpacity 0.88
Set BackdropBlur 16
Set Device "macbook"
Set Backdrop "#0d0b16"
Set Easing "ease-in-out"
Set TypingSpeed 32ms
Set HumanTyping on
Set SmoothCursor on
Set Ligatures on
Set Keystrokes on
Set KeystrokesPosition "bottom-right"
Set CaptionPosition "bottom"
Set CaptionSize 16
Set Optimize on

Hide
Type@0ms `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type@0ms `show_tape() { printf '\e[38;2;203;166;247mOutput\e[0m \e[38;2;166;227;161mdemo.gif\e[0m\n\e[38;2;203;166;247mSet\e[0m \e[38;2;137;180;250mTheme\e[0m \e[38;2;249;226;175m"Catppuccin Mocha"\e[0m\n\e[38;2;203;166;247mSet\e[0m \e[38;2;137;180;250mDevice\e[0m \e[38;2;249;226;175m"macbook"\e[0m\n\e[38;2;203;166;247mSet\e[0m \e[38;2;137;180;250mWindowOpacity\e[0m \e[38;2;250;179;135m0.88\e[0m\n\e[38;2;203;166;247mSet\e[0m \e[38;2;137;180;250mBackdropBlur\e[0m \e[38;2;250;179;135m16\e[0m\n\n\e[38;2;243;139;168mType\e[0m \e[38;2;249;226;175m"k7 demo.tape"\e[0m\n\e[38;2;148;226;213mZoom@400ms\e[0m \e[38;2;250;179;135m1.4\e[0m cursor\n\e[38;2;148;226;213mTilt@500ms\e[0m \e[38;2;250;179;135m-10 8\e[0m\n'; }`
Enter
Type@0ms `render_demo() { printf '\e[1;38;2;203;166;247m◆ k7\e[0m \e[38;2;148;226;213mv0.6.0\e[0m  \e[38;2;147;153;178mnative Rust, zero FFmpeg\e[0m\n\e[38;2;88;91;112m──────────────────────────────────────\e[0m\n'; sleep 0.18; printf '\e[38;2;166;227;161m✓\e[0m \e[1m240 frames\e[0m (12.0s) \e[38;2;148;226;213m->\e[0m 0.4s\n'; sleep 0.16; printf '\e[38;2;166;227;161m✓\e[0m \e[1mdemo.svg\e[0m   \e[38;2;249;226;175m38 KB\e[0m  \e[38;2;147;153;178mpure-vector SVG\e[0m\n'; sleep 0.16; printf '\e[38;2;166;227;161m✓\e[0m \e[1mdemo.gif\e[0m  \e[38;2;249;226;175m410 KB\e[0m  \e[38;2;147;153;178moptimized GIF\e[0m\n'; sleep 0.16; printf '\e[38;2;137;180;250m●\e[0m 358 themes / 4 devices / Web Studio\n'; }`
Enter
Type@0ms `cat() { show_tape; }; k7() { render_demo; }`
Enter
Type@0ms "clear"
Enter
Wait /❯$/

# Act 1: Open on the full MacBook with the spinning pixel-art cassette.
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /cargo install k7/
Show
Sleep 450ms
Zoom@900ms 1.22 center
Sleep 1.5s

# Act 2: Show a real 8-line .tape script with spotlight + camera zoom.
Hide
Ctrl+D
Wait /❯$/
Ctrl+L
Show
Zoom@550ms reset
Sleep 250ms

Caption "Script once in a .tape file"
Type "cat demo.tape"
Sleep 120ms
Enter
Wait+Screen /Tilt@500ms/
Wait /❯$/
Sleep 300ms

Caption "Row spotlight & smooth camera zoom"
Highlight@300ms "row 2..5"
Zoom@500ms 1.28 32% 43%
Sleep 1.1s

Highlight@300ms "row 7..9"
Zoom@500ms 1.28 32% 65%
Sleep 1.0s

Highlight@300ms reset
Zoom@500ms reset
Sleep 350ms

# Act 3: Render + 3D perspective tilt + live PTY window resize.
Caption "Native Rust speed · 3D tilt · live PTY resize"
Ctrl+L
Sleep 200ms
Type "k7 demo.tape"
Sleep 120ms
Enter
Wait+Screen /Web Studio/
Wait /❯$/
Sleep 400ms

Tilt@550ms -10 8
Sleep 700ms

Resize@550ms 540 285
Sleep 1.0s

Resize@500ms reset
Tilt@500ms 0 0
Sleep 650ms

# Act 4: Return to the spinning cassette for a seamless loop.
Caption ""
Hide
Type@0ms "sh examples/cassette.sh"
Enter
Wait+Screen /cargo install k7/
Show
Sleep 350ms
