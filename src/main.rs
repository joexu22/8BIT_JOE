//! Eight-Bit Joe — playable town and wagon mystery prototype (Rust/Macroquad).
//!
//! A compact explorable town: paths, buildings, and props drawn with simple
//! colored placeholder geometry, with arrow-key Joe movement using the
//! existing sprites and solid collision against town obstacles and bounds.
//!
//! No town monsters are spawned. Existing sprite assets are left untouched;
//! the original swarm/fireball helpers are kept below only as inert code.

mod backpack;
mod combat;
mod world;

use backpack::Backpack;
use combat::CombatEncounter;
use macroquad::prelude::*;
use world::World;

// ---------------------------------------------------------------------------
// World / screen settings
// ---------------------------------------------------------------------------

const SCREEN_WIDTH: i32 = 1200;
const SCREEN_HEIGHT: i32 = 800;

const WORLD_W: f32 = SCREEN_WIDTH as f32;
const WORLD_H: f32 = SCREEN_HEIGHT as f32;

const BG_COLOR: Color = Color::new(
    0.83,
    0.90,
    0.78,
    1.0,
);

// Movement speed, per frame (fixed step, matching the slice's readability).
const JOE_SPEED: f32 = 2.5;

// Existing fireball tuning (kept but no longer spawned by default).
#[allow(dead_code)]
const FIREBALL_SPEED_FACTOR: f32 = 1.0;
#[allow(dead_code)]
const FIREBALL_WIDTH: f32 = 15.0;
#[allow(dead_code)]
const FIREBALL_HEIGHT: f32 = 3.0;
#[allow(dead_code)]
const FIREBALL_COLOR: Color = Color::new(60.0 / 255.0, 60.0 / 255.0, 60.0 / 255.0, 1.0);
#[allow(dead_code)]
const FIREBALLS_ALLOWED: usize = 3;

// Town palette.
const PATH_COLOR: Color = Color::new(0.78, 0.68, 0.48, 1.0);
const PATH_EDGE: Color = Color::new(0.68, 0.57, 0.38, 1.0);
const ROOF_COLOR: Color = Color::new(0.62, 0.22, 0.20, 1.0);
const ROOF_DARK: Color = Color::new(0.47, 0.15, 0.14, 1.0);
const WALL_COLOR: Color = Color::new(0.90, 0.82, 0.66, 1.0);
const WALL_SHADE: Color = Color::new(0.80, 0.71, 0.55, 1.0);
const DOOR_COLOR: Color = Color::new(0.34, 0.22, 0.13, 1.0);
const WINDOW_COLOR: Color = Color::new(0.30, 0.45, 0.62, 1.0);
const TREE_COLOR: Color = Color::new(0.16, 0.48, 0.24, 1.0);
const TREE_DARK: Color = Color::new(0.11, 0.34, 0.17, 1.0);
const TRUNK_COLOR: Color = Color::new(0.42, 0.28, 0.16, 1.0);
const STONE_COLOR: Color = Color::new(0.55, 0.55, 0.55, 1.0);
const STONE_DARK: Color = Color::new(0.42, 0.42, 0.42, 1.0);
const WATER_COLOR: Color = Color::new(0.22, 0.52, 0.72, 1.0);
const WATER_LIGHT: Color = Color::new(0.33, 0.63, 0.82, 1.0);

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    fn center(&self) -> Vec2 {
        vec2(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    fn move_center_to(&mut self, point: Vec2) {
        self.x = point.x - self.w / 2.0;
        self.y = point.y - self.h / 2.0;
    }

    fn right(&self) -> f32 {
        self.x + self.w
    }

    fn bottom(&self) -> f32 {
        self.y + self.h
    }

    fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }
}

// ---------------------------------------------------------------------------
// Asset loading
// ---------------------------------------------------------------------------

struct JoeAssets {
    back_left: Texture2D,
    back_right: Texture2D,
    front_left: Texture2D,
    front_right: Texture2D,
}

