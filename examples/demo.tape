# The README demo. Record with: k7 examples/demo.tape
Output public/demo.gif

Set Width 960
Set Height 540
Set FontSize 15
Set Framerate 20
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Title "k7"
Set Background "sonoma"
Set TypingSpeed 35ms
Set Easing "ease-in-out"
Set Transition 550ms
Set CaptionSize 16

Env GIT_PAGER cat

Hide
Type "clear"
Enter
Wait
Show

# 1. Colorful git log + subtle 3D perspective tilt
Caption "3D perspective tilt & captions"
Type "git log -n 5 --oneline --graph --decorate --color=always"
Sleep 200ms
Enter
Wait
Tilt@600ms 4 -7
Sleep 1.3s
Tilt@550ms 0 0
Sleep 600ms

# 2. Colorful diffstat + smooth zoom
Caption "Smooth animated zoom"
Type "clear"
Enter
Wait
Type "git diff --stat --color=always HEAD~3..HEAD"
Sleep 200ms
Enter
Wait
Zoom@550ms 1.45 25% 45%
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
Type `printf '\e[1;36m●\e[0m resized to \e[1;32m%sx%s\e[0m\n' $(tput cols) $(tput lines)`
Sleep 200ms
Enter
Wait
Sleep 1.2s
Resize@550ms reset
Sleep 650ms

# 4. Color spectrum + hero finale + clean loop reset
Caption "Truecolor, zoom, 3D tilt & resize — all in .tape"
Type `for c in 196 202 208 214 220 190 118 48 51 39 27 93 165 201; do printf "\e[48;5;${c}m   \e[0m"; done; echo`
Sleep 150ms
Enter
Wait
Tilt@600ms 4 -6
Sleep 1.8s
Tilt@550ms 0 0
Caption ""
Sleep 650ms
