#!/bin/bash
# Use a separate staging copy so repackaging cannot modify an installed game.
set -euo pipefail
source_app=${1:?expected path to Ashbell.app}
output=${2:?expected output .pkg path}
work=$(mktemp -d "${TMPDIR:-/tmp}/ashbell-pkg.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/root/Ashbell.app"
pkg="$work/Ashbell.pkg"
mkdir -p "$work/root"
ditto "$source_app" "$app"
lipo "$app/Contents/MacOS/ashbell" -verify_arch arm64 x86_64
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
test "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" = game.ashbell.desktop

case "${ASHBELL_SIGNING:-local}" in
  local)
    echo "Local test build only. No Developer ID signature or notarization." >&2
    codesign --force --sign - --timestamp=none "$app"
    ;;
  developer-id)
    : "${ASHBELL_APP_IDENTITY:?Developer ID Application identity required}"
    : "${ASHBELL_INSTALLER_IDENTITY:?Developer ID Installer identity required}"
    : "${ASHBELL_NOTARY_PROFILE:?notarytool keychain profile required}"
    codesign --force --options runtime --timestamp --sign "$ASHBELL_APP_IDENTITY" "$app"
    ;;
  *) echo "Invalid ASHBELL_SIGNING mode" >&2; exit 2 ;;
esac
codesign --verify --deep --strict --verbose=2 "$app"

# Prevent Installer from following another copy in a build folder or on a backup drive.
components="$work/components.plist"
pkgbuild --analyze --root "$work/root" "$components"
test "$(plutil -extract 0.RootRelativeBundlePath raw "$components")" = Ashbell.app
plutil -replace 0.BundleIsRelocatable -bool false "$components"
pkgbuild --root "$work/root" --component-plist "$components" \
  --identifier game.ashbell.desktop --version "$version" --install-location /Applications \
  --ownership recommended "$pkg"
if [[ ${ASHBELL_SIGNING:-local} == developer-id ]]; then
  productsign --sign "$ASHBELL_INSTALLER_IDENTITY" --timestamp "$pkg" "$work/signed.pkg"
  pkg="$work/signed.pkg"
  pkgutil --check-signature "$pkg"
  xcrun notarytool submit "$pkg" --keychain-profile "$ASHBELL_NOTARY_PROFILE" --wait
  xcrun stapler staple "$pkg"
  xcrun stapler validate "$pkg"
  spctl --assess --type install --verbose=2 "$pkg"
fi
mv "$pkg" "$output"