impl JoeAssets {
    fn load() -> Self {
        let sprite = |bytes: &[u8]| {
            let texture = Texture2D::from_file_with_format(bytes, None);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        Self {
            back_left: sprite(include_bytes!("../assets/character/8BitJoe_BackLeft.png")),
            back_right: sprite(include_bytes!("../assets/character/8BitJoe_BackRight.png")),
            front_left: sprite(include_bytes!("../assets/character/8BitJoe_FrontLeft.png")),
            front_right: sprite(include_bytes!("../assets/character/8BitJoe_FrontRight.png")),
        }
    }
}

// ---------------------------------------------------------------------------
// Facing / input
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum JoeFacing {
    BackLeft,
    BackRight,
    FrontLeft,
    FrontRight,
}

#[derive(Clone, Copy, Debug, Default)]
struct Controls {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Controls {
    #[cfg(test)]
    fn from_keys(keys: &[KeyCode]) -> Self {
        Self {
            up: keys.contains(&KeyCode::Up),
            down: keys.contains(&KeyCode::Down),
            left: keys.contains(&KeyCode::Left),
            right: keys.contains(&KeyCode::Right),
        }
    }
}

// ---------------------------------------------------------------------------
// CharacterJoe
// ---------------------------------------------------------------------------

struct CharacterJoe {
    // Original unscaled bounds for movement, collision and interactions.
    rect: Rect,
    facing: JoeFacing,
    assets: JoeAssets,
}

impl CharacterJoe {
    fn new(assets: JoeAssets, spawn: Vec2) -> Self {
        let width = assets.front_right.width();
        let height = assets.front_right.height();
        Self {
            rect: Rect::new(
                spawn.x - width / 2.0,
                spawn.y - height / 2.0,
                width,
                height,
            ),
            facing: JoeFacing::FrontRight,
            assets,
        }
    }

    fn update_facing(&mut self, controls: Controls) {
        if controls.up {
            self.facing = match self.facing {
                JoeFacing::FrontLeft => JoeFacing::BackLeft,
                JoeFacing::FrontRight => JoeFacing::BackRight,
                other => other,
            };
        }
        if controls.down {
            self.facing = match self.facing {
                JoeFacing::BackLeft => JoeFacing::FrontLeft,
                JoeFacing::BackRight => JoeFacing::FrontRight,
                other => other,
            };
        }
        if controls.left {
            self.facing = match self.facing {
                JoeFacing::BackRight => JoeFacing::BackLeft,
                JoeFacing::FrontRight => JoeFacing::FrontLeft,
                other => other,
            };
        }
        if controls.right {
            self.facing = match self.facing {
                JoeFacing::BackLeft => JoeFacing::BackRight,
                JoeFacing::FrontLeft => JoeFacing::FrontRight,
                other => other,
            };
        }
    }

