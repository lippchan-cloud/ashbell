#!/bin/bash
# Run from a macOS host with Rust, Xcode Command Line Tools, LLVM-MinGW and makensis.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
mkdir -p dist target
cargo test --locked
cargo build --locked --release --target aarch64-apple-darwin
cargo build --locked --release --target x86_64-apple-darwin
x86_64-w64-mingw32-windres packaging/ashbell.rc -O coff -o target/ashbell.res
cargo rustc --locked --release --target x86_64-pc-windows-gnullvm --bin ashbell -- -C link-arg="$PWD/target/ashbell.res"
python3 packaging/notices.py
makensis -V2 -INPUTCHARSET UTF8 packaging/ashbell.nsi

stage=$(mktemp -d "$PWD/target/installer.XXXXXX")
app="$stage/Ashbell.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp packaging/Info.plist "$app/Contents/"
cp packaging/Ashbell.icns assets/OFL.txt docs/NOTICES.txt "$app/Contents/Resources/"
lipo -create target/{aarch64,x86_64}-apple-darwin/release/ashbell -output "$app/Contents/MacOS/ashbell"
chmod 755 "$app/Contents/MacOS/ashbell"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict --verbose=2 "$app"
lipo "$app/Contents/MacOS/ashbell" -verify_arch arm64 x86_64
pkgbuild --component "$app" --identifier game.ashbell.desktop --version 1.0.0 \
 --install-location /Applications/ --ownership recommended dist/Ashbell-1.0.0-macOS-Universal.pkg
printf '%s\n' "$stage" > target/last-stage.txt
(cd dist && shasum -a 256 Ashbell-1.0.0-*.pkg Ashbell-1.0.0-*.exe > SHA256SUMS.txt)
