# iPhone titanium mockup with Dynamic Island
Output public/examples/iphone.png

Set Shell "bash"
Set FontSize 14
Set Width 440
Set Height 820
Set Padding 18
Set Theme "Catppuccin Mocha"
Set Frame "minimal"
Set Device "iphone"
Set Background "sunset"
Set Title "iPhone"

Hide
Type "export PS1='\[\e[1;35m\]❯ \[\e[0m\]'; clear"
Enter
Sleep 200ms
Show

Type "k7 themes | head -n 12"
Enter
Sleep 400ms
