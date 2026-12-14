# Neuro Fuse · Combined development prompt

This is a reconstruction of the creative brief and the decisions made across successive playable builds. The game grew through iteration. The original requests came in stages. The prompt below combines them into a single brief you can reuse.

## Build the game

Create **Neuro Fuse**, a single-player first-person horror shooter set inside a corrupted neural network. Build the game in Rust with Bevy. Author the creatures, first-person models, scenery and animated props in Blender. Deliver a playable three-chapter campaign, editable source assets, build instructions and tested desktop packages.

Give the game its own characters, world, geometry, music and art. Use the forward pressure of *DOOM* (2016) and the way *Saros* turns danger into opportunity as design references. Make encounters change as the player moves, takes risks and damages enemies.

## Give the player a reason to explore

You play Ren. Your sister Ada calls from a scanner. The network has copied her fear, and that copy hunts you. The more you recover, the harder it becomes to accept Ren’s version of what happened at the hospital.

- Open on the last train at 03:14. Render the scene in real time. Return to the station clock when the player learns why the scan keeps repeating. Use the scenes between chapters to reveal a new fact about the scan, the family’s bargain or Ren’s responsibility. Carry the story through the final call.
- Hide two memory fragments in each chapter. Picking one up must freeze combat, preserve the encounter, and play a 30–50 second real-time scene tied to that object. Aim for 39 seconds per film. Use purposeful camera moves, lighting, animated props, dialogue, captions, music and sound design.
- Give the shell, ticket, bracelet, waiver, recorder and intercom distinct roles in the story. Establish a three-tap signal early and let the player answer it at the end.
- Support pause, skip and replay. Return the player to the same encounter with brief protection. Keep recovered objects in a persistent archive. Let the player find missed fragments after defeating the boss.
- Put journal entries and hidden recordings along optional paths. Reward curiosity without requiring every side discovery for normal progression.

## Make three places worth exploring

Aim for **10–15 minutes of exploration per chapter**. Let a player who knows the route reach the finale sooner. Give each chapter six districts, 48 connected sites, five relay challenges, six supply caches and six journal discoveries. Mix loops, detours, observation points and shortcuts. Use landmarks to help players orient themselves. Give the three districts different route structures. Use parallel city blocks, waterways that split and rejoin, and a cathedral with side chapels. Let players use these routes to flank enemies and reach objectives in different orders.

1. **Black Ice.** Build a city above the clouds. Frame a winged cybernetic Watcher against a rose moon, aurora and neon towers. Lead the player through luminous cherry trees, markets, train corridors and shrines. In the core, vary the routes to two memory keys. Let the first key determine the player’s reward for the run.
2. **Deep Cache.** Build an underwater industrial garden. Let light filter through the water above glasshouses, glowing kelp, cooling towers and mechanical sea creatures. Give the giant jellyfish Aurelia a clear silhouette. In the core, disable two pumps by holding a raised platform and breaking moving power nodes.
3. **Godhead.** Suspend a Gothic city above a red abyss. Use an eclipse, obsidian spires, ember trails, hanging bells, lantern trees and the Red Basilica. Fight the Overlord in an arena that loses sections of floor. Telegraph rising currents and give the player ways to reach high ground.

Render the world in real time. Use a distinct palette, sky, atmosphere, reflective surfaces, animated detail and soundscape for each location. Keep objectives and attack cues readable through bloom, fog and corruption effects. Give side routes their own exhibits tied to Ada’s writing. Include a map with visited sites, route selection and manual pins, plus a way to hide the weapon and HUD for scenic views.

## Keep combat moving

Give the player responsive mouse look, strafing, double jumps, dashes, grappling, jump pads, teleports, switches and environmental triggers. Let players choose how to approach a fight and slip past enemies where the objective allows it.

