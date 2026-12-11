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
Set Easing "ease-in-out"
Set Transition 550ms
Set CaptionSize 16

Hide
Type "clear"
Enter
Wait
Show

# 1. Subtle 3D perspective tilt + caption
Caption "3D perspective tilt & captions"
Type "k7 frames"
Sleep 200ms
Enter
Wait
Tilt@600ms 4 -7
Sleep 1.3s
Tilt@550ms 0 0
Sleep 600ms

# 2. Smooth zoom onto output
Caption "Smooth animated zoom"
Type "k7 backgrounds"
Sleep 200ms
Enter
Wait
Zoom@550ms 1.45 35% 55%
Sleep 1.4s
Zoom@550ms reset
Sleep 650ms

# 3. Live window resize with SIGWINCH
Caption "Live window resize (SIGWINCH)"
Type "clear"
Enter
Wait
Resize@550ms 620 350
Sleep 650ms
Type `echo "resized: $(tput cols)x$(tput lines)"`
Sleep 200ms
Enter
Wait
Sleep 1.2s
Resize@550ms reset
Sleep 650ms

# 4. Hero finale + clean loop reset
Caption "Zoom, 3D tilt, resize & captions — all in .tape"
Tilt@600ms 4 -6
Sleep 1.8s
Tilt@550ms 0 0
Caption ""
Sleep 650ms
