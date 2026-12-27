#!/usr/bin/env bash
# What an app for Android has beside the program: its Java part, its manifest and its pictures, for
# one of our two apps. Both hold the same program and lie in android/. Android takes an app with
# another name for another app, with files of its own: so nobody's can become the other one.
#   android-app.sh <new folder>            io.github.wusel_engine, which people install themselves
#   android-app.sh <new folder> warpzone   gg.warpzone.wusel_engine, which Warpzone's launcher installs
set -euo pipefail
to=$1
mkdir -p "$to"
cp -r android/java android/res android/AndroidManifest.xml "$to/"
[ "${2:-}" = warpzone ] || exit 0
grep -rl 'io\.github\.wusel_engine' "$to/java" "$to/AndroidManifest.xml" | xargs sed -i 's/io\.github\.wusel_engine/gg.warpzone.wusel_engine/g'
# (the launcher brings the updates: this app asks for no right to install any)
sed -i '/<!-- own updates -->/,/<!-- end of own updates -->/d' "$to/AndroidManifest.xml"
if grep -n 'io.github\|INSTALL_PACKAGES\|UpdateFiles' "$to/AndroidManifest.xml"; then
  echo "the manifest for Warpzone has something of the other app" >&2
  exit 1
fi
# (it asks for the other one)
sed -i '/<queries>/,/<\/queries>/s/gg\.warpzone\.wusel_engine/io.github.wusel_engine/' "$to/AndroidManifest.xml"
