set -euo pipefail

command -v vhs >/dev/null 2>&1 || {
  echo "vhs not found. Install with: brew install charmbracelet/tap/vhs"
  exit 1
}

cargo build -p driver --release
mkdir -p target/demo-bin
cp target/release/dclang target/demo-bin/dclang

export PATH="$PWD/target/demo-bin:$PATH"

mkdir -p examples
printf "int main() { return 0; }\n" > examples/fact.oat
printf "int main() { return true; }\n" > examples/broken.oat

cd demo/vhs
vhs demo.tape
