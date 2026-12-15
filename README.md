# 8-Bit Joe

The current project is the Rust town prototype, built with macroquad. The earlier Python version is outdated and preserved on the local `legacy-python` branch.

## Run

With Rust and Cargo installed (Rust 1.85 or newer for the 2024 edition), run from the repository root:

```sh
cargo run
```

To run the tests:

```sh
cargo test
```

## Wagon stop (playtest, not canon)

With dependencies cached, use `cargo run --offline --locked`. Joe starts within earshot of the driver. Use **arrows** to walk and **E** at a landmark or exit. **Y** accepts the search; **N** leaves it to the wagon crew. The decision and trial karma (+1 / -1) last until you quit. Restart to try the other branch.

- Follow the prints left, take the west road and inspect the blue cloth. Go up, then left to the hatch.
- **B** opens/closes the pack. **Tab** switches items; arrows slide the selected shape. Make Hook and Line share an edge (from the starting layout, move Hook right twice). Press **E** to lift the hatch and **E** again to descend. Neither item is spent.
- Inspect the central stone, then help the traveler on the left. The rescue returns you to the wagon. You can also backtrack via the stairs and east road.
- Either choice leaves town, Pine Trail and fishing available. Use **E** at the pond with the linked pack. In town **C** starts the separate combat trial; **T** returns. **Q/Esc** quits.

`src/main.rs` runs the game loop, Joe, collision, town and pond. `backpack.rs` owns the live layout; `combat.rs` snapshots it for a trial. `world.rs` keeps the town and shared story in memory and routes movement, prompts and travel. `world/wagon.rs` adds the stop to town; `world/trail.rs` and `world/passage.rs` own their own geometry, drawing and interactions. The story, karma and Joe's reasons for helping are experiments, not settled lore.

The project's design direction is in [DESIGN_DIRECTION.md](DESIGN_DIRECTION.md). For the old Python project, see `legacy-python/README.md` on the `legacy-python` branch.
