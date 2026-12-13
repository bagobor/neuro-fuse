#!/usr/bin/env bash
# Build a relocatable Linux archive, plus a pacman package when makepkg is available.
set -euo pipefail
cd "$(dirname "$0")"
[[ $(uname -sm) == 'Linux x86_64' ]] || { echo 'Run on x86-64 Linux.' >&2; exit 1; }
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
out=${DIST_DIR:-"$PWD/dist"}
mkdir -p "$out"
out=$(realpath "$out")
if [[ -n ${NEURO_FUSE_BIN:-} ]]; then
    executable=$NEURO_FUSE_BIN
else
    cargo build --locked
    executable=${CARGO_TARGET_DIR:-target}/debug/neuro-fuse
fi
export LC_ALL=C
file "$executable" | grep 'ELF 64-bit.*x86-64'
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root="$stage/neuro-fuse-$version"
install -Dm755 "$executable" "$root/bin/neuro-fuse"
strip --strip-debug "$root/bin/neuro-fuse"
install -Dm644 packaging/linux/neuro-fuse.desktop "$root/share/applications/neuro-fuse.desktop"
install -Dm644 packaging/linux/neuro-fuse.png "$root/share/icons/hicolor/256x256/apps/neuro-fuse.png"
install -Dm644 packaging/linux/THIRD_PARTY_NOTICES-Linux.txt "$root/share/licenses/neuro-fuse/THIRD_PARTY_NOTICES.txt"
mkdir -p "$root/share/neuro-fuse"
sed -e 's|(README.md)|(https://github.com/bagobor/neuro-fuse)|g' \
    -e 's|(.github/workflows/|(https://github.com/bagobor/neuro-fuse/blob/main/.github/workflows/|g' \
    GUIDE.md > "$root/share/neuro-fuse/GUIDE.md"
cp -r assets "$root/share/neuro-fuse/"
find "$root/share" -name .DS_Store -delete
find "$root" -type d -exec chmod 755 {} +
find "$root/share" -type f -exec chmod 644 {} +
tarball="Neuro-Fuse-v$version-Linux-x86_64.tar.gz"
tar --sort=name --owner=0 --group=0 --numeric-owner -C "$stage" -czf "$out/$tarball" "neuro-fuse-$version"
digest=$(sha256sum "$out/$tarball" | cut -d' ' -f1)
sed -e "s/@VERSION@/$version/g" -e "s/@SHA256@/$digest/g" packaging/linux/PKGBUILD.in >"$out/PKGBUILD"
if command -v makepkg >/dev/null && [[ ${PORTABLE_ONLY:-0} != 1 ]]; then
    (cd "$out" && PKGEXT=.pkg.tar.zst makepkg --clean --force --noconfirm)
fi
