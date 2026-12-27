#!/usr/bin/env bash
# Download libwarpzone (the Warpzone platform's C library, loaded at run time
# for seamless game switching) of the release that warpzone/Cargo.toml pins,
# for one target, into target/libwarpzone/; with a folder also into that one, where a package is
# being put together: the library, its licence and the notices of what is in it.
#   fetch-libwarpzone.sh x86_64-linux-gnu | x86_64-windows-gnu [folder]
# (crates/wusel-setup knows the four names: they go along when the program is installed or removed)
set -euo pipefail
target=$1 package=${2:-}
tag=$(sed -n 's/^warpzone-core = .*tag = "\(v[^"]*\)".*/\1/p' warpzone/Cargo.toml)
ver=${tag#v}
name="libwarpzone-$ver-$target"
dest=target/libwarpzone
rm -rf "$dest" && mkdir -p "$dest"
base="https://github.com/warpzone-gg/warpzone/releases/download/$tag"
case $target in
  *-windows-gnu)
    curl -fsSL -o "$dest/$name.zip" "$base/$name.zip"
    # no unzip in the Windows runner's Git Bash; Python is everywhere
    py=$(command -v python3 || command -v python)
    "$py" -m zipfile -e "$dest/$name.zip" "$dest" ;;
  *)
    curl -fsSL -o "$dest/$name.tar.gz" "$base/$name.tar.gz"
    tar -xzf "$dest/$name.tar.gz" -C "$dest" ;;
esac
src="$dest/$name"
[ -d "$src" ] || src="$dest"
for f in libwarpzone.so warpzone.dll; do
  [ -f "$src/lib/$f" ] && cp "$src/lib/$f" "$dest/"
done
mkdir -p "$dest/licenses"
cp "$src"/LICENSE* "$src"/THIRD-PARTY-NOTICES.html "$dest/licenses/"
ls -la "$dest"
if [ -n "$package" ]; then
  mkdir -p "$package"
  case $target in *-windows-gnu) cp "$dest/warpzone.dll" "$package/" ;; *) cp "$dest/libwarpzone.so" "$package/" ;; esac
  cp "$dest/licenses/LICENSE" "$package/LICENSE-libwarpzone"
  cp "$dest/licenses/THIRD-PARTY-NOTICES.html" "$package/NOTICE-libwarpzone.html"
fi
