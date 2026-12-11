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

Type "printf 'k7 mobile\n\n  ● SSH connected\n  ● CPU   12%%\n  ● RAM   1.4 GB\n  ● Disk  42%%\n'"
Enter
Sleep 400ms
