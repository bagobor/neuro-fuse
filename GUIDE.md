# Neuro Fuse player and developer guide

[Return to the project](README.md) · [Download a build](https://github.com/bagobor/neuro-fuse/releases/latest)

You play Ren. Your sister Ada calls from a scanner where a copy of her fear has taken control of the network. Find her in **Black Ice**, shut down the reactor in **Deep Cache**, and break the Overlord’s hold on **Godhead**.

## Start a run

Launch **Neuro Fuse.app** on an Apple Silicon Mac, or run `neuro-fuse` on [Linux](#linux-x86-64). Press **Enter** or click **Start Run**. The game uses flashing lights and sudden sounds. Press **M** to mute it. Use **[** and **]** to change just the gameplay music, leaving dialogue and attack cues at their usual volume.

### Linux x86-64

Download the [Arch package](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/neuro-fuse-0.2.0-1-x86_64.pkg.tar.zst) or the [portable archive](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/Neuro-Fuse-v0.2.0-Linux-x86_64.tar.gz). In the same directory, save [SHA256SUMS-linux.txt](https://github.com/bagobor/neuro-fuse/releases/download/v0.2.0/SHA256SUMS-linux.txt). Check the downloaded file before installing it.

```sh
sha256sum --check --ignore-missing SHA256SUMS-linux.txt
```

For Arch Linux, install the local package with `sudo pacman -U ./neuro-fuse-0.2.0-1-x86_64.pkg.tar.zst`. Launch **Neuro Fuse** from the Games menu or type `neuro-fuse`. Uninstall with `sudo pacman -R neuro-fuse`.

To play without installing the package, extract the portable archive with `tar -xzf Neuro-Fuse-v0.2.0-Linux-x86_64.tar.gz` and run `./neuro-fuse-0.2.0/bin/neuro-fuse`. Keep both directories together.

Use a 64-bit Linux system with glibc 2.39 or later, X11 or Wayland, ALSA, udev, a Vulkan loader and a Vulkan driver for your GPU. The portable build links to system libraries. If your distribution uses different package names, check `ldd ./neuro-fuse-0.2.0/bin/neuro-fuse` for missing libraries. On Arch, the package installs the runtime libraries. Choose the Vulkan driver for your hardware. For audio, your sound server may need `pipewire-alsa` or `pulseaudio-alsa`.

The game stores unlocks in `~/.local/share/neuro-fuse/` on Linux. Both Linux downloads use the same directory.

### Combat Lab

Press **F6** on the title screen to fight a hunting pack. Press it again to cycle through ICE, Wraith, Widow and the Overlord, then return to the pack. **F7** toggles slow motion at 32% speed. **Esc** returns to the title. The exercise resets after you win or die. The lab never spends or awards Bits, and leaves your campaign and memories alone.

| Monster | Watch for | Response |
| --- | --- | --- |
| ICE | Crossed forearms deflect frontal Pulse hits to the torso and arms. | Fire under the guard or use Volt to break it. |
| ICE | Two rails mark a shoulder charge. Their color changes when the direction locks. | Step off the line or interrupt the rush with a leg hit. A missed charge leaves the sentry open. |
| ICE or Overlord | A low arc spreads across the floor. | Jump as the sweep reaches you. |
| Wraith | The wings fold in, then the body rolls through a five-shot spiral. | Keep moving sideways. Watch for the dive after the volley. |
| Widow | The creature waits behind cover or freezes when watched. | Keep it in sight. If it commits to a leap, move across the marked lane. |
| Overlord | The hands lift above its head and a circle closes around the landing point. | Leave the circle, then jump the expanding shockwave. |

Repeated dodges to one side give the group a pattern to anticipate. Watch the lane lock, then change direction. A wounded leader can fall back while a healthier monster takes its place.

### Explore each chapter

Every night, Ren buys two tickets for the last train. One belongs to Ada, the sister the lab told him had died. The station clock always reads 03:14. Listen for her knocks and watch what happens to the ticket as Ren remembers the scan.

Each chapter opens with a 36-second scene rendered live. Press **P** to pause or resume. Switching apps also pauses playback. **Space** skips to the district. During the final call, wait for Ada to tap the glass, then answer with **Space**, **Enter** or a click. **Esc** skips the call.

You arrive in the district outside the chapter’s core. Follow gold markers to restore five relays, then use **R** at the green portal. The original mission and its combat encounters await you on the other side. Finish any detours before you enter.

| Chapter | Route | Full tour | Enemies encountered |
| --- | --- | --- | --- |
| Black Ice | Cut between parallel market streets or stay under the skyrail. | 10:06–10:39 | 106–114 |
| Deep Cache | Follow the canals around the reservoirs. Cross at a sluice to change banks. | 10:47–11:14 | 106–118 |
| Godhead | Leave the nave for side chapels and return through the cloisters. | 10:35–11:07 | 114–124 |

These ranges come from nine automated tours per chapter at 60 Hz. The test player visited all 48 sites, collected twelve rewards and completed the five relay challenges. Another 27 runs followed the objective markers and reached the gate in 7:17–8:39. Both sets included combat and excluded films and the core fight. The test player aimed with high accuracy, so your time may differ.

Scouts can meet you on a crossing. If a group blocks the approach to a relay, watch the far side for reinforcements. The game eases off after heavy damage and holds back new patrols for eight seconds when you read a journal. You can change routes during a fight. The gate requires the five relays, regardless of your kill count.

**T** opens the map and pauses combat. Click a destination to pin it, or cycle landmarks with Left and Right, then press Enter. Up and Down cycle all sites. Backspace clears the pin and returns to the next objective. Press **T** or **Esc** to close the map. In the field, the distance marker shows the next turn or target. The map shows the distance along the highlighted route. On a bridge it checks both exits.

Follow the violet signs at the forks. Each chapter has six supply caches and six of Ada’s journal entries. Walk through a green supply crystal to recover health and charge. Press **R** at a violet crystal to read Ada’s message. Highlight a recovered journal on the map to read it again. The floating exhibits above the crystals illustrate the messages.

| Relay | Action |
| --- | --- |
| Terminal | Move close and press **R**. |
| Circuit | Step on each of the three gold plates, in any order. |
| Tower | Aim up at the gold crystal, grapple with **G**, then press **R** on the platform. |
| Locks | Shoot all three suspended gold locks. |
| Ring | Stand inside the gold ring for five seconds. You can leave and return without losing progress. |

Each restored relay becomes a retry point. You keep the relays and side rewards from this attempt if you die. Once you enter the core, Retry restarts at the core. Starting a new run or quitting resets the district map. The Vault upgrades and six memory fragments persist.

Use **F8** outdoors to hide the weapon and HUD for a clear view. Press it again to restore them. Combat continues while the HUD is hidden.

### Neural Collapse

Press **C** in any chapter. The city fractures, gravity drops, and enemies grow new plates and spines. Ranged enemies add extra shots to their volleys. Kills, parries and mission objectives pay double Bits. You have to wait eight seconds before you can switch back.

In the core, look up for the **gold Echo**. Aim at the crystal or a lit bracket on a platform, then press **G** or the middle mouse button. Jump or dash to break away in midair. The highest two platforms only exist during Collapse. Each chapter has a hidden recording from Ada at the top. Reaching the crystal pauses combat, plays a short message and awards five Bits. Press **V**, then **3**, to hear the recordings again. These three recordings are optional. The six story fragments still lead to the full ending.

| Incoming shot | Response |
| --- | --- |
| Cyan sphere with one ring | Hold **Q** to absorb it and build charge. Release Q between volleys to recharge the shield. |
| Red sphere with two rings | Tap **Q** just before impact to return the shot. Holding Q too early misses the parry. |
| Gold diamond | Dodge. Blight cuts your maximum health and turns part of your health bar gold. |

Press **X** at full charge to clear Blight and release a pulse that damages nearby enemies and clears hostile shots within 12 metres. A purge restores your health limit. Pick up a green cross or close in for a kill to recover lost health.

### Neural Vault

Press **V** from the title screen or in a fight. Combat freezes while you browse. You also visit the Vault between chapters. Use **1–4** to choose a page, **WASD** or the arrow keys to select an item and **Enter** to confirm. You can click any item to select and activate it. **Space** starts or resumes play. Press **Z** at the title or results Vault to cycle through unlocked chapters.

You start with three Bits, enough for one top-row upgrade. Each purchase unlocks the upgrade beneath it. Vitality leads to a third jump, Shield to a longer parry window, and Capacitor to a second chance after a lethal hit. Reboot works once per chapter attempt.

Choose gear before you enter Collapse. **Blood Price** trades 1 HP per shot for 35% more damage. **Afterimage** shortens the dash cooldown to one second and drains the shield faster. **Feedback** gives 25% charge per kill and increases the Blight penalty from 10 to 18 HP.

Finish Godhead to unlock **Nightmare**. Set trials from the title or results Vault before starting a run. Pursuit makes enemies more aggressive, Drought halves healing, and Permanence locks you in Collapse. Each trial adds another 100% of the base Bit award.

On macOS, the game saves Bits, upgrades, gear, Echoes, chapter access and trials in `~/Library/Application Support/Neuro Fuse/vault.v1`. The six keepsakes have their own save file.

### Memory fragments

Look for two keepsakes in each chapter. Look near Site 08 and the third journal in each chapter. Missed keepsakes also appear in the core. Violet rings and crystal icons distinguish them from the gold mission keys. Move close and press **R** to recover one. Combat pauses for a **39-second real-time flashback**. When the scene ends, you return to the same place with a short grace period. Press **P** to pause or resume the scene. Press **Space** or **Esc** to skip it. If you switch apps, the scene pauses until you come back.

Open **Memories** from the menu or press **Tab**. Select a fragment with the mouse, arrow keys or number keys **1–6**. Missing fragments show a location clue. Press **Enter** or click **Play Film** to replay the selected memory. The film returns you to the archive. Hold **Q** or **E** to turn a keepsake, then press **Esc** to return to the game.

After the boss fight, you can search the empty arena for anything you missed. Press **Enter** to call Ada. If you finish early, choose **Find the Rest** on the results screen to return. Recover all six to unlock the full ending. Listen for the signal from the first memory.

The game saves the six unlocks in `~/Library/Application Support/Neuro Fuse/fragments.v1` on macOS. You keep them through retries, new runs and restarts. Each unlock occupies one bit. Capture mode uses a separate in-memory archive.

### Black Ice

Follow the gold markers into the side corridors. A new run can change the path through the turbine, chapel and cryogenic galleries. Look for arrows at each fork. A second passage can loop back around the divider. A retry keeps the same layout. Start in the west cryopod ward to earn **Siphon** for seven extra health per kill. Start in the east archive to earn **Overclock** for faster fire and dash recovery. You keep the first upgrade for the rest of your run.

Find a floating gold memory key in each room and press **R**. Each key restores up to 25 health and opens a violet shortcut back to the city. Once you have both, head for the green exit. You can slip past the remaining enemies. A new run can change both key locations.

### Deep Cache

Step on the cyan pad in front of the gold platform. Hold the platform for a total of six seconds to shut off the first pump. If you fall, you keep your progress. Shoot the three moving gold cores to disable the second pump. Jump the red sweep or dash through it, then reach the green exit.

### Godhead

Fight the Overlord from the start. Watch for projectile fans, jump the low rings and dash out of the marked blast zones. Each time the Overlord raises a shield, follow the beam to the gold anchor and shatter it. Use the opening to attack. Watch for floor panels that flash before they drop. Grapple to a high platform before the red current rises. Falling costs up to 8 HP and triggers a rescue grapple. Expect a chase after the second shield falls.

Retry in the core restores your core entry score and first-key gift. You keep the Bits and upgrades you earned. Quitting ends the run. Starting from an unlocked chapter in the title Vault resets the score and first-key gift.

| Input | Action |
| --- | --- |
| WASD and mouse | Move and look. Arrow keys also turn the camera. |
| Space | Jump. Tap again in the air for a second jump. |
| C | Enter or leave Neural Collapse after the eight-second lock. |
| Q | Hold to absorb cyan shots or tap to return red ones. |
| X | Discharge a full meter to clear Blight and damage nearby enemies. |
| G or middle mouse | Grapple to the platform you are aiming at. |
| V | Open or leave the Neural Vault. |
| Shift | Dash. Pass through a green-marked enemy to finish it. |
| 1 | Pulse fires in rapid bursts while you hold the trigger. |
| 2 | Volt Loom chains an arc to nearby enemies. |
| 3 | Null Star pulls enemies toward the impact. |
| Left click or J | Fire the selected device. |
| Right click, E or K | Shatter scatters a close-range burst. |
| R | Recover a violet fragment or activate a gold memory key. |
| T | Open or close the outdoor map. Click a site to pin it. |
| F8 | Show or hide the weapon and HUD outdoors. |
| Tab | Open or close the memory archive. |
| Enter in the archive | Replay an unlocked film. |
| P during a film | Pause or resume the film. |
| Space or Esc during a flashback | Skip and return to play or to the archive. |
| Escape | Pause, resume or leave a menu. |
| Space, Enter or click during a scene | Skip a film or answer the final call when prompted. |
| F or F11 | Toggle fullscreen. |
| [ and ] | Lower and raise music volume for this session. |
| Minus and plus | Adjust mouse sensitivity. |

## Read the fight

**Listen for the reply.** One monster calls as the group forms. A second answers from a different position. Listen in stereo to locate the other approach. ICE pushes through the middle while its partners split to the sides. Wraiths fire from an angle, giving a Widow or another ICE a chance to close in. Holding the shield can draw a close attack.

**Break their sightline.** One spotter can share your position with the rest of the group. Get behind cover from all of them and they search around your last known position. Firing nearby gives you away. Stagger the lead monster to force a change of positions. If it dies, listen for a short alarm from a survivor.

**Use the gap after a hit.** The squad waits before starting another attack after it lands a melee hit. A shot or leap that has already started can still reach you. Watch for the next warning before committing to a dash.

**Look for green chevrons.** When a regular enemy drops to 40% health, dash through it to recover up to 30 health, recharge Shatter and refresh your dash. For other close kills within five metres you recover up to 12 health. Green crosses give another 15. The resource rewards draw on [id Software’s GDC session overview](https://www.gdcvault.com/play/1024940/Embracing-Push-Forward-).

**Read the wind-up.** Look at a stalking Widow to freeze it. Sidestep when its orange lane locks. A Wraith draws light into its eye before firing. The Overlord spreads its arms for a low volley. Each attack has its own sound and a timing bar. The design pairs warnings with specific moves, following [Mike Stout’s guide to attack cues](https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing).

**Choose where to hit.** Head and pupil hits deal extra damage. A core hit can interrupt an attack. Damage to arms weakens melee, leg hits slow pursuit and wing hits impair flight. Repeated hits exploit cracks in the same plate.

**Listen for a lull.** The first two chapters use [Michael Booth’s pacing model, slides 78–82](https://cdn.cloudflare.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf#page=78) to vary reinforcement timing. The game tracks incoming fire, pursuit, recent damage and nearby kills. After a peak, reinforcements pause while you finish the fight. Once pressure drops you have five to eight seconds to recover, or until you travel 18 metres. The boss follows its own phases.

## Animation and music

The contact shapes follow the same procedural joints you see. The new armor and rotating optics use the original joint pivots. Rebuild the attachments with `art/carapace.py` after exporting the base creatures. Run `art/hunt_audio.py` with Blender’s Python to regenerate the nine warning and contact cues.

Heavy steps track ICE and the Overlord. Widows click as their feet land, while a passing Wraith makes a sweeping sound. Each attack has a distinct warning. The music dips during calls and warnings. Cover muffles distant effects, and sounds behind you lose some of their high frequencies. Impacts on a head, the core and outer plates sound different.

Watch the Widow’s legs as it crouches, leaps and lands. The Wraith banks through turns, then pulls its wings back before firing. The Overlord has four moving arms. During a charge you can see it spread its claws before the low volley.

The game uses the same moving joints for the rendered models and the hit zones. The hit zones follow the parts with approximate ellipsoids. Small armor details and individual fingers do not have their own collision surfaces.

Each level uses a pair of 48-second tracks. A third layer of industrial distortion follows the same playback clock during Collapse. As pressure builds, the percussion and heavier riffs come in on the next eighth note. The mix drops during warning cues and fades out during flashbacks. Run the Blender script `art/combat_score.py` to regenerate the three pairs, exploration theme and impact cue.

## Build and test

The development setup used Rust 1.100, Bevy 0.20.1 and Blender 5.2. The project includes the exported models, interface and audio. You only need Rust and the native build tools to build the game from this folder.

```sh
cargo run --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

On macOS, run `./package-mac.sh` to create a local app in the Cargo target folder. The script uses Swift for the app icon and applies an ad hoc signature. It uses the optimized development profile.

On Arch Linux, install Rust and the build tools with `sudo pacman -S --needed base-devel rust pkgconf alsa-lib systemd-libs libx11 libxcursor libxi libxrandr libxkbcommon-x11 wayland vulkan-icd-loader`. If you manage Rust through rustup, use your existing toolchain instead of the `rust` package.

Run `./package-linux.sh` as a normal user. It stages the executable, assets, application icon, desktop entry and notices, then writes a portable archive and a checksummed PKGBUILD to `dist/`. On Arch, it invokes `makepkg`. Set `PORTABLE_ONLY=1` to skip that step. The two manual GitHub workflows separate the [native build](.github/workflows/linux-x86_64.yml) from [Arch installation and rendering checks](.github/workflows/package-linux.yml). Use the successful build run ID as the second workflow’s input.

Run the binary with `--capture` from an empty directory to save a muted sequence of graphics checks. The checks stage combat and menu states for inspection. When running a standalone Cargo binary outside the repository, set `CARGO_MANIFEST_DIR` to the repository root so it can find `assets/`. App bundles include their own assets. Use `--capture --smoke` for a single title-screen check. Use `--capture --worlds` to check 48 views of the districts, maps, relay sites and live opening patrols. Use `--capture --collapse-only` for the Vault, gallery routes, corrupted enemies, and changing arena. The Rust tests exercise campaign progress, movement, combat and the interactive routes.

Run the game with `--capture --cinema` in an empty folder to inspect 84 shots from the campaign. Use `--capture --reel=1` to export the opening at 24 fps. Reels 1–3 cover the three chapters. Reels 4–6 cover the incomplete ending, Ada’s call up to the prompt and the final scene. Each reel has a matching stereo track in `assets/audio/reel_1.wav` through `reel_6.wav`. The game plays the player’s taps separately.

To inspect the flashbacks, run the binary with `--capture --reels` in an empty folder. You get twelve images per film at selected story beats. Use `--capture --film=3` to export *Behind Glass* at 24 fps as 936 PNGs. Select any film with a number from 1 to 6. The corresponding soundtracks run from `assets/audio/film0.wav` through `film5.wav` in the same order.

## Project files

| File | Contents |
| --- | --- |
| `src/main.rs` | Input, checkpoints, app setup and graphics checks |
| `src/atlas.rs`, `src/journey.rs`, `src/sim/field.rs` | Connected routes, collision, relays, patrols and core entry |
| `src/arena/field.rs`, `horizon.rs`, `pavilions.rs`, `landmarks.rs`, `exhibits.rs` | District scenery, bridge interiors and Ada’s exhibits |
| `src/ui/chart.rs`, `src/ui/field.rs` | World map, route selection and navigation |
| `src/sim.rs`, `src/sim/` | Combat, missions, enemy tactics, body movement and hit testing |
| `src/vault.rs`, `src/ui/vault_ui.rs` | Upgrades, gear, Echo recordings, save data and menu controls |
| `src/collapse.rs`, `src/sim/neural.rs` | Changing scenery, mutations, counters and corruption |
| `src/sim/traversal.rs`, `src/arena/traversal.rs` | Grapple routes, platform collisions and boss hazards |
| `src/sim/squad.rs`, `src/sim/tactics.rs`, `src/sim/widow.rs` | Shared sightings, formation changes, attack order and pursuit |
| `src/sfx.rs`, `src/sfx/mixer.rs` | Directional sound cues, contact timing and stereo playback |
| `src/music.rs` | Synchronized music playback, chapter transitions and pressure response |
| `src/map.rs`, `src/arena.rs`, `src/arena/` | Collision, traversal, landmarks and exploration |
| `src/cinema.rs`, `src/cinema/` | Camera paths, sets, character movement, dialogue and capture |
| `src/ui.rs`, `src/ui/archive.rs` | Subtitles, controls, HUD and memory gallery |
| `src/story.rs`, `src/story/scene.rs` | Collection, save data, gallery and closing scene |
| `src/story/film.rs`, `src/story/film/` | Playback, camera paths, lighting, props and animation |
| `art/flashbacks.tsv`, `art/voice_lengths.txt` | Dialogue, start times and recorded speech lengths in seconds |
| `src/view.rs`, `src/view/`, `assets/*.wesl` | Models, animation, sound triggers, material effects and shaders |
| `art/` | Editable Blender scenes and asset generators |

To rebuild the film sets and Ren, run `art/nighttrain.py`, `art/pendulum.py` and `art/conductor.py` in Blender. Run the train script again with `-- --sign-only` for the other destination. Run `python3 art/ada_actor.py` to separate Ada’s mouth and eyebrows from the original scanner model.

The campaign uses 36 lines in `art/lines.wav` rendered with CMU Flite voices SLT and RMS. `art/screenplay.tsv` pairs each line with its speaker, start time and sample range. The game uses the voice levels to move each character’s mouth. Run `blender -b --factory-startup -P art/reel_score.py` to mix the six tracks. Run `swift art/screenplay.swift` on macOS to regenerate the subtitles and chapter titles. Rebuild the game after changing the script or dialogue.

To rebuild the new scenery, run `art/vistas.py` and `art/flora.py` in Blender. `art/landscape_audio.py` generates the three environmental loops and discovery cues. Run `swift art/chart.swift` and `swift art/field.swift` on macOS to regenerate the two outdoor interface atlases.

To rebuild a model, run its generator from the project folder, for example `blender -b --factory-startup -P art/echo.py`. The generator replaces its Blender source and exported GLBs. Keep a copy of hand edits before running it. The character scripts share mesh helpers in `ice.py`. The first-person models share parts from `driver.py`.

### Dialogue, music and effects

Blender’s bundled Python and NumPy process the audio. The dialogue source reel in `art/dialogue.wav` contains 50 original lines rendered with [CMU Flite](https://github.com/festvox/flite/tree/6c9f20dc915b17f5619340069889db0aa007fcdc), using SLT for Ada and RMS for Ren. The tab-separated index in `art/dialogue.tsv` lists the speaker, starting sample, sample count and text. The reel uses 24 kHz mono PCM16. Flite is only a production credit. Rebuilding from the included reel uses Blender.

To rebuild the dialogue, flashbacks and Collapse layer, run these commands from the project root. The flashback generator updates `art/voice_lengths.txt` for the captions. Recompile after changing it.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/ada.py
blender -b --factory-startup --python-exit-code 1 -P art/memories.py
blender -b --factory-startup --python-exit-code 1 -P art/flash_audio.py
blender -b --factory-startup --python-exit-code 1 -P art/collapse_audio.py
```

Run `art/pack_audio.py` and `art/impact_audio.py` in Blender to regenerate the creature and combat sounds. The Vault model and enemy attachments come from `art/sanctum.py` and `art/mutations.py`. Generate the four base enemies first so the attachments use the correct joint pivots. Use `swift art/interface.swift` and `swift art/vault.swift` on macOS to regenerate the main interface and Vault atlases. Recompile after editing the frame lists.
