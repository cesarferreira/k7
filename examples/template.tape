# demo.tape — record with: vhs-rs demo.tape
# Reference: vhs-rs settings | vhs-rs frames | vhs-rs backgrounds | vhs-rs themes

Output demo.gif

Set Width 1200
Set Height 640
Set FontSize 22
Set Theme "Midnight"
Set Frame "macos"
Set Title "demo"
Set Background "sonoma"

# Setup you don't want on camera
Hide
Type "cd /tmp && clear"
Enter
Show

Type "echo 'Hello from vhs-rs!'"
Sleep 300ms
Enter
Sleep 1.5s