    fn blit(&self) {
        let tex = match self.facing {
            JoeFacing::BackLeft => &self.assets.back_left,
            JoeFacing::BackRight => &self.assets.back_right,
            JoeFacing::FrontLeft => &self.assets.front_left,
            JoeFacing::FrontRight => &self.assets.front_right,
        };

        // Scale only the artwork, anchored at Joe's feet.
        let size = vec2(self.rect.w, self.rect.h) * 1.4;
        draw_texture_ex(
            tex,
            (self.rect.center().x - size.x / 2.0).clamp(0.0, WORLD_W - size.x),
            (self.rect.bottom() - size.y).max(0.0),
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
    }
}

// ---------------------------------------------------------------------------
// Collision
// ---------------------------------------------------------------------------

fn inside_world(rect: &Rect) -> bool {
    rect.x >= 0.0 && rect.y >= 0.0 && rect.right() <= WORLD_W && rect.bottom() <= WORLD_H
}

fn collides(rect: &Rect, obstacles: &[Rect]) -> bool {
    obstacles.iter().any(|o| rect.overlaps(o))
}

fn can_stand(rect: &Rect, obstacles: &[Rect]) -> bool {
    inside_world(rect) && !collides(rect, obstacles)
}

/// Moves Joe by the controls' axis input against solid obstacles and world
/// bounds. Both axes are resolved independently so sliding along walls works.
fn move_joe(rect: &mut Rect, controls: Controls, obstacles: &[Rect]) -> (f32, f32) {
    let dx = (controls.right as i32 - controls.left as i32) as f32 * JOE_SPEED;
    let dy = (controls.down as i32 - controls.up as i32) as f32 * JOE_SPEED;

    if dx != 0.0 {
        let mut candidate = *rect;
        candidate.x += dx;
        if can_stand(&candidate, obstacles) {
            rect.x = candidate.x;
        }
    }

    if dy != 0.0 {
        let mut candidate = *rect;
        candidate.y += dy;
        if can_stand(&candidate, obstacles) {
            rect.y = candidate.y;
        }
    }

    (dx, dy)
}

// ---------------------------------------------------------------------------
// Town world
// ---------------------------------------------------------------------------

struct Building {
    body: Rect,
    roof: Rect,
    wall_color: Color,
    door: Rect,
    windows: Vec<Rect>,
}

struct Prop {
    rect: Rect,
    kind: PropKind,
}

#[derive(Clone, Copy)]
enum PropKind {
    Tree,
    Stone,
    Sign,
    Fence,
}

struct Town {
    /// Walkable dirt paths, drawn underneath everything.
    paths: Vec<Rect>,
    buildings: Vec<Building>,
    props: Vec<Prop>,
    pond: Rect,
    pearl_found: bool,
    /// Solid collision rects (buildings, props, pond).
    obstacles: Vec<Rect>,
    spawn: Vec2,
}

impl Town {
    fn new() -> Self {
        let mut obstacles = Vec::new();
        let mut buildings = Vec::new();
        let mut props = Vec::new();

        // A cross of broad paths around a central plaza.
        let paths = vec![
            Rect::new(0.0, 360.0, WORLD_W, 96.0),
            Rect::new(520.0, 0.0, 112.0, WORLD_H),
            Rect::new(430.0, 330.0, 280.0, 156.0),
        ];

        // --- Buildings ------------------------------------------------------
        let building_specs: &[(f32, f32, f32, f32, Color)] = &[
            // (x, y, w, h, roof)
            (120.0, 120.0, 220.0, 150.0, ROOF_COLOR),
            (840.0, 110.0, 250.0, 170.0, ROOF_DARK),
            (150.0, 560.0, 200.0, 160.0, ROOF_DARK),
            (820.0, 540.0, 240.0, 180.0, ROOF_COLOR),
        ];

        for &(x, y, w, h, roof_color) in building_specs {
            let body = Rect::new(x, y, w, h);
            let roof = Rect::new(x - 14.0, y - 26.0, w + 28.0, 34.0);
            let door = Rect::new(x + w * 0.5 - 16.0, y + h - 46.0, 32.0, 46.0);
            let windows = vec![
                Rect::new(x + 20.0, y + 32.0, 30.0, 30.0),
                Rect::new(x + w - 50.0, y + 32.0, 30.0, 30.0),
            ];
            obstacles.push(body);
            buildings.push(Building {
                body,
                roof,
                wall_color: WALL_COLOR,
                door,
                windows,
            });
            // Roof collision is covered by the body; roof is visual overhang.
            let _ = roof_color;
        }

        // A small central well/plaza structure? Keep plaza open; add sign.
        props.push(Prop {
            rect: Rect::new(700.0, 300.0, 24.0, 48.0),
            kind: PropKind::Sign,
        });
        obstacles.push(Rect::new(700.0, 340.0, 24.0, 8.0)); // sign post base

        // Trees around the edges, away from the cross paths.
        let tree_spots: &[(f32, f32)] = &[
            (70.0, 90.0),
            (360.0, 70.0),
            (760.0, 70.0),
            (1110.0, 90.0),
            (60.0, 300.0),
            (1130.0, 320.0),
            (70.0, 700.0),
            (360.0, 730.0),
            (760.0, 730.0),
            (1110.0, 700.0),
            (430.0, 90.0),
        ];
        for &(x, y) in tree_spots {
            let rect = Rect::new(x, y, 36.0, 36.0);
            obstacles.push(rect);
            props.push(Prop {
                rect,
                kind: PropKind::Tree,
            });
        }

        // Stones / bollards flanking path corners.
        let stone_spots: &[(f32, f32)] = &[
            (500.0, 330.0),
            (652.0, 330.0),
            (500.0, 476.0),
            (652.0, 476.0),
        ];
        for &(x, y) in stone_spots {
            let rect = Rect::new(x, y, 22.0, 22.0);
            obstacles.push(rect);
            props.push(Prop {
                rect,
                kind: PropKind::Stone,
            });
        }

        // Short fence segments along the lower edge of the plaza.
        let fence_spots: &[(f32, f32)] = &[(430.0, 486.0), (470.0, 486.0), (640.0, 486.0), (680.0, 486.0)];
        for &(x, y) in fence_spots {
            let rect = Rect::new(x, y, 28.0, 10.0);
            obstacles.push(rect);
            props.push(Prop {
                rect,
                kind: PropKind::Fence,
            });
        }

        // Pond in the upper-middle-right open field, clear of paths.
        let pond = Rect::new(860.0, 310.0, 140.0, 70.0);
        obstacles.push(pond);

        // Spawn on the central plaza, guaranteed walkable.
        let spawn = vec2(570.0, 408.0);

        Self {
            paths,
            buildings,
            props,
            pond,
            pearl_found: false,
            obstacles,
            spawn,
        }
    }

