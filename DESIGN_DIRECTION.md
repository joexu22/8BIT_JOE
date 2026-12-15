# 8-Bit Joe: Design Direction

Working notes, not a hard-and-fast specification. The ideas and references can change.

## Core direction

A simple, classic adventure about Joe walking through and exploring a town. Keep the scope small: FTL and early Final Fantasy are references for simplicity and scale, not feature checklists.

The Rust version is the main version. Build incrementally on the current town prototype; preserve the original Python project as a reference.

## Current focus: the overworld

Develop a readable, explorable town with movement and collisions first. The current Rust slice is an exterior prototype and a foundation for future systems. The dense monster grid is not needed in this town slice; keep the existing assets available.

Frank's Adventure is a reference for town traversal and exploration, not a requirement to reproduce its content.

## Version boundary

The Python version is an old, dated version. Leave it untouched; develop the Rust version as the main game.

## Later possibilities

A Golden Sun-like inventory and turn-based combat are part of the broader concept, but not the immediate focus.

A roguelike structure is worth considering: a larger pool of powers, a limited selection in each run, and combinations that change how a run plays, inspired by Balatro. FTL is another reference for compact choices and encounters. This is tentative; what resets or persists between runs is undecided.

Chrono Ark, Nowhere Prophet, Chronicon and Griftlands are also references, not commitments to specific mechanics or lore.

## Visuals and constraints

Keep the existing simple, blocky graphics. Old Final Fantasy is a town reference, not a reason to replace the current style.

One playful art idea is to use a text-only model such as DeepSeek that cannot see the result. No new art is implied by this note.

Keep the game and its requirements modest, in the spirit of an old Game Boy. It does not have to run on actual Game Boy hardware.

## Open questions

How should town interactions and progression work? Should the game use runs at all, and if so, what resets or persists? How and when should inventory and combat fit in? Keep answers small and experimental rather than expanding scope by default.

## Exploration notes

These are working notes from discussion, not a feature checklist or settled specification. Keep scope small and the overworld first.

### World and puzzles

Link's Awakening: crossing a screen edge could transition to another part of town or the world. This remains an idea, not an implementation request.

Donkey Kong '94: the user noticed mini-puzzles within maps. Key-to-door goals, varied movement and rising challenges are part of the reference; whether its gameplay transfers to Joe is uncertain.

Golden Sun: Psynergy acts on objects in the world as well as in combat. A possible Joe direction is reusable item powers that change routes or reveal secrets. Moving a crate to open a path is only an example.

### Items and choices

Tetris prompted an inventory idea: arrange differently shaped items in a backpack. This is spatial inventory management, not necessarily Tetris gameplay. A grid, line clears and a timer are not decisions.

Balatro: a limited selection of special items could have powers or synergies affected by placement and adjacent items, creating replayability in arrangements. Exact rules, run structure and what resets remain open.

Pokemon: the analogy is to Joe's items, not monster collection. The user wants each item to be iconic in itself, potentially merchandisable, and suggests items could level up. Types were also mentioned; their role, level triggers, effects and persistence are undecided.

Slice & Dice: constrained choices can make a turn a mini-puzzle. The user is unsure whether its gameplay fits Joe; no dice system is adopted.

### Other directions

Joe needs iconic music; no genre or composition has been chosen. The story discussion raised a goal, an opposing antagonist and a payoff or prize, but their specifics remain open.

### Eternal Ring backdrop (working ideas)

Joe's world can draw on the Eternal Ring: a closed ring with a habitable arc that travels slowly around it, and dangerous fog at both its leading and trailing edges. People follow the safe zone, eventually returning to places their ancestors left generations before. Migration is a backdrop, not a real-time countdown in the prototype.

Towns are built to be lived in and eventually left. Wagons, packed belongings and old road markers hint at a pilgrimage that never quite ends. Some families keep records of the route; others make a fresh home at each stop. Joe could be a traveler passing through the current town rather than its permanent resident.

Each return finds remnants of older settlements beneath the present one. Beasts and corrupted spirits occupy abandoned ruins, while tunnels offer dangerous routes between places. What the ring is, why the safe zone moves, and the exact cosmology can remain mysteries.

One possible local thread: Joe fishes up the existing pearl, whose road mark points toward a buried passage. Neighbors' stories might explain the mark and give him a reason to explore beyond town. This is an optional hook, not a settled plot or new mechanic.

The Eternal Ring and the pilgrimage feeling of The Way suggest themes of discovery, impermanence and what people carry with them. The existing small town remains the development prototype, not a fixed story opening. One opening idea: Joe starts in a wagon rather than in his own house, with Pillars of Eternity and Skyrim as references for the type of start.
