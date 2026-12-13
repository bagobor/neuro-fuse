#!/usr/bin/env bash
# Run inside a disposable x86_64 Arch container with the packages mounted in /dist.
set -euo pipefail
[[ -e /etc/arch-release && $(uname -m) == x86_64 && -f /.dockerenv ]]
export LC_ALL=C
pacman -Syu --noconfirm --needed base-devel desktop-file-utils xorg-server-xvfb vulkan-swrast mesa
useradd --create-home builder
install -d -o builder -g builder -m 755 /home/builder/pkg
install -d -o builder -g builder -m 700 /home/builder/runtime
cp /dist/PKGBUILD /dist/*.tar.gz /home/builder/pkg/
cd /home/builder/pkg
runuser -u builder -- env HOME=/home/builder PKGEXT=.pkg.tar.zst makepkg --clean --nodeps --noconfirm
pacman -U --noconfirm ./neuro-fuse-*-x86_64.pkg.tar.zst
pacman -Qkk neuro-fuse | tee /tmp/verified.txt
grep -q "0 altered files" /tmp/verified.txt
desktop-file-validate /usr/share/applications/neuro-fuse.desktop
test -s /usr/share/icons/hicolor/256x256/apps/neuro-fuse.png
test -s /usr/share/neuro-fuse/assets/network.wesl
test -s /usr/share/neuro-fuse/GUIDE.md
file /usr/bin/neuro-fuse | grep 'ELF 64-bit.*x86-64'
ldd /usr/bin/neuro-fuse | tee /tmp/linked.txt
if grep -F 'not found' /tmp/linked.txt; then exit 1; fi
cd /home/builder
Xvfb :92 -screen 0 1280x720x24 -nolisten tcp -noreset >/tmp/xvfb.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
for attempt in {1..80}; do [[ -S /tmp/.X11-unix/X92 ]] && break; sleep 0.1; done
echo 'pcm.!default { type null }' > /home/builder/.asoundrc
smoke() {
    local label=$1 exe=$2
    mkdir -p "/home/builder/$label"
    chown builder:builder "/home/builder/$label"
    (
        cd "/home/builder/$label"
        runuser -u builder -- env HOME=/home/builder XDG_RUNTIME_DIR=/home/builder/runtime DISPLAY=:92 \
            WGPU_BACKEND=vulkan LIBGL_ALWAYS_SOFTWARE=1 timeout 300 "$exe" --capture --smoke >game.log 2>&1 || { tail -60 game.log; exit 1; }
        tail -14 game.log
        if grep -E 'ERROR|panicked at|[Ff]ailed to load asset' game.log; then exit 1; fi
        test -s title.png
        cp title.png "/dist/$label.png"
    )
}
smoke installed /usr/bin/neuro-fuse
cp pkg/*.pkg.tar.zst /dist/
pacman -R --noconfirm neuro-fuse
test ! -e /usr/bin/neuro-fuse
runuser -u builder -- tar -xzf /dist/*.tar.gz
portable=(/home/builder/neuro-fuse-*/bin/neuro-fuse)
smoke portable "${portable[0]}"
