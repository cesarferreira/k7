# demo.tape — record with: k7 demo.tape
# Reference: k7 settings | k7 frames | k7 backgrounds | k7 themes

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

Type "echo 'Hello from k7!'"
Sleep 300ms
Enter
Sleep 1.5s
