#!/bin/sh
# Packs an already built planck binary into dist/planck-<arch>.flatpak.
# Nothing is compiled, so it needs only flatpak and the runtime below (no SDK,
# no flatpak-builder):
#   flatpak install flathub org.freedesktop.Platform//25.08
# The binary must not need a newer glibc than that runtime has (2.42); the
# release workflow builds on Ubuntu 22.04.
# usage: extra/linux/flatpak.sh [binary]
set -eu

bin=${1:-target/release-lto/planck}
id=io.github.alejandroqh.planck
runtime=org.freedesktop.Platform
branch=25.08

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The runtime stands in for the SDK, which build-init only writes into the metadata.
flatpak build-init "$work/app" $id $runtime $runtime $branch
install -Dm755 "$bin" "$work/app/files/bin/planck"
install -Dm644 extra/linux/$id.desktop -t "$work/app/files/share/applications"
install -Dm644 extra/linux/$id.metainfo.xml -t "$work/app/files/share/metainfo"
install -Dm644 extra/linux/$id.svg -t "$work/app/files/share/icons/hicolor/scalable/apps"

# filesystem=host: an editor opens any file. org.freedesktop.Flatpak: the
# terminal and language servers run on the host (planck-proxy/src/flatpak.rs).
# device=all, not dri: the terminal's pty must come from the host's /dev/pts,
# or the host shell cannot name its tty ("tty: ttyname error").
# No network: Planck makes no connections of its own.
flatpak build-finish "$work/app" --command=planck \
    --share=ipc --socket=wayland --socket=fallback-x11 --device=all \
    --filesystem=host --talk-name=org.freedesktop.Flatpak
flatpak build-export "$work/repo" "$work/app"

mkdir -p dist
# runtime-repo: installing the bundle fetches the runtime from Flathub when it is missing
flatpak build-bundle "$work/repo" "dist/planck-$(uname -m).flatpak" $id \
    --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo
