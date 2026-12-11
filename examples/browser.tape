# Browser window mockup — great for web CLIs, dev servers, and docs
Output public/examples/browser.png

Set Shell "bash"
Set FontSize 16
Set Width 960
Set Height 560
Set Padding 24
Set Theme "Tokyo Night"
Set Frame "minimal"
Set Device "browser"
Set Background "ocean"
Set Title "localhost:3000 — dev server"
Set Watermark "k7.dev"
Set WatermarkOpacity 0.55

Hide
Type "export PS1='\[\e[1;36m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Type "printf '  VITE v6.1.0  ready in 142 ms\n\n  ➜  Local:   http://localhost:3000/\n  ➜  Network: http://192.168.1.42:3000/\n  ➜  press h + enter to show help\n'"
Enter
Sleep 400ms
