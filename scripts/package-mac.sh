#!/bin/sh
# Build Mochi.app, the zip used by the updater, a drag-to-Applications DMG, and SHA-256 sums.
# SIGN_IDENTITY="Developer ID Application: …" signs for distribution. NOTARY_PROFILE names a
# `notarytool store-credentials` profile. A stable Developer ID is required for releases.
set -eu
cd "$(dirname "$0")/.."
[ "$(uname -m)" = arm64 ] || { echo "Build on an Apple Silicon Mac" >&2; exit 1; }

case "${SIGN_IDENTITY:-}" in
    "Developer ID Application: "*) ;;
    *) echo "Set SIGN_IDENTITY to the same Developer ID Application certificate used for prior releases." >&2; exit 1 ;;
esac
cargo build --locked --release -p opentalk-app --bin opentalk
release="${CARGO_TARGET_DIR:-target}/release"
version=$("$release/opentalk" --version | cut -d' ' -f2)
stage="$release/macos"
app="$stage/Mochi.app"
rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage/icon.iconset"
cp "$release/opentalk" "$app/Contents/MacOS/opentalk"

for size in 16 32 128 256 512; do
    sips -z $size $size assets/logo.png --out "$stage/icon.iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) assets/logo.png --out "$stage/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$stage/icon.iconset" -o "$app/Contents/Resources/opentalk.icns"

sed "s/@VERSION@/$version/g" scripts/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

# The hardened runtime is required for notarization. The entitlements allow the microphone and
# the voice libraries, which are downloaded after installation.
codesign --force --timestamp --options runtime --entitlements scripts/entitlements.plist --sign "$SIGN_IDENTITY" "$app"
codesign --verify --strict -R='identifier "com.opentalk.app" and anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists' "$app"
codesign --verify --strict "$app"

zip="$release/Opentalk-macOS-arm64.zip"
dmg="$release/Mochi-macOS-arm64.dmg"
sums="$release/SHA256SUMS-macOS.txt"
rm -f "$zip" "$dmg" "$sums"
if [ -n "${NOTARY_PROFILE:-}" ]; then
    ditto -c -k --keepParent "$app" "$stage/notarize.zip"
    xcrun notarytool submit "$stage/notarize.zip" --keychain-profile "$NOTARY_PROFILE" --wait
    xcrun stapler staple "$app"
    spctl --assess --type exec --verbose=2 "$app"
fi
# Installed updaters extract this exact directory name. Finder uses the Mochi display name.
ditto "$app" "$stage/Opentalk.app"
ditto -c -k --keepParent "$stage/Opentalk.app" "$zip"
mkdir "$stage/dmg"
ditto "$app" "$stage/dmg/Mochi.app"
ln -s /Applications "$stage/dmg/Applications"
hdiutil create -quiet -volname "Mochi" -srcfolder "$stage/dmg" -format UDZO "$dmg"
if [ -n "${SIGN_IDENTITY:-}" ]; then
    codesign --force --timestamp --sign "$SIGN_IDENTITY" "$dmg"
fi
if [ -n "${NOTARY_PROFILE:-}" ]; then
    xcrun notarytool submit "$dmg" --keychain-profile "$NOTARY_PROFILE" --wait
    xcrun stapler staple "$dmg"
fi
(cd "$release" && shasum -a 256 "Opentalk-macOS-arm64.zip" "Mochi-macOS-arm64.dmg" > "SHA256SUMS-macOS.txt")
cat "$sums"
