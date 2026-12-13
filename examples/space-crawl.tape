# A 26-second perspective loop made from one real terminal screen.
Output public/examples/space-crawl.svg
Set Engine svg
Set SpaceCrawl 26s
Set Shell bash
Set Width 1200
Set Height 676
Set FontSize 14
Set Title "RELAY 07  /  DEEP SPACE TERMINAL"

Hide
Type@0ms `PS1=''; clear; printf '\033[1;38;2;117;244;255m> INCOMING SIGNAL\033[0m\n\n`
Type@0ms `\033[1mTHE LAST UPLINK\033[0m\n\n`
Type@0ms `For thirty years the relay\nhad heard only static.\n\n`
Type@0ms `Then, at 03:17, a packet\narrived from a dead star.\n\n`
Type@0ms `\033[38;2;117;244;255m$ k7 signal.cast -o reply.svg\n[ OK ]  checksum verified\033[0m\n\n`
Type@0ms `It was a recording of us,\nsitting at this terminal,\ntyping the next command.\n\n`
Type@0ms `\033[1mTOMORROW.\033[0m\n\n`
Type@0ms `\033[38;2;117;244;255m$ k7 watch tomorrow.tape _\033[0m\n'`
Enter
Wait+Screen /TOMORROW[.]/
Sleep 200ms
Show
Sleep 150ms
