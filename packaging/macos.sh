#!/bin/bash
# Run from a checkout on a Mac with Xcode, both Rust targets and npm ci installed.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="$PWD/target"
case "$#:${1:-}" in
  0:) out="$PWD/target/macos"; dmg=DriftDock.dmg ;;
  1:--parity) out="$PWD/target/macos-parity"; dmg=DriftDock-parity.dmg ;;
  *) echo "Usage: bash packaging/macos.sh [--parity]" >&2; exit 2 ;;
esac
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXX")
if [[ "${1:-}" == --parity ]]; then
  # The host, both release architectures and standalone FX tests share one
  # checked input. build.rs also checks the packed output for every build.
  model=crates/snowhush-depth/build.rs
  revision=$(sed -n 's/^const REVISION: .* = "\([0-9a-f]*\)";$/\1/p' "$model")
  digest=$(sed -n 's/^const PUBLISHED: .* = "\([0-9a-f]*\)";$/\1/p' "$model")
  [[ "$revision" =~ ^[0-9a-f]{40}$ && "$digest" =~ ^[0-9a-f]{64}$ ]] || exit 1
  if [[ -z "${SNOWHUSH_DEPTH_WEIGHTS:-}" ]]; then
    export SNOWHUSH_DEPTH_WEIGHTS="$work/depth_anything_v2_vits.pth"
    curl --fail --silent --show-error --location --retry 3 --proto '=https' \
      --output "$SNOWHUSH_DEPTH_WEIGHTS" \
      "https://huggingface.co/depth-anything/Depth-Anything-V2-Small/resolve/$revision/depth_anything_v2_vits.pth"
  elif [[ "$SNOWHUSH_DEPTH_WEIGHTS" != /* ]]; then
    export SNOWHUSH_DEPTH_WEIGHTS="$PWD/$SNOWHUSH_DEPTH_WEIGHTS"
  fi
  actual=$(shasum -a 256 < "$SNOWHUSH_DEPTH_WEIGHTS" | awk '{print $1}')
  [[ "$actual" == "$digest" ]] || { echo "Depth weights checksum mismatch" >&2; exit 1; }
fi

# cargo test returns success for an empty filter. Require one passing test.
verify_fixture() {
  local name=$1
  shift
  "$@" "$name" -- --ignored --nocapture | tee "$work/$name.log"
  grep -q '^test result: ok\. 1 passed; 0 failed;' "$work/$name.log"
}

for cpu in arm64 x86_64; do
  xcrun clang -arch "$cpu" -mmacosx-version-min=13.0 -fobjc-arc -fmodules -Wall \
    -Werror=unguarded-availability-new -Werror=objc-method-access -fsyntax-only apps/settings/src-tauri/macos/Host.m
done
xcrun clang -fobjc-arc -fmodules -Wall -framework AppKit \
  apps/settings/src-tauri/macos/NativeTests.m -o "$work/native-tests"
"$work/native-tests"
npm --prefix apps/settings run build:mac
node --test apps/settings/mac/settings.test.mjs
cargo test --locked -p muelle-settings -p muelle-core -p muelle-config -p driftdock-ipc
cargo test --locked --manifest-path crates/snowhush-core/Cargo.toml
cargo test --locked --manifest-path apps/fx/Cargo.toml --lib
if [[ "${1:-}" == --parity ]]; then
  cargo test --locked -p muelle-weather
  verify_fixture depth_wallpaper_end_to_end cargo test --release --locked \
    --manifest-path apps/fx/Cargo.toml --lib --features depth-ai
fi

export DRIFTDOCK_REFERENCE="$work/windows.bgra"
gzip -dc apps/fx/tests/d3d11-800x480.bgra.gz > "$DRIFTDOCK_REFERENCE"
verify_fixture atlas_coverage_against_d3d11 cargo test --locked --manifest-path apps/fx/Cargo.toml --lib

# Runtime uses the same embedded source. Also require an offline compile on a GPU-less runner.
printf '#include <metal_stdlib>\n' > "$work/probe.metal"
if ! xcrun -sdk macosx metal -c "$work/probe.metal" -o "$work/probe.air"; then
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
  verify_fixture metal_against_d3d11 cargo test --locked -p muelle-settings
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
if [[ "${1:-}" == --parity ]]; then
  # Fail on a build-machine path accidentally embedded as a library dependency.
  otool -arch all -L "$binary" | tee "$work/libraries.txt"
  if grep -Eq '^[[:space:]]+/(Users|private|opt|usr/local|Volumes)/' "$work/libraries.txt"; then
    echo "Unexpected non-system library dependency" >&2
    exit 1
  fi
fi
mkdir "$work/image"
ditto "$app" "$work/image/DriftDock.app"
cp NOTICE packaging/macos-depth.txt packaging/Depth-Anything-LICENSE-APACHE "$work/image/"
ln -s /Applications "$work/image/Applications"
hdiutil create -fs HFS+ -volname DriftDock -srcfolder "$work/image" -format UDZO "$work/$dmg"
hdiutil verify "$work/$dmg"
cp "$work/$dmg" "$out/$dmg"
(cd "$out" && shasum -a 256 "$dmg" > "$dmg.sha256" && shasum -a 256 -c "$dmg.sha256")
printf 'App: %s\nDisk image: %s\n' "$app" "$out/$dmg"