    fn near_pond(&self, joe: &Rect) -> bool {
        const REACH: f32 = 36.0;
        let p = self.pond;
        Rect::new(p.x - REACH, p.y - REACH, p.w + 2.0 * REACH, p.h + 2.0 * REACH)
            .overlaps(joe)
    }

    fn fish(&mut self, joe: &Rect, bag: &Backpack) {
        if self.near_pond(joe) && bag.linked() {
            self.pearl_found = true;
        }
    }

    fn pond_hint(&self, joe: &Rect, bag: &Backpack) -> (&'static str, &'static str) {
        if self.pearl_found {
            ("Pearl found!", "You found the pond pearl!")
        } else if !bag.linked() {
            ("Pond: locked", "Separate: link Hook + Line in the backpack to fish.")
        } else if !self.near_pond(joe) {
            ("Pond: ready", "Linked! Walk to the pond on the right and press E to fish.")
        } else {
            ("E: Fish", "Linked! Press E to fish here.")
        }
    }

    fn draw_pond_hint(&self, joe: &Rect, bag: &Backpack) {
        let p = self.pond;
        if self.pearl_found {
            draw_rectangle(p.x + 61.0, p.y + 10.0, 18.0, 18.0, GOLD);
            draw_rectangle(p.x + 64.0, p.y + 13.0, 12.0, 12.0, WHITE);
        }
        let label = self.pond_hint(joe, bag).0;
        let width = measure_text(label, None, 22, 1.0).width;
        draw_text(label, p.x + (p.w - width) / 2.0, p.y + 56.0, 22.0, WHITE);
    }

