# TitleCard, OutroCard, coding ligatures, and color emoji
Output public/examples/title-cards.gif

Set Shell "bash"
Set FontSize 16
Set Width 880
Set Height 460
Set Padding 24
Set Framerate 24
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sunset"
Set Title "k7 — cards, ligatures & emoji"
Set Ligatures on
Set Optimize on
Set TypingSpeed 40ms
Env CLICOLOR_FORCE "1"

Hide
Type "export PS1='\[\e[1;33m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

TitleCard@1.5s "k7 v0.4" "Title cards, ligatures & color emoji"

Type "printf '  fn render(x: i32) -> bool { x != 0 && x >= 1 }\n  match ok => 🚀 build passed! ✨  🔥 100%% ✅\n'"
Enter
Sleep 1.8s

OutroCard@1.5s "k7" "cargo install k7"