- Provide three distinct attacks through the **Pulse**, **Volt Loom** and **Null Star**. Give them different timing, impact feedback and tactical uses. Add a close-range Shatter burst.
- Reward aggressive play with health from close kills and a dash finisher against exposed creatures. Make finishing an enemy refresh movement and combat resources.
- Bring scouts onto the crossings and let another group defend the far end of selected approaches. Give players time to read journals. Track quiet intervals during full tours and check that retries cannot farm cleared encounters.
- Use a pacing director that responds to incoming shots, pursuit, recent damage and kills. Alternate pressure with short recovery windows. Vary encounter composition and routes between runs.
- Give every dangerous move an identifiable wind-up, sound and direction. Lock the aim before release so a well-timed dodge works. Avoid stacking several warnings at once.
- Let the player hold a shield to absorb cyan shots, time a parry to return red shots, and dodge gold shots that reduce maximum health. Spend a full charge to clear corruption and damage nearby enemies. Distinguish incoming threats by shape as well as color.

## Make monsters cooperate

Build a coordinated group of ICE sentries, airborne Wraiths and stalking Widows. Give the Overlord multiple phases. Let each creature have a recognizable silhouette, gait, attack pattern and response to injury.

- Pick a point attacker, split the other approaches and coordinate ranged pressure with a close attack. Make wounded creatures yield their position. Reassign roles when the leader dies. Reinforce the group according to the roles it has lost.
- Share the last sighting. Once the player breaks everyone’s line of sight, search the area and react to nearby sound. Require clear sight for a direct attack. Keep enemies moving through the same geometry the player sees.
- Give each creature a recognizable stance, attack and recovery. Match visible armor damage to the moving joints. Let the player use a separate combat practice mode to learn the cues.
- Freeze a stalking Widow under direct observation, then give it a readable lunge. Make the Wraith bank through turns and telegraph its shots. Let the Overlord change patterns as its shield breaks.
- Resolve damage against the animated body at impact. Account for the hit region, direction, distance, attack type, motion and prior damage. Show progressive fractures. Let damaged legs affect pursuit, injured arms weaken melee, and damaged wings impair flight.
- Make enemy arrivals and deaths cinematic. Use material changes, fragments, movement and sound that originate from the actual creature and impact.

## Let the player change the risk

Add **Neural Collapse**, a reversible transformation of the world. Fracture the floor, shift the sky and lighting, distort the music, lower gravity and change enemy silhouettes and attack patterns. Open elevated routes to hidden recordings. Give extra rewards for taking the risk and impose a short lock before switching back.

Build a persistent **Neural Vault** with six linked upgrades, three gear choices with real costs, a recording archive and optional Nightmare trials after campaign completion. Save unlocks across restarts. Make relays and the core entrance retry points during a run.

## Make sound part of play

Compose chapter-specific music that reacts to combat pressure. Keep the exploration, combat and Collapse layers synchronized. Lower the music during important warnings and dialogue.

Position calls, replies, footsteps and passing projectiles relative to the listener. Muffle sounds behind cover. Keep creature warnings distinct from impacts, reward cues and player movement. Vary repeated sounds and match footfalls to animation. Use dialogue and music that can be distributed with the game.

## Ship and verify

Run the prototype. Inspect real game frames and listen to the mix. Revise anything that feels repetitive, visually confusing or unfair. Preserve the identity of all three locations throughout the route.

- Test navigation, cover, group behavior, damage, pickups, checkpoints, the five relay interactions, the boss, the memory archive and the ending. Check movement and timing at more than one frame rate.
- Measure direct routes and full exploration tours separately. Report whether combat, cutscenes and optional discoveries were included. Distinguish automated timings from human playtests.
- Keep source, editable Blender scenes, generators and runtime assets together. Pin Rust dependencies with Cargo.lock. Run formatting, Clippy and tests. Verify the packaged game can locate its assets when launched outside the source folder.
- Publish the source on GitHub. Provide an Apple Silicon Mac build and an x86-64 Linux build with an Arch Linux package, installation instructions, screenshots, a short world tour and checksums.

## Design references from the brief

- [id Software, Embracing Push Forward](https://www.gdcvault.com/play/1024940/Embracing-Push-Forward-)
- [Michael Booth, The AI Systems of Left 4 Dead](https://cdn.cloudflare.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf)
- [Mike Stout, Enemy Attacks and Telegraphing](https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing)
- [Saros on PlayStation](https://www.playstation.com/en-us/games/saros/)
