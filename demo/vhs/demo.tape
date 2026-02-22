Output demo/vhs/dclang-demo6.gif

Set Theme "GruvboxDark"
Set FontFamily "JetBrains Mono"
Set FontSize 16
Set Width 1200
Set Height 720
Set Padding 24
Set TypingSpeed 60ms

# --- Build ---
Type "cargo build -p driver --release"
Enter
Sleep 2s

Type "clear"
Enter
Sleep 400ms

# --- Help ---
Type "dclang --help"
Sleep 400ms
Enter
Sleep 2s

Type "clear"
Enter
Sleep 400ms

# --- Success ---
Type "dclang --to,"
Sleep 200ms
Backspace 3
Type "time examples/fact.oat"
Sleep 300ms
Enter
Sleep 2s

Type "clear"
Enter
Sleep 400ms

# --- Error ---
#Type "DCLANG_FAKE_ERROR=1 ./target/release/dclang examples/broken.oat"
#Type "ERR_COLOR_RED=1"
#Sleep 300ms
#Enter
#Sleep 500ms
Type "ERR_COLOR_RED=1 dclang examples/broken.oat"
Sleep 300ms
Enter
Sleep 2s

Type "clear"
Enter
Sleep 400ms

# --- Verbose ---
Type "dclang -v --emit-ir --emit-asm --out-dir dclang examples/fact.oat"
Sleep 300ms
Enter
Sleep 2s
