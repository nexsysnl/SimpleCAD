#!/usr/bin/env bash
# Offline packaging of an x86-64 GNU/Linux release binary, for Freedesktop 25.08.
# Build on an ABI-compatible host (tested: Debian 13, glibc 2.41).
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -m) = x86_64 ]]
id=nl.nexsys.SimpleCAD
runtime=25.08
version=$(python3 -c 'import tomllib;print(tomllib.load(open("Cargo.toml","rb"))["package"]["version"])')
cargo build --release --offline --locked
app="${CARGO_TARGET_DIR:-target}/release/simplecad"
out="website/downloads/SimpleCAD-$version-linux-x86_64.flatpak"
[[ ! -e "$out" ]] || { echo "Refusing to replace $out" >&2; exit 1; }
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
bundle="$tmp/app"; share="$bundle/files/share"; mkdir -p "$bundle/files/bin" "$share/applications" "$share/icons/hicolor/256x256/apps"
install -m755 "$app" "$bundle/files/bin/simplecad"; strip "$bundle/files/bin/simplecad"
printf '[Application]\nname=%s\nruntime=org.freedesktop.Platform/x86_64/%s\nsdk=org.freedesktop.Sdk/x86_64/%s\n' "$id" "$runtime" "$runtime" > "$bundle/metadata"
printf '[Desktop Entry]\nType=Application\nName=SimpleCAD\nComment=Design and export printable 3D shapes\nComment[nl]=Ontwerp en exporteer 3D-vormen\nExec=simplecad\nIcon=%s\nTerminal=false\nCategories=Graphics;3DGraphics;Education;\n' "$id" > "$share/applications/$id.desktop"
cp assets/app-icon.png "$share/icons/hicolor/256x256/apps/$id.png"
# Files via XDG Desktop Portal, no home or network access. DRI for OpenGL.
flatpak build-finish --command=simplecad --share=ipc --socket=wayland --socket=fallback-x11 --device=dri "$bundle"
# Only needed when using extracted distro tools in a temporary build environment.
validator=(); if [[ ${VALIDATE_LOCAL_ARTWORK:-sandbox} = host ]]; then validator=(--disable-sandbox); fi
flatpak build-export "${validator[@]}" --arch=x86_64 "$tmp/repo" "$bundle" stable
flatpak build-bundle --arch=x86_64 --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$tmp/repo" "$tmp/app.flatpak" "$id" stable
mkdir -p website/downloads; cp "$tmp/app.flatpak" "$out"
sha256sum "$out"
