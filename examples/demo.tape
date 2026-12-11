# The README demo. Record with: k7 examples/demo.tape
Output public/demo.gif

Set Width 960
Set Height 540
Set FontSize 15
Set Framerate 20
Set Theme "Midnight"
Set Frame "macos"
Set Title "k7"
Set Background "sonoma"
Set TypingSpeed 40ms
Set Easing "ease-out"
Set Transition 450ms
Set CaptionSize 16

Hide
Type "clear"
Enter
Wait
Show

# 1. 3D perspective tilt + caption
Caption "3D perspective tilt & captions"
Tilt@500ms 5 -9
Sleep 350ms
Type "k7 frames"
Sleep 250ms
Enter
Wait
Sleep 1.2s

# 2. Smooth zoom tracking the cursor
Caption "Zoom smoothly onto the cursor"
Tilt@400ms 0 0
Zoom@450ms 1.55 cursor
Sleep 300ms
Type "k7 backgrounds"
Sleep 250ms
Enter
Wait
Sleep 1.2s
Zoom@450ms reset
Sleep 350ms

# 3. Live window resize with SIGWINCH
Caption "Live window resize (SIGWINCH)"
Type "clear"
Enter
Wait
Resize@450ms 620 350
Sleep 500ms
Type `echo "resized: $(tput cols)x$(tput lines)"`
Sleep 200ms
Enter
Wait
Sleep 1.2s

# 4. Finale: full window + 3D hero shot
Caption "Zoom, 3D tilt, resize & captions — all in .tape"
Resize@450ms reset
Tilt@500ms 7 -11
Sleep 2s
