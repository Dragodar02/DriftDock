#!/bin/bash
# Run from a checkout on a Mac with Xcode, both Rust targets and npm ci installed.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="$PWD/target"
mkdir -p target/macos
out="$PWD/target/macos"
work=$(mktemp -d "$out/build.XXXXXX")
for cpu in arm64 x86_64; do
  xcrun clang -arch "$cpu" -mmacosx-version-min=13.0 -fobjc-arc -fmodules -Wall \
    -fsyntax-only apps/settings/src-tauri/macos/Host.m
done
xcrun clang -fobjc-arc -fmodules -Wall -framework AppKit \
  apps/settings/src-tauri/macos/NativeTests.m -o "$work/native-tests"
"$work/native-tests"
npm --prefix apps/settings run build:mac
node --test apps/settings/mac/settings.test.mjs
cargo test --locked -p muelle-settings -p muelle-core -p muelle-config -p driftdock-ipc
cargo test --locked --manifest-path crates/snowhush-core/Cargo.toml
cargo test --locked --manifest-path apps/fx/Cargo.toml --lib

export DRIFTDOCK_REFERENCE="$work/windows.bgra"
gzip -dc apps/fx/tests/d3d11-800x480.bgra.gz > "$DRIFTDOCK_REFERENCE"
cargo test --locked --manifest-path apps/fx/Cargo.toml --lib atlas_coverage_against_d3d11 -- --ignored --nocapture

# Runtime uses the same embedded source. Also require an offline compile on a GPU-less runner.
if ! xcrun -sdk macosx metal -v >/dev/null 2>&1; then
  if [[ "${GITHUB_ACTIONS:-}" == true ]]; then
    xcodebuild -downloadComponent MetalToolchain
  else
    echo "Install the Metal Toolchain in Xcode Settings > Components." >&2
    exit 1
  fi
fi
xcrun -sdk macosx metal -c apps/fx/src/season.metal -o "$work/season.air"
gpu=$(xcrun swift -e 'import Metal; print(MTLCreateSystemDefaultDevice() == nil ? "absent" : "available")')
if [[ "$gpu" == available ]]; then
  export DRIFTDOCK_EFFECTS="$work/effects.rgba"
  gzip -dc apps/fx/tests/d3d11-effects.rgba.gz > "$DRIFTDOCK_EFFECTS"
  cargo test --locked -p muelle-settings metal_against_d3d11 -- --ignored --nocapture
elif [[ "$gpu" == absent ]]; then
  echo "::warning::No Metal device. Skipped D3D11 pixel comparison. Repeat on a physical Mac."
else
  echo "Unexpected Metal probe result: $gpu" >&2
  exit 1
fi

# Bundle with Tauri. Use hdiutil directly so DMG creation never needs Finder automation.
(cd apps/settings && npm run tauri -- build --ci --target universal-apple-darwin --bundles app -- --locked)
app="$CARGO_TARGET_DIR/universal-apple-darwin/release/bundle/macos/DriftDock.app"
plist="$app/Contents/Info.plist"
plutil -lint "$plist"
exe=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$plist")
binary="$app/Contents/MacOS/$exe"
lipo "$binary" -verify_arch arm64 x86_64
lipo "$binary" -archs
mkdir "$work/image"
ditto "$app" "$work/image/DriftDock.app"
cp NOTICE packaging/macos-depth.txt packaging/Depth-Anything-LICENSE-APACHE "$work/image/"
ln -s /Applications "$work/image/Applications"
hdiutil create -fs HFS+ -volname DriftDock -srcfolder "$work/image" -format UDZO "$work/DriftDock.dmg"
hdiutil verify "$work/DriftDock.dmg"
cp "$work/DriftDock.dmg" "$out/DriftDock.dmg"
(cd "$out" && shasum -a 256 DriftDock.dmg > DriftDock.dmg.sha256)
printf 'App: %s\nDisk image: %s\n' "$app" "$out/DriftDock.dmg"
