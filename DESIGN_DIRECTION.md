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