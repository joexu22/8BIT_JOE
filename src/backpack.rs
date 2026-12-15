use macroquad::prelude::*;

const COLS: i32 = 5;
const ROWS: i32 = 4;
type Cell = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatAction {
    Strike,
    Feint,
    Guard,
    Blank,
}

impl CombatAction {
    pub fn name(self) -> &'static str {
        match self {
            Self::Strike => "Strike",
            Self::Feint => "Feint",
            Self::Guard => "Guard",
            Self::Blank => "Blank",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::Strike => "S",
            Self::Feint => "F",
            Self::Guard => "G",
            Self::Blank => ".",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatCell {
    pub x: i32,
    pub y: i32,
    pub action: CombatAction,
}

#[derive(Clone, Copy)]
struct Item {
    name: &'static str,
    color: Color,
    die_sides: u8,
    origin: Cell,
    shape: &'static [Cell],
    actions: &'static [CombatAction],
}

impl Item {
    fn cells(self) -> impl Iterator<Item = Cell> {
        let (x, y) = self.origin;
        self.shape.iter().map(move |&(dx, dy)| (x + dx, y + dy))
    }
}

pub struct Backpack {
    items: [Item; 2],
    selected: usize,
    blocked: bool,
}

impl Backpack {
    pub fn new() -> Self {
        Self {
            items: [
                Item {
                    name: "Hook",
                    color: ORANGE,
                    die_sides: 4,
                    origin: (0, 1),
                    shape: &[(0, 0), (0, 1), (1, 1)],
                    actions: &[
                        CombatAction::Strike,
                        CombatAction::Feint,
                        CombatAction::Feint,
                    ],
                },
                Item {
                    name: "Line",
                    color: SKYBLUE,
                    die_sides: 6,
                    origin: (4, 1),
                    shape: &[(0, 0), (0, 1)],
                    actions: &[CombatAction::Guard, CombatAction::Guard],
                },
            ],
            selected: 0,
            blocked: false,
        }
    }

    pub fn linked(&self) -> bool {
        self.items[0].cells().any(|(x, y)| {
            self.items[1]
                .cells()
                .any(|(u, v)| x.abs_diff(u) + y.abs_diff(v) == 1)
        })
    }

    pub fn combat_die_sides(&self) -> [u8; 2] {
        [self.items[0].die_sides, self.items[1].die_sides]
    }

    pub fn combat_cells(&self) -> Vec<CombatCell> {
        let mut cells = Vec::new();
        for item in &self.items {
            for (index, &(dx, dy)) in item.shape.iter().enumerate() {
                cells.push(CombatCell {
                    x: item.origin.0 + dx,
                    y: item.origin.1 + dy,
                    action: item.actions[index],
                });
            }
        }
        cells
    }

    pub fn shift(&mut self, dx: i32, dy: i32) {
        let mut candidate = self.items[self.selected];
        candidate.origin.0 += dx;
        candidate.origin.1 += dy;
        let other = self.items[1 - self.selected];
        self.blocked = candidate.cells().any(|(x, y)| {
            !(0..COLS).contains(&x)
                || !(0..ROWS).contains(&y)
                || other.cells().any(|cell| cell == (x, y))
        });
        if !self.blocked {
            self.items[self.selected] = candidate;
        }
    }

    pub fn handle_input(&mut self) {
        if is_key_pressed(KeyCode::Tab) {
            self.selected = 1 - self.selected;
            self.blocked = false;
        }
        for (key, dx, dy) in [
            (KeyCode::Left, -1, 0),
            (KeyCode::Right, 1, 0),
            (KeyCode::Up, 0, -1),
            (KeyCode::Down, 0, 1),
        ] {
            if is_key_pressed(key) {
                self.shift(dx, dy);
                break;
            }
        }
    }

    pub fn draw(&self) {
        const SIZE: f32 = 44.0;
        draw_rectangle(350.0, 218.0, 500.0, 420.0, BLACK);
        draw_text("BACKPACK", 378.0, 258.0, 30.0, WHITE);
        let selected = self.items[self.selected];
        draw_text("Selected:", 640.0, 258.0, 22.0, WHITE);
        draw_text(selected.name, 740.0, 258.0, 26.0, selected.color);

        let tile = |(x, y): Cell, color| {
            let left = 490.0 + x as f32 * SIZE;
            let top = 276.0 + y as f32 * SIZE;
            draw_rectangle(left, top, SIZE - 2.0, SIZE - 2.0, color);
            (left, top)
        };
        for y in 0..ROWS {
            for x in 0..COLS {
                tile((x, y), DARKGRAY);
            }
        }
        for (i, item) in self.items.iter().enumerate() {
            for cell in item.cells() {
                let (x, y) = tile(cell, item.color);
                if i == self.selected {
                    draw_rectangle_lines(x, y, SIZE - 2.0, SIZE - 2.0, 5.0, WHITE);
                }
            }
        }

        if self.linked() {
            draw_text("Linked! Hook + Line share an edge.", 378.0, 484.0, 22.0, GREEN);
        } else {
            draw_text("Separate: Hook + Line must share an edge.", 378.0, 484.0, 20.0, WHITE);
        }
        draw_text(
            "Combat: Hook tip=Strike, handle=Feint; Line=Guard",
            378.0,
            516.0,
            20.0,
            WHITE,
        );
        draw_text("Dice: Hook d4 + Line d6", 378.0, 544.0, 20.0, WHITE);
        if self.blocked {
            draw_text(
                "Blocked: outside grid or occupied.",
                378.0,
                572.0,
                20.0,
                YELLOW,
            );
        }
        draw_text(
            "Tab: switch    Arrows: move    B: close",
            378.0,
            600.0,
            20.0,
            WHITE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_shapes_move_as_units() {
        let mut bag = Backpack::new();
        bag.shift(1, 0);
        bag.selected = 1;
        bag.shift(0, -1);
        assert_eq!(bag.items[0].cells().collect::<Vec<_>>(), [(1, 1), (1, 2), (2, 2)]);
        assert_eq!(bag.items[1].cells().collect::<Vec<_>>(), [(4, 0), (4, 1)]);
    }

    #[test]
    fn rejects_out_of_bounds_even_when_origin_fits() {
        let mut bag = Backpack::new();
        bag.shift(-1, 0);
        assert!(bag.blocked);
        assert_eq!(bag.items[0].origin, (0, 1));
        bag.shift(0, 1);
        assert!(!bag.blocked);
        bag.shift(0, 1);
        assert!(bag.blocked);
        assert_eq!(bag.items[0].origin, (0, 2));
    }

    #[test]
    fn overlapping_tip_rejects_entire_move() {
        let mut bag = Backpack::new();
        bag.shift(2, 0);
        bag.shift(1, 0);
        assert!(bag.blocked);
        assert_eq!(bag.items[0].origin, (2, 1));
        assert_eq!(bag.items[1].origin, (4, 1));
    }

    #[test]
    fn links_by_shared_edge_not_corner_or_gap() {
        let mut bag = Backpack::new();
        assert!(!bag.linked());
        bag.shift(2, 0);
        assert!(bag.linked());
        bag.shift(0, 1);
        assert!(!bag.linked()); // Hook tip (3, 3) is diagonal to (4, 2).
        bag.shift(1, 0);
        assert!(bag.linked()); // Now directly below the line.
    }

    #[test]
    fn combat_cells_follow_hook_and_line_mappings() {
        let bag = Backpack::new();
        let cells = bag.combat_cells();
        assert_eq!(
            cells,
            [
                CombatCell {
                    x: 0,
                    y: 1,
                    action: CombatAction::Strike,
                },
                CombatCell {
                    x: 0,
                    y: 2,
                    action: CombatAction::Feint,
                },
                CombatCell {
                    x: 1,
                    y: 2,
                    action: CombatAction::Feint,
                },
                CombatCell {
                    x: 4,
                    y: 1,
                    action: CombatAction::Guard,
                },
                CombatCell {
                    x: 4,
                    y: 2,
                    action: CombatAction::Guard,
                },
            ]
        );
    }
}
