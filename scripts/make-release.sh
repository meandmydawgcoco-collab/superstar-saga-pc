#!/usr/bin/env bash
# Packs the Linux release (scripts/make-release.ps1 is the one for Windows). NO game files go in.
#   scripts/make-release.sh <version>
# Makes dist/SuperstarSagaPC-v<version>-Linux-x86_64.tar.gz and dist/Play-Superstar-Saga-linux-x86_64.AppImage.
# Needs Git, Rust, a C compiler, pkg-config and the headers of ALSA and udev (libasound2-dev libudev-dev).
set -euo pipefail
version="${1:?the version, like 0.1.10}"
repo="$(cd "$(dirname "$0")/.." && pwd)"
zakuro="$repo/zakuro"
dist="$repo/dist"
[ "$(uname -s)" = Linux ] || { echo "On Windows run scripts\\make-release.ps1 instead." >&2; exit 1; }
[ "$(uname -m)" = x86_64 ] || { echo "The Linux package is for x86_64, this is $(uname -m)." >&2; exit 1; }

# the builder's own folders stay out of the program (panic messages name source files)
export RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$repo=."
"$repo/scripts/build-zakuro.sh"
binary="${CARGO_TARGET_DIR:-$zakuro/target}/release/zakuro"

work="$(mktemp -d)"
trap 'rm -rf "${work:?}"' EXIT
mkdir -p "$dist"
strip "$binary" -o "$work/zakuro"

# what goes beside the program in both packages
papers() {
    cp "$repo/README-LINUX.txt" "$1/README.txt"
    cp "$repo/LICENSE" "$1/LICENSE.txt"
    cp "$repo/zakuro-patch/LICENSE-zakuro.txt" "$repo/recomplauncher.json" "$1/"
}

name="SuperstarSagaPC-v$version-Linux-x86_64"
mkdir "$work/$name"
papers "$work/$name"
cp "$work/zakuro" "$work/$name/zakuro"
tar -czf "$dist/$name.tar.gz" -C "$work" --owner=0 --group=0 "$name"

# the libraries the program needs are the ones every desktop system has, and the sound one has to be the system's own;
# all but X11's keyboard one: a system without it (libxkbcommon-x11) closed before showing a window, so it comes along,
# with the two it needs from the same system: this libxkbcommon-x11 crashes next to a newer libxkbcommon
tool=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
runtime=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
curl -fsSL --retry 3 -o "$work/appimagetool" "$tool"
curl -fsSL --retry 3 -o "$work/runtime" "$runtime"
echo "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0  $work/appimagetool" | sha256sum -c -
echo "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $work/runtime" | sha256sum -c -
chmod +x "$work/appimagetool"
app="$work/app"
mkdir -p "$app/usr/bin" "$app/usr/lib"
papers "$app"
cp "$work/zakuro" "$app/usr/bin/zakuro"
for lib in libxkbcommon-x11.so.0 libxkbcommon.so.0 libxcb-xkb.so.1; do
    cp -L "/usr/lib/x86_64-linux-gnu/$lib" "$app/usr/lib/$lib" || { echo "$lib is missing: apt-get install libxkbcommon-x11-0" >&2; exit 1; }
done
# usr/lib is used only on a system without its own libxkbcommon-x11, and then all three together
cat > "$app/AppRun" <<'APPRUN'
#!/bin/sh
here="$(dirname "$(readlink -f "$0")")"
if ! { /sbin/ldconfig -p 2>/dev/null || ldconfig -p 2>/dev/null; } | grep -q 'libxkbcommon-x11\.so\.0 '; then
    export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}$here/usr/lib"
fi
exec "$here/usr/bin/zakuro" "$@"
APPRUN
chmod +x "$app/AppRun"
cp "$repo/packaging/superstar-saga-pc.desktop" "$app/"
cp "$zakuro/packaging/zakuro.png" "$app/superstar-saga-pc.png"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 "$work/appimagetool" --no-appstream --runtime-file "$work/runtime" "$app" "$dist/Play-Superstar-Saga-linux-x86_64.AppImage"
echo "Made dist/$name.tar.gz and dist/Play-Superstar-Saga-linux-x86_64.AppImage"