    fn draw(&self) {
        // Grass base.
        clear_background(BG_COLOR);

        // Paths.
        for p in &self.paths {
            draw_rectangle(p.x, p.y, p.w, p.h, PATH_COLOR);
            draw_rectangle(p.x, p.y, p.w, 3.0, PATH_EDGE);
            draw_rectangle(p.x, p.y, 3.0, p.h, PATH_EDGE);
            draw_rectangle(p.x, p.bottom() - 3.0, p.w, 3.0, PATH_EDGE);
            draw_rectangle(p.right() - 3.0, p.y, 3.0, p.h, PATH_EDGE);
        }

        // Pond.
        draw_rectangle(self.pond.x - 4.0, self.pond.y - 4.0, self.pond.w + 8.0, self.pond.h + 8.0, STONE_DARK);
        draw_rectangle(self.pond.x, self.pond.y, self.pond.w, self.pond.h, WATER_COLOR);
        draw_rectangle(self.pond.x + 10.0, self.pond.y + 10.0, self.pond.w - 30.0, 4.0, WATER_LIGHT);
        draw_rectangle(self.pond.x + 24.0, self.pond.y + 30.0, self.pond.w - 60.0, 4.0, WATER_LIGHT);

        // Buildings.
        for b in &self.buildings {
            // Wall body.
            draw_rectangle(b.body.x, b.body.y, b.body.w, b.body.h, b.wall_color);
            draw_rectangle(b.body.x, b.body.bottom() - 12.0, b.body.w, 12.0, WALL_SHADE);
            // Roof.
            draw_rectangle(b.roof.x, b.roof.y, b.roof.w, b.roof.h, ROOF_COLOR);
            draw_rectangle(b.roof.x, b.roof.bottom() - 6.0, b.roof.w, 6.0, ROOF_DARK);
            // Door.
            draw_rectangle(b.door.x, b.door.y, b.door.w, b.door.h, DOOR_COLOR);
            // Windows.
            for w in &b.windows {
                draw_rectangle(w.x, w.y, w.w, w.h, WINDOW_COLOR);
                draw_rectangle(w.x, w.y, w.w, 3.0, WALL_SHADE);
            }
            // Outline for legibility.
            draw_rectangle_lines(b.body.x, b.body.y, b.body.w, b.body.h, 2.0, ROOF_DARK);
        }

        // Props.
        for prop in &self.props {
            match prop.kind {
                PropKind::Tree => {
                    draw_rectangle(prop.rect.x + 13.0, prop.rect.y + 22.0, 10.0, 14.0, TRUNK_COLOR);
                    draw_circle(
                        prop.rect.x + prop.rect.w / 2.0,
                        prop.rect.y + prop.rect.h / 2.0 - 4.0,
                        22.0,
                        TREE_DARK,
                    );
                    draw_circle(
                        prop.rect.x + prop.rect.w / 2.0,
                        prop.rect.y + prop.rect.h / 2.0 - 6.0,
                        16.0,
                        TREE_COLOR,
                    );
                }
                PropKind::Stone => {
                    draw_rectangle(prop.rect.x, prop.rect.y, prop.rect.w, prop.rect.h, STONE_COLOR);
                    draw_rectangle(prop.rect.x + 3.0, prop.rect.y + 3.0, prop.rect.w - 6.0, 5.0, STONE_DARK);
                }
                PropKind::Sign => {
                    draw_rectangle(prop.rect.x + 9.0, prop.rect.y + 16.0, 6.0, 32.0, TRUNK_COLOR);
                    draw_rectangle(prop.rect.x - 10.0, prop.rect.y, 44.0, 20.0, WALL_SHADE);
                    draw_rectangle_lines(prop.rect.x - 10.0, prop.rect.y, 44.0, 20.0, 2.0, DOOR_COLOR);
                }
                PropKind::Fence => {
                    draw_rectangle(prop.rect.x, prop.rect.y, prop.rect.w, prop.rect.h, DOOR_COLOR);
                    draw_rectangle(prop.rect.x + 2.0, prop.rect.y - 6.0, 5.0, 16.0, DOOR_COLOR);
                    draw_rectangle(prop.rect.x + prop.rect.w - 7.0, prop.rect.y - 6.0, 5.0, 16.0, DOOR_COLOR);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Retained (unused) asset structures from the original slice
// ---------------------------------------------------------------------------

#[allow(dead_code)]
struct Fireball {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[allow(dead_code)]
impl Fireball {
    fn new(jo_center: Vec2, jo_top: f32) -> Self {
        Self {
            x: jo_center.x - FIREBALL_WIDTH / 2.0,
            y: jo_top,
            width: FIREBALL_WIDTH,
            height: FIREBALL_HEIGHT,
        }
    }

    fn update(&mut self) {
        self.y -= FIREBALL_SPEED_FACTOR;
    }

    fn bottom(&self) -> f32 {
        self.y + self.height
    }

    fn draw(&self) {
        draw_rectangle(self.x, self.y, self.width, self.height, FIREBALL_COLOR);
    }
}

#[allow(dead_code)]
struct Monster {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[allow(dead_code)]
impl Monster {
    fn blit(&self, tex: &Texture2D) {
        draw_texture_ex(
            tex,
            self.x,
            self.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(self.width, self.height)),
                ..Default::default()
            },
        );
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn window_conf() -> Conf {
    Conf {
        window_title: "8-Bit Joe — Wagon Stop (prototype)".to_owned(),
        window_width: SCREEN_WIDTH,
        window_height: SCREEN_HEIGHT,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let jo_assets = JoeAssets::load();
    let mut world = World::new();
    let mut jo = CharacterJoe::new(jo_assets, world.town.spawn);
    let mut bag = Backpack::new();
    let mut bag_open = false;
    let mut encounter: Option<CombatEncounter> = None;

    loop {
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

        if encounter.is_some() {
            if is_key_pressed(KeyCode::T) {
                encounter = None;
            } else if let Some(active_encounter) = encounter.as_mut() {
                active_encounter.update(get_frame_time(), is_key_pressed);
            }
        } else {
            if is_key_pressed(KeyCode::B) {
                bag_open = !bag_open;
            }
            if bag_open {
                bag.handle_input();
            } else if world.in_town() && is_key_pressed(KeyCode::C) {
                encounter = Some(CombatEncounter::new(&bag));
            } else {
                let controls = Controls {
                    up: is_key_down(KeyCode::Up),
                    down: is_key_down(KeyCode::Down),
                    left: is_key_down(KeyCode::Left),
                    right: is_key_down(KeyCode::Right),
                };
                jo.update_facing(controls);
                move_joe(&mut jo.rect, controls, world.obstacles());
                for key in [KeyCode::E, KeyCode::Y, KeyCode::N] {
                    if is_key_pressed(key) {
                        world.interact(&mut jo.rect, &bag, key);
                        break;
                    }
                }
            }
        }

        if let Some(active_encounter) = encounter.as_ref() {
            active_encounter.draw();
        } else {
            world.draw();
            jo.blit();
            if bag_open {
                bag.draw();
            } else {
                world.draw_hints(&jo.rect, &bag);
            }
        }

        next_frame().await;
    }
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlaps_detects_intersection_and_separation() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = Rect::new(5.0, 5.0, 10.0, 10.0);
        let c = Rect::new(10.0, 0.0, 10.0, 10.0); // touching edge
        let d = Rect::new(20.0, 0.0, 10.0, 10.0);
        assert!(a.overlaps(&b));
        assert!(!a.overlaps(&c));
        assert!(!a.overlaps(&d));
    }

    #[test]
    fn inside_world_enforces_bounds() {
        assert!(inside_world(&Rect::new(0.0, 0.0, 10.0, 10.0)));
        assert!(inside_world(&Rect::new(WORLD_W - 10.0, WORLD_H - 10.0, 10.0, 10.0)));
        assert!(!inside_world(&Rect::new(-1.0, 0.0, 10.0, 10.0)));
        assert!(!inside_world(&Rect::new(0.0, WORLD_H - 5.0, 10.0, 10.0)));
    }

    #[test]
    fn can_stand_blocks_obstacles() {
        let obstacles = [Rect::new(100.0, 100.0, 50.0, 50.0)];
        assert!(!can_stand(&Rect::new(110.0, 110.0, 20.0, 20.0), &obstacles));
        assert!(can_stand(&Rect::new(10.0, 10.0, 20.0, 20.0), &obstacles));
        assert!(!can_stand(&Rect::new(-5.0, 10.0, 20.0, 20.0), &obstacles));
    }

    #[test]
    fn move_joe_moves_free_and_stops_at_wall() {
        let obstacles = [Rect::new(200.0, 0.0, 40.0, WORLD_H)];
        let mut rect = Rect::new(100.0, 100.0, 20.0, 20.0);
        let right = Controls { right: true, ..Default::default() };

        // Free movement.
        move_joe(&mut rect, right, &obstacles);
        assert_eq!(rect.x, 102.5);

        // Place just before the wall: one step should be denied.
        let mut blocked = Rect::new(178.0, 100.0, 20.0, 20.0);
        move_joe(&mut blocked, right, &obstacles);
        assert_eq!(blocked.x, 178.0);
    }

    #[test]
    fn move_joe_slides_along_wall() {
        // Wall below; moving down+right should still allow right.
        let obstacles = [Rect::new(0.0, 140.0, WORLD_W, 40.0)];
        let controls = Controls { right: true, down: true, ..Default::default() };
        let mut rect = Rect::new(100.0, 118.0, 20.0, 20.0);
        move_joe(&mut rect, controls, &obstacles);
        assert_eq!(rect.x, 102.5);
        assert_eq!(rect.y, 118.0);
    }

    #[test]
    fn spawn_is_walkable_in_town() {
        let town = Town::new();
        let w = 24.0;
        let h = 32.0;
        let spawn_rect = Rect::new(town.spawn.x - w / 2.0, town.spawn.y - h / 2.0, w, h);
        assert!(can_stand(&spawn_rect, &town.obstacles));
    }

    #[test]
    fn fishing_requires_current_link_and_reachable_shore_then_keeps_reward() {
        let mut town = Town::new();
        let mut bag = Backpack::new();
        let shore = Rect::new(town.pond.x, town.pond.bottom() + 10.0, 24.0, 32.0);
        let far = Rect::new(town.spawn.x, town.spawn.y, 24.0, 32.0);
        assert!(can_stand(&shore, &town.obstacles));
        assert!(!town.pearl_found);
        town.fish(&shore, &bag);
        assert!(!town.pearl_found);

        bag.shift(1, 0);
        bag.shift(1, 0);
        town.fish(&far, &bag);
        assert!(!town.pearl_found);
        bag.shift(-1, 0);
        town.fish(&shore, &bag);
        assert!(!town.pearl_found);

        bag.shift(1, 0);
        town.fish(&shore, &bag);
        assert!(town.pearl_found);
        bag.shift(-1, 0);
        town.fish(&shore, &bag);
        assert!(town.pearl_found);
    }

    #[test]
    fn controls_map_arrow_keys() {
        let c = Controls::from_keys(&[KeyCode::Up, KeyCode::Left]);
        assert!(c.up && c.left);
        assert!(!c.down && !c.right);
    }

    #[test]
    fn opposite_inputs_cancel() {
        let controls = Controls { left: true, right: true, up: true, down: true };
        let mut rect = Rect::new(100.0, 100.0, 20.0, 20.0);
        let before = (rect.x, rect.y);
        move_joe(&mut rect, controls, &[]);
        assert_eq!((rect.x, rect.y), before);
    }
}
