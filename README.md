# Neuro Fuse

![Neuro Fuse title screen with a Black Ice sentry](docs/title.jpg)

A single-player first-person horror game set inside a failing neural network. Your sister Ada calls from a scanner. The thing hunting you is a copy of her fear.

**[Arch Linux x86-64](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/neuro-fuse-0.2.0-1-x86_64.pkg.tar.zst)** · [Portable Linux x86-64](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/Neuro-Fuse-v0.2.0-Linux-x86_64.tar.gz) · [Apple Silicon Mac](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/Neuro-Fuse-v0.2.0-macOS-arm64.zip)

[World tour](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/Neuro-Fuse-Worlds.mp4) · [Player guide](GUIDE.md) · [Combined development prompt](PROMPT.md) · [Release and checksums](https://github.com/bagobor/neuro-fuse/releases/tag/v0.2.0)

The game contains flashing lights and sudden sounds.

## Inside the network

| Black Ice | Deep Cache | Godhead |
| --- | --- | --- |
| ![Moonlit avenues lined with neon cherry trees](docs/black-ice.jpg) | ![A luminous jellyfish above the underwater gardens](docs/deep-cache.jpg) | ![A cathedral floats beside an eclipse](docs/godhead.jpg) |
| Follow the skyrail through the frozen city. | Shut down the pumps that keep the memories running. | Break the Overlord’s hold on Ada. |
| [![Black Ice street grid](docs/black-ice-map.jpg)](docs/black-ice-map.jpg) | [![Deep Cache canal routes](docs/deep-cache-map.jpg)](docs/deep-cache-map.jpg) | [![Godhead chapel paths](docs/godhead-map.jpg)](docs/godhead-map.jpg) |

Choose your route through 48 sites in each chapter. Cut through a market alley in Black Ice, change banks at a sluice in Deep Cache or explore the side chapels of Godhead. Scouts can intercept you on a crossing. Keep an eye on the far side of the relay when the first group falls.

Ren keeps buying two tickets for the last train. The station clock always reads 03:14. Recover six keepsakes to find out what happened to Ada and answer her final call.

![Ren on the last train](docs/night-train.jpg)

## Fight the pack

Monsters share sightings and split up to flank you. Listen for the answering call, break their line of sight and move before they regroup. Enter Neural Collapse to change gravity, open routes to higher platforms and earn double rewards.

![Two sentries close in as a Wraith attacks from the left](docs/squad.jpg)

## First run

On **Arch Linux x86-64**, download the package above. Run the following commands in the download directory.

```sh
sudo pacman -U ./neuro-fuse-0.2.0-1-x86_64.pkg.tar.zst
neuro-fuse
```

For the **portable Linux x86-64 build**, keep the extracted `bin` and `share` directories together. Launch the game with these commands.

```sh
tar -xzf Neuro-Fuse-v0.2.0-Linux-x86_64.tar.gz
./neuro-fuse-0.2.0/bin/neuro-fuse
```

Linux requires glibc 2.39 or later, a compatible graphics driver, a graphical session and the [runtime libraries](GUIDE.md#linux-x86-64). The portable archive includes the game assets and uses your system libraries.

On an **Apple Silicon Mac**, unzip the Mac release and launch **Neuro Fuse.app**. The build uses an ad hoc signature and has no Apple notarization. macOS may block it on first launch.

Select **Start Run** and follow the gold marker. Open the district map with **T** to pin a site.

| Input | Action |
| --- | --- |
| WASD, mouse | Move and look |
| Space, Shift, G | Jump, dash, grapple |
| Left click, right click, 1–3 | Fire, shatter, switch gear |
| R | Interact or collect a memory |
| Q | Hold to absorb cyan shots, tap to parry red shots. Dodge gold shots. |
| X, C | Discharge a full meter, toggle Neural Collapse |
| T, Tab, V | District map, memory archive, Neural Vault |
| F8, Esc | Toggle the outdoor HUD and weapon, pause |
| F6 on the title screen | Practice with a pack or cycle through individual creatures |
| P, Space during films | Pause or resume, skip or answer Ada when prompted |

## Build from source

The prototype uses Rust 2024 and Bevy 0.20.1. The repository includes the runtime assets. You can play without installing Blender. Both the Apple Silicon and Linux x86-64 builds use Rust 1.100.

```sh
git clone https://github.com/bagobor/neuro-fuse.git
cd neuro-fuse
cargo run --locked
```

Use `cargo test --locked` to run the tests. On macOS, `./package-mac.sh` builds an app bundle under the Cargo target directory. On Linux x86-64, `./package-linux.sh` writes the portable archive to `dist/` and creates a pacman package when `makepkg` is available.

The [guide](GUIDE.md) covers save data, encounters, replaying scenes and regenerating assets. Editable Blender scenes, audio sources and interface generators are in [art/](art/). See the third-party notices for [macOS](THIRD_PARTY_NOTICES.txt) and [Linux](packaging/linux/THIRD_PARTY_NOTICES-Linux.txt).
