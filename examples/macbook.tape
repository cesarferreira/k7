# MacBook device frame — static PNG showcase.
Output public/examples/macbook.png

Set Shell "bash"
Set FontSize 15
Set Width 900
Set Height 560
Set Padding 22
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Device "macbook"
Set Background "aurora"
Set BorderRadius 10

Hide
Type `export PS1='\[\e[1;35m\]❯ \[\e[0m\]'`
Enter
Type `k7_about() { printf '\n  \e[1;36mk7\e[0m  \e[90mv0.1.0\e[0m\n\n  \e[32m●\e[0m 16 built-in themes + auto terminal detection\n  \e[35m●\e[0m macOS / Windows / GNOME / Linux / custom TOML frames\n  \e[33m●\e[0m MacBook device bezel & 8 gradient backgrounds\n  \e[36m●\e[0m Interactive Kitty Graphics --preview playback\n\n'; }`
Enter
Type "clear && k7_about"
Enter
Sleep 300ms
Show
Sleep 200ms
