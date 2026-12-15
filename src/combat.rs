use crate::backpack::{Backpack, CombatAction, CombatCell};
use macroquad::prelude::*;

const GRID_COLS: usize = 5;
const GRID_ROWS: usize = 4;
const MAX_HP: i32 = 18;
const FOE_POWER: u8 = 2;
const ROUND_SECONDS: f32 = 3.0;
const D6_OUTLINE: Color = Color::new(0.90, 0.30, 0.85, 1.0);
const FOE_PATTERN: [CombatAction; 3] = [
    CombatAction::Strike,
    CombatAction::Feint,
    CombatAction::Guard,
];

type PackGrid = [[CombatAction; GRID_COLS]; GRID_ROWS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paradigm {
    Strike,
    Trick,
    Brace,
}

impl Paradigm {
    const ALL: [Self; 3] = [Self::Strike, Self::Trick, Self::Brace];

    fn name(self) -> &'static str {
        match self {
            Self::Strike => "Strike",
            Self::Trick => "Trick",
            Self::Brace => "Brace",
        }
    }

    fn preferred(self) -> CombatAction {
        match self {
            Self::Strike => CombatAction::Strike,
            Self::Trick => CombatAction::Feint,
            Self::Brace => CombatAction::Guard,
        }
    }

    fn priority_label(self) -> &'static str {
        match self {
            Self::Strike => "Strike > Feint > Guard > blank",
            Self::Trick => "Feint > Guard > Strike > blank",
            Self::Brace => "Guard > Strike > Feint > blank",
        }
    }

    fn action_priority(self, action: CombatAction) -> u8 {
        match self {
            Self::Strike => match action {
                CombatAction::Strike => 0,
                CombatAction::Feint => 1,
                CombatAction::Guard => 2,
                CombatAction::Blank => 3,
            },
            Self::Trick => match action {
                CombatAction::Feint => 0,
                CombatAction::Guard => 1,
                CombatAction::Strike => 2,
                CombatAction::Blank => 3,
            },
            Self::Brace => match action {
                CombatAction::Guard => 0,
                CombatAction::Strike => 1,
                CombatAction::Feint => 2,
                CombatAction::Blank => 3,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Footprint {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Footprint {
    fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        (self.y..self.y + self.height)
            .flat_map(move |y| (self.x..self.x + self.width).map(move |x| (x, y)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DiePreview {
    sides: u8,
    footprint: Footprint,
    counts: [u8; 4],
}

impl DiePreview {
    fn count(self, action: CombatAction) -> u8 {
        self.counts[action_index(action)]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ParadigmPreview {
    d4: DiePreview,
    d6: DiePreview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct JoeRoll {
    die_index: usize,
    sides: u8,
    face: u8,
    cell: (usize, usize),
    action: CombatAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FoeRoll {
    action: CombatAction,
    power: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Fighter {
    hp: i32,
    shield: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Joe,
    Foe,
}

#[derive(Debug)]
struct MatchupResult {
    winner: Option<Side>,
    message: String,
}

struct ResolvedRound {
    number: u32,
    paradigm: Paradigm,
    joe_rolls: [JoeRoll; 2],
    foe_rolls: [FoeRoll; 2],
    results: Vec<Option<MatchupResult>>,
}

pub struct CombatEncounter {
    grid: PackGrid,
    die_sides: [u8; 2],
    joe: Fighter,
    foe: Fighter,
    paradigm: Paradigm,
    round: u32,
    seconds_left: f32,
    last_round: Option<ResolvedRound>,
}

impl CombatEncounter {
    pub fn new(backpack: &Backpack) -> Self {
        let grid = grid_from_cells(&backpack.combat_cells());
        let die_sides = backpack.combat_die_sides();
        Self {
            grid,
            die_sides,
            joe: Fighter {
                hp: MAX_HP,
                shield: 0,
            },
            foe: Fighter {
                hp: MAX_HP,
                shield: 0,
            },
            paradigm: Paradigm::Strike,
            round: 1,
            seconds_left: ROUND_SECONDS,
            last_round: None,
        }
    }

    fn finished(&self) -> bool {
        self.joe.hp == 0 || self.foe.hp == 0
    }

    fn preview(&self) -> ParadigmPreview {
        preview_for(&self.grid, self.die_sides, self.paradigm)
    }

    fn play_round(&mut self) {
        let preview = self.preview();
        let rolls = [
            roll_die(0, preview.d4, &self.grid),
            roll_die(1, preview.d6, &self.grid),
        ];
        let joe_rolls = order_rolls(rolls, self.paradigm);
        let foe_rolls = foe_rolls_for_round(self.round);
        let results = resolve_round(&mut self.joe, &mut self.foe, &joe_rolls, &foe_rolls);
        self.last_round = Some(ResolvedRound {
            number: self.round,
            paradigm: self.paradigm,
            joe_rolls,
            foe_rolls,
            results,
        });
        if !self.finished() {
            self.round += 1;
            // Give every result a full interval on screen, even after a stalled frame.
            self.seconds_left = ROUND_SECONDS;
        }
    }

    fn retry(&mut self) {
        self.joe = Fighter {
            hp: MAX_HP,
            shield: 0,
        };
        self.foe = self.joe;
        self.round = 1;
        self.seconds_left = ROUND_SECONDS;
        self.last_round = None;
    }

    pub fn update(&mut self, dt: f32, pressed: impl Fn(KeyCode) -> bool) {
        if self.finished() {
            if pressed(KeyCode::R) {
                self.retry();
            }
            return;
        }

        // A switch on the expiry frame counts for the roll about to happen.
        if pressed(KeyCode::Left) {
            self.select_previous();
        }
        if pressed(KeyCode::Right) {
            self.select_next();
        }
        if pressed(KeyCode::Key1) {
            self.paradigm = Paradigm::Strike;
        }
        if pressed(KeyCode::Key2) {
            self.paradigm = Paradigm::Trick;
        }
        if pressed(KeyCode::Key3) {
            self.paradigm = Paradigm::Brace;
        }

        self.seconds_left = (self.seconds_left - dt).max(0.0);
        if self.seconds_left == 0.0 {
            self.play_round();
        }
    }

    fn select_previous(&mut self) {
        self.paradigm = match self.paradigm {
            Paradigm::Strike => Paradigm::Brace,
            Paradigm::Trick => Paradigm::Strike,
            Paradigm::Brace => Paradigm::Trick,
        };
    }

    fn select_next(&mut self) {
        self.paradigm = match self.paradigm {
            Paradigm::Strike => Paradigm::Trick,
            Paradigm::Trick => Paradigm::Brace,
            Paradigm::Brace => Paradigm::Strike,
        };
    }

    pub fn draw(&self) {
        clear_background(Color::new(0.08, 0.10, 0.16, 1.0));
        draw_text("AUTO-BATTLE TRIAL", 54.0, 48.0, 32.0, GOLD);
        let countdown = if self.finished() {
            "Battle over".to_owned()
        } else {
            format!("Auto-roll in {:.1}s", self.seconds_left)
        };
        draw_text(
            &format!(
                "Round {}    |    {}    |    {}",
                self.round,
                self.paradigm.name(),
                countdown
            ),
            540.0,
            48.0,
            26.0,
            GOLD,
        );
        draw_rectangle(54.0, 65.0, 1070.0, 5.0, DARKGRAY);
        draw_rectangle(
            54.0,
            65.0,
            1070.0 * self.seconds_left / ROUND_SECONDS,
            5.0,
            GOLD,
        );

        draw_fighter("JOE", 54.0, self.joe, Color::new(0.25, 0.78, 0.50, 1.0));
        draw_fighter("FOE", 654.0, self.foe, Color::new(0.88, 0.35, 0.30, 1.0));

        let preview = self.preview();
        draw_pack_preview(&self.grid, preview);
        self.draw_round_preview(preview);
        self.draw_resolved_matchups();

        draw_text(
            "Trial: Guard > Strike > Feint > Guard; ties cancel. Guard adds shield; Strike spends shield first; Feint bypasses shield.",
            54.0,
            635.0,
            17.0,
            WHITE,
        );
        draw_text(
            "Blank gives Joe no effect; the foe action resolves against it. Face number is effect strength.",
            54.0,
            662.0,
            17.0,
            LIGHTGRAY,
        );

        let status = if self.foe.hp == 0 {
            "JOE WINS!    R: retry"
        } else if self.joe.hp == 0 {
            "JOE LOSES.    R: retry"
        } else {
            "1/2/3 or Left/Right: switch paradigm for the next roll"
        };
        draw_rectangle(0.0, 700.0, 1200.0, 60.0, Color::new(0.04, 0.05, 0.09, 1.0));
        draw_text(status, 54.0, 738.0, 21.0, GOLD);
        draw_text(
            "T: return to town    Q/Esc: quit",
            790.0,
            738.0,
            18.0,
            LIGHTGRAY,
        );
    }

    fn draw_round_preview(&self, preview: ParadigmPreview) {
        draw_text(
            "FOE CYCLE (repeat): Strike 2 -> Feint 2 -> Guard 2",
            350.0,
            190.0,
            19.0,
            ORANGE,
        );
        let foe_rolls = foe_rolls_for_round(self.round);
        draw_text(
            &format!(
                "ROUND {} FOE:    1) {}    2) {}",
                self.round,
                roll_label(foe_rolls[0]),
                roll_label(foe_rolls[1])
            ),
            350.0,
            219.0,
            19.0,
            WHITE,
        );

        let labels = ["1  STRIKE", "2  TRICK", "3  BRACE"];
        for (index, paradigm) in Paradigm::ALL.iter().enumerate() {
            let x = 350.0 + index as f32 * 258.0;
            let fill = if *paradigm == self.paradigm {
                Color::new(0.31, 0.28, 0.13, 1.0)
            } else {
                Color::new(0.15, 0.18, 0.26, 1.0)
            };
            draw_rectangle(x, 242.0, 244.0, 54.0, fill);
            if *paradigm == self.paradigm {
                draw_rectangle_lines(x, 242.0, 244.0, 54.0, 2.0, GOLD);
            }
            draw_text(labels[index], x + 12.0, 266.0, 20.0, WHITE);
            draw_text(
                &format!("prefers {}", paradigm.preferred().name()),
                x + 12.0,
                288.0,
                16.0,
                LIGHTGRAY,
            );
        }

        draw_text(
            &format!("{} PARADIGM — areas may overlap", self.paradigm.name()),
            350.0,
            327.0,
            20.0,
            GOLD,
        );
        draw_text(&preview_line("d4", preview.d4), 350.0, 358.0, 17.0, WHITE);
        draw_text(&preview_line("d6", preview.d6), 350.0, 384.0, 17.0, WHITE);
        draw_text(
            "Hook tip=Strike; Hook handle=Feint; Line=Guard; empty=blank.",
            350.0,
            414.0,
            17.0,
            LIGHTGRAY,
        );
        draw_text(
            "Faces follow the outlined area's row-major cells; each cell is equally likely.",
            350.0,
            439.0,
            16.0,
            LIGHTGRAY,
        );
        draw_text(
            &format!(
                "Order: {}; same-action tie uses d4 first. Foe order stays fixed.",
                self.paradigm.priority_label()
            ),
            350.0,
            463.0,
            16.0,
            LIGHTGRAY,
        );
    }

    fn draw_resolved_matchups(&self) {
        let Some(last) = &self.last_round else {
            draw_text(
                "Both dice roll automatically. Your paradigm stays selected until you switch.",
                54.0,
                508.0,
                20.0,
                LIGHTGRAY,
            );
            return;
        };

        draw_text(
            &format!(
                "ROUND {} RESULTS    |    {}",
                last.number,
                last.paradigm.name()
            ),
            54.0,
            508.0,
            21.0,
            SKYBLUE,
        );
        for (index, joe_roll) in last.joe_rolls.iter().enumerate() {
            let y = 538.0 + index as f32 * 36.0;
            let (outcome, color) = match &last.results[index] {
                Some(result) => (result.message.as_str(), matchup_color(result.winner)),
                None => ("Skipped: knockout on the first pairing.", LIGHTGRAY),
            };
            let pairing = format!(
                "{}) d{} @ {}{} = {}({})   vs   Foe {}",
                index + 1,
                joe_roll.sides,
                column_name(joe_roll.cell.0),
                joe_roll.cell.1 + 1,
                joe_roll.action.name(),
                joe_roll.face,
                roll_label(last.foe_rolls[index])
            );
            draw_text(&pairing, 54.0, y, 20.0, WHITE);
            draw_text(outcome, 540.0, y, 20.0, color);
        }
    }
}

fn grid_from_cells(cells: &[CombatCell]) -> PackGrid {
    let mut grid = [[CombatAction::Blank; GRID_COLS]; GRID_ROWS];
    for cell in cells {
        grid[cell.y as usize][cell.x as usize] = cell.action;
    }
    grid
}

fn action_index(action: CombatAction) -> usize {
    match action {
        CombatAction::Strike => 0,
        CombatAction::Feint => 1,
        CombatAction::Guard => 2,
        CombatAction::Blank => 3,
    }
}

fn footprint_candidates(sides: u8) -> Vec<Footprint> {
    let dimensions: &[(usize, usize)] = match sides {
        4 => &[(2, 2)],
        6 => &[(2, 3), (3, 2)],
        _ => return Vec::new(),
    };
    let mut candidates = Vec::new();
    // Orientation order, then row-major positions, define deterministic ties.
    for &(width, height) in dimensions {
        if width > GRID_COLS || height > GRID_ROWS {
            continue;
        }
        for y in 0..=GRID_ROWS - height {
            for x in 0..=GRID_COLS - width {
                candidates.push(Footprint {
                    x,
                    y,
                    width,
                    height,
                });
            }
        }
    }
    candidates
}

fn select_footprint(grid: &PackGrid, sides: u8, preferred: CombatAction) -> Footprint {
    let candidates = footprint_candidates(sides);
    let mut best: Option<(Footprint, usize)> = None;
    for footprint in candidates {
        let count = footprint
            .cells()
            .filter(|&(x, y)| grid[y][x] == preferred)
            .count();
        if best.is_none_or(|(_, best_count)| count > best_count) {
            best = Some((footprint, count));
        }
    }
    best.expect("the backpack grid must fit the requested die footprint")
        .0
}

fn preview_for(grid: &PackGrid, die_sides: [u8; 2], paradigm: Paradigm) -> ParadigmPreview {
    ParadigmPreview {
        d4: preview_die(grid, die_sides[0], paradigm.preferred()),
        d6: preview_die(grid, die_sides[1], paradigm.preferred()),
    }
}

fn preview_die(grid: &PackGrid, sides: u8, preferred: CombatAction) -> DiePreview {
    let footprint = select_footprint(grid, sides, preferred);
    let mut counts = [0; 4];
    for (x, y) in footprint.cells() {
        counts[action_index(grid[y][x])] += 1;
    }
    DiePreview {
        sides,
        footprint,
        counts,
    }
}

fn roll_die(die_index: usize, preview: DiePreview, grid: &PackGrid) -> JoeRoll {
    let faces: Vec<_> = preview.footprint.cells().collect();
    let face_index = rand::gen_range(0, faces.len() as i32) as usize;
    let cell = faces[face_index];
    JoeRoll {
        die_index,
        sides: preview.sides,
        face: face_index as u8 + 1,
        cell,
        action: grid[cell.1][cell.0],
    }
}

fn order_rolls(mut rolls: [JoeRoll; 2], paradigm: Paradigm) -> [JoeRoll; 2] {
    rolls.sort_by_key(|roll| (paradigm.action_priority(roll.action), roll.die_index));
    rolls
}

fn foe_rolls_for_round(round: u32) -> [FoeRoll; 2] {
    let first = ((round.saturating_sub(1) * 2) % FOE_PATTERN.len() as u32) as usize;
    std::array::from_fn(|index| FoeRoll {
        action: FOE_PATTERN[(first + index) % FOE_PATTERN.len()],
        power: FOE_POWER,
    })
}

fn resolve_round(
    joe: &mut Fighter,
    foe: &mut Fighter,
    joe_rolls: &[JoeRoll; 2],
    foe_rolls: &[FoeRoll; 2],
) -> Vec<Option<MatchupResult>> {
    let mut results = Vec::with_capacity(2);
    for index in 0..2 {
        if joe.hp == 0 || foe.hp == 0 {
            results.push(None);
        } else {
            results.push(Some(resolve_matchup(
                joe,
                foe,
                joe_rolls[index],
                foe_rolls[index],
            )));
        }
    }
    results
}

fn resolve_matchup(
    joe: &mut Fighter,
    foe: &mut Fighter,
    joe_roll: JoeRoll,
    foe_roll: FoeRoll,
) -> MatchupResult {
    let winner = if joe_roll.action == CombatAction::Blank {
        Some(Side::Foe)
    } else if action_beats(joe_roll.action, foe_roll.action) {
        Some(Side::Joe)
    } else if action_beats(foe_roll.action, joe_roll.action) {
        Some(Side::Foe)
    } else {
        None
    };

    let message = match winner {
        Some(Side::Joe) => {
            let effect = apply_effect(joe, foe, joe_roll.action, joe_roll.face);
            format!("Joe wins: {}", effect)
        }
        Some(Side::Foe) if joe_roll.action == CombatAction::Blank => {
            let effect = apply_effect(foe, joe, foe_roll.action, foe_roll.power);
            format!("Joe blank; foe resolves: {}", effect)
        }
        Some(Side::Foe) => {
            let effect = apply_effect(foe, joe, foe_roll.action, foe_roll.power);
            format!("Foe wins: {}", effect)
        }
        None => "Tie: no effect".to_owned(),
    };
    MatchupResult { winner, message }
}

fn action_beats(left: CombatAction, right: CombatAction) -> bool {
    matches!(
        (left, right),
        (CombatAction::Guard, CombatAction::Strike)
            | (CombatAction::Strike, CombatAction::Feint)
            | (CombatAction::Feint, CombatAction::Guard)
    )
}

fn apply_effect(
    actor: &mut Fighter,
    target: &mut Fighter,
    action: CombatAction,
    power: u8,
) -> String {
    match action {
        CombatAction::Guard => {
            actor.shield += i32::from(power);
            format!("+{} shield", power)
        }
        CombatAction::Strike => {
            let (hp_damage, blocked) = deal_damage(target, i32::from(power), false);
            if blocked == 0 {
                format!("{} HP damage", hp_damage)
            } else {
                format!("{} HP damage, {} shield absorbed", hp_damage, blocked)
            }
        }
        CombatAction::Feint => {
            let (hp_damage, _) = deal_damage(target, i32::from(power), true);
            format!("{} HP damage through shield", hp_damage)
        }
        CombatAction::Blank => "no effect".to_owned(),
    }
}

fn deal_damage(target: &mut Fighter, damage: i32, bypass_shield: bool) -> (i32, i32) {
    let blocked = if bypass_shield {
        0
    } else {
        target.shield.min(damage)
    };
    target.shield -= blocked;
    let hp_damage = (damage - blocked).min(target.hp);
    target.hp -= hp_damage;
    (hp_damage, blocked)
}

fn action_color(action: CombatAction) -> Color {
    match action {
        CombatAction::Strike => ORANGE,
        CombatAction::Feint => PINK,
        CombatAction::Guard => SKYBLUE,
        CombatAction::Blank => DARKGRAY,
    }
}

fn matchup_color(winner: Option<Side>) -> Color {
    match winner {
        Some(Side::Joe) => GREEN,
        Some(Side::Foe) => RED,
        None => YELLOW,
    }
}

fn draw_fighter(label: &str, x: f32, fighter: Fighter, bar_color: Color) {
    draw_text(
        &format!(
            "{}   HP {}/{}   Shield {}",
            label, fighter.hp, MAX_HP, fighter.shield
        ),
        x,
        112.0,
        24.0,
        WHITE,
    );
    draw_rectangle(x, 123.0, 470.0, 18.0, DARKGRAY);
    draw_rectangle(
        x,
        123.0,
        470.0 * fighter.hp as f32 / MAX_HP as f32,
        18.0,
        bar_color,
    );
}

fn draw_pack_preview(grid: &PackGrid, preview: ParadigmPreview) {
    const LEFT: f32 = 64.0;
    const TOP: f32 = 207.0;
    const TILE: f32 = 48.0;

    draw_text("ARRANGED PACK (read-only)", 54.0, 184.0, 19.0, WHITE);
    for column in 0..GRID_COLS {
        draw_text(
            &column_name(column),
            LEFT + column as f32 * TILE + 16.0,
            TOP - 5.0,
            16.0,
            LIGHTGRAY,
        );
    }
    for y in 0..GRID_ROWS {
        draw_text(
            &(y + 1).to_string(),
            LEFT - 18.0,
            TOP + y as f32 * TILE + 31.0,
            16.0,
            LIGHTGRAY,
        );
        for x in 0..GRID_COLS {
            let action = grid[y][x];
            let left = LEFT + x as f32 * TILE;
            let top = TOP + y as f32 * TILE;
            draw_rectangle(left, top, TILE - 2.0, TILE - 2.0, action_color(action));
            draw_text(action.short_name(), left + 17.0, top + 32.0, 23.0, WHITE);
        }
    }
    draw_footprint(preview.d4.footprint, LEFT, TOP, TILE, GOLD);
    draw_footprint(preview.d6.footprint, LEFT, TOP, TILE, D6_OUTLINE);
    draw_text(
        "S=Strike  F=Feint  G=Guard  .=blank",
        54.0,
        410.0,
        17.0,
        LIGHTGRAY,
    );
    draw_text(
        "d4 outline = gold; d6 outline = magenta",
        54.0,
        433.0,
        16.0,
        LIGHTGRAY,
    );
}

fn draw_footprint(footprint: Footprint, left: f32, top: f32, tile: f32, color: Color) {
    draw_rectangle_lines(
        left + footprint.x as f32 * tile - 1.0,
        top + footprint.y as f32 * tile - 1.0,
        footprint.width as f32 * tile - 2.0,
        footprint.height as f32 * tile - 2.0,
        4.0,
        color,
    );
}

fn preview_line(label: &str, preview: DiePreview) -> String {
    let footprint = preview.footprint;
    format!(
        "{} {}x{} @ {}{}: S {}/{} F {}/{} G {}/{} . {}/{}",
        label,
        footprint.width,
        footprint.height,
        column_name(footprint.x),
        footprint.y + 1,
        preview.count(CombatAction::Strike),
        preview.sides,
        preview.count(CombatAction::Feint),
        preview.sides,
        preview.count(CombatAction::Guard),
        preview.sides,
        preview.count(CombatAction::Blank),
        preview.sides,
    )
}

fn column_name(column: usize) -> String {
    char::from(b'A' + column as u8).to_string()
}

fn roll_label(roll: FoeRoll) -> String {
    format!("{}({})", roll.action.name(), roll.power)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joe_roll(die_index: usize, action: CombatAction, face: u8) -> JoeRoll {
        JoeRoll {
            die_index,
            sides: if die_index == 0 { 4 } else { 6 },
            face,
            cell: (die_index, 0),
            action,
        }
    }

    fn foe_roll(action: CombatAction, power: u8) -> FoeRoll {
        FoeRoll { action, power }
    }

    #[test]
    fn optimal_footprints_and_row_major_ties_are_deterministic() {
        let mut grid = [[CombatAction::Blank; GRID_COLS]; GRID_ROWS];
        assert_eq!(
            select_footprint(&grid, 4, CombatAction::Strike),
            Footprint {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            }
        );
        assert_eq!(
            select_footprint(&grid, 6, CombatAction::Strike),
            Footprint {
                x: 0,
                y: 0,
                width: 2,
                height: 3,
            }
        );

        grid[1][1] = CombatAction::Strike;
        grid[1][2] = CombatAction::Strike;
        grid[2][1] = CombatAction::Strike;
        assert_eq!(
            select_footprint(&grid, 4, CombatAction::Strike),
            Footprint {
                x: 1,
                y: 1,
                width: 2,
                height: 2,
            }
        );

        for y in [1, 2] {
            for x in [1, 2, 3] {
                grid[y][x] = CombatAction::Strike;
            }
        }
        assert_eq!(
            select_footprint(&grid, 6, CombatAction::Strike),
            Footprint {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            }
        );
    }

    #[test]
    fn every_footprint_cell_is_one_equally_likely_face_and_counts_are_exact() {
        let bag = Backpack::new();
        let grid = grid_from_cells(&bag.combat_cells());
        for paradigm in Paradigm::ALL {
            let preview = preview_for(&grid, bag.combat_die_sides(), paradigm);
            for die in [preview.d4, preview.d6] {
                assert_eq!(
                    die.counts.iter().map(|&n| usize::from(n)).sum::<usize>(),
                    usize::from(die.sides)
                );
                let faces: Vec<_> = die.footprint.cells().collect();
                assert_eq!(faces.len(), usize::from(die.sides));
                assert_eq!(
                    faces
                        .iter()
                        .copied()
                        .collect::<std::collections::HashSet<_>>()
                        .len(),
                    faces.len()
                );
            }
        }
    }

    #[test]
    fn paradigm_orders_preferred_actions_then_breaks_ties_by_die() {
        let rolls = [
            joe_roll(0, CombatAction::Guard, 2),
            joe_roll(1, CombatAction::Strike, 5),
        ];
        let strike_order = order_rolls(rolls, Paradigm::Strike);
        assert_eq!(strike_order[0].action, CombatAction::Strike);
        assert_eq!(strike_order[0].die_index, 1);
        assert_eq!(strike_order[1].action, CombatAction::Guard);

        let tied = [
            joe_roll(1, CombatAction::Feint, 2),
            joe_roll(0, CombatAction::Feint, 3),
        ];
        let trick_order = order_rolls(tied, Paradigm::Trick);
        assert_eq!(trick_order[0].die_index, 0);
        assert_eq!(trick_order[1].die_index, 1);
    }

    #[test]
    fn joe_rolls_pair_in_order_with_the_revealed_foe_sequence() {
        let joe_rolls = order_rolls(
            [
                joe_roll(0, CombatAction::Guard, 2),
                joe_roll(1, CombatAction::Strike, 3),
            ],
            Paradigm::Strike,
        );
        let foe_rolls = [
            foe_roll(CombatAction::Feint, 2),
            foe_roll(CombatAction::Strike, 2),
        ];
        let mut joe = Fighter { hp: 18, shield: 0 };
        let mut foe = Fighter { hp: 18, shield: 0 };
        let outcomes = resolve_round(&mut joe, &mut foe, &joe_rolls, &foe_rolls);

        assert_eq!(outcomes[0].as_ref().unwrap().winner, Some(Side::Joe));
        assert_eq!(outcomes[1].as_ref().unwrap().winner, Some(Side::Joe));
        assert_eq!(foe.hp, 15);
        assert_eq!(joe.shield, 2);
    }

    #[test]
    fn blank_has_no_joe_effect_and_does_not_cancel_the_foe_action() {
        let mut joe = Fighter { hp: 18, shield: 0 };
        let mut foe = Fighter { hp: 18, shield: 0 };
        let result = resolve_matchup(
            &mut joe,
            &mut foe,
            joe_roll(0, CombatAction::Blank, 1),
            foe_roll(CombatAction::Strike, 2),
        );

        assert_eq!(result.winner, Some(Side::Foe));
        assert_eq!(joe.hp, 16);
        assert_eq!(foe.hp, 18);
    }

    #[test]
    fn ties_guard_shield_strike_absorption_and_feint_bypass_resolve_correctly() {
        let mut joe = Fighter { hp: 18, shield: 0 };
        let mut foe = Fighter { hp: 18, shield: 0 };
        let tie = resolve_matchup(
            &mut joe,
            &mut foe,
            joe_roll(0, CombatAction::Strike, 4),
            foe_roll(CombatAction::Strike, 2),
        );
        assert_eq!(tie.winner, None);
        assert_eq!(joe.hp, 18);

        resolve_matchup(
            &mut joe,
            &mut foe,
            joe_roll(0, CombatAction::Guard, 3),
            foe_roll(CombatAction::Strike, 2),
        );
        assert_eq!(joe.shield, 3);

        resolve_matchup(
            &mut joe,
            &mut foe,
            joe_roll(0, CombatAction::Feint, 1),
            foe_roll(CombatAction::Strike, 4),
        );
        assert_eq!(joe.hp, 17);
        assert_eq!(joe.shield, 0);

        foe.shield = 4;
        resolve_matchup(
            &mut joe,
            &mut foe,
            joe_roll(0, CombatAction::Feint, 2),
            foe_roll(CombatAction::Guard, 1),
        );
        assert_eq!(foe.hp, 16);
        assert_eq!(foe.shield, 4);
    }

    #[test]
    fn encounter_snapshots_arranged_pack_without_moving_items() {
        let mut bag = Backpack::new();
        bag.shift(2, 0);
        let before = bag.combat_cells();

        let encounter = CombatEncounter::new(&bag);

        assert_eq!(bag.combat_cells(), before);
        assert_eq!(encounter.grid, grid_from_cells(&before));
    }

    #[test]
    fn countdown_resolves_successive_rounds_without_input() {
        let mut encounter = CombatEncounter::new(&Backpack::new());
        encounter.update(ROUND_SECONDS / 2.0, |_| false);
        assert!(encounter.last_round.is_none());
        assert_eq!(encounter.round, 1);

        encounter.update(ROUND_SECONDS / 2.0, |_| false);
        let first = encounter.last_round.as_ref().unwrap();
        assert_eq!(first.number, 1);
        assert_eq!(first.paradigm, Paradigm::Strike);
        assert_eq!(first.foe_rolls, foe_rolls_for_round(1));
        assert!(first.results.iter().all(Option::is_some));
        assert_eq!(encounter.round, 2);
        assert_eq!(encounter.seconds_left, ROUND_SECONDS);

        encounter.update(ROUND_SECONDS, |_| false);
        let second = encounter.last_round.as_ref().unwrap();
        assert_eq!(second.number, 2);
        assert_eq!(second.foe_rolls, foe_rolls_for_round(2));
        assert_eq!(encounter.round, 3);
    }

    #[test]
    fn latest_switch_at_expiry_controls_both_dice_and_persists() {
        let mut encounter = CombatEncounter::new(&Backpack::new());
        // Disjoint solid footprints make the actions independent of the random faces.
        for row in &mut encounter.grid {
            row[..2].fill(CombatAction::Guard);
            row[2] = CombatAction::Blank;
            row[3..].fill(CombatAction::Feint);
        }
        encounter.update(ROUND_SECONDS / 2.0, |key| key == KeyCode::Key3);
        assert_eq!(encounter.paradigm, Paradigm::Brace);
        assert!(encounter.last_round.is_none());
        encounter.update(ROUND_SECONDS / 2.0, |key| key == KeyCode::Key2);
        let first = encounter.last_round.as_ref().unwrap();
        assert_eq!(first.paradigm, Paradigm::Trick);
        assert!(
            first
                .joe_rolls
                .iter()
                .all(|r| r.action == CombatAction::Feint)
        );

        encounter.update(ROUND_SECONDS, |_| false);
        assert_eq!(encounter.paradigm, Paradigm::Trick);
        encounter.update(ROUND_SECONDS / 2.0, |key| key == KeyCode::Right);
        assert_eq!(encounter.paradigm, Paradigm::Brace);
        let second = encounter.last_round.as_ref().unwrap();
        assert_eq!(second.number, 2);
        assert_eq!(second.paradigm, Paradigm::Trick);
        assert_eq!(second.foe_rolls, foe_rolls_for_round(2));

        encounter.update(ROUND_SECONDS / 2.0, |_| false);
        let third = encounter.last_round.as_ref().unwrap();
        assert_eq!(third.paradigm, Paradigm::Brace);
        assert!(
            third
                .joe_rolls
                .iter()
                .all(|r| r.action == CombatAction::Guard)
        );
    }

    fn assert_stopped(encounter: &mut CombatEncounter) {
        assert!(encounter.finished());
        let fighters = (encounter.joe, encounter.foe);
        let round = encounter.round;
        let rolls = encounter.last_round.as_ref().unwrap().joe_rolls;
        encounter.update(ROUND_SECONDS * 3.0, |key| key == KeyCode::Key2);
        assert_eq!((encounter.joe, encounter.foe), fighters);
        assert_eq!(encounter.round, round);
        assert_eq!(encounter.seconds_left, 0.0);
        assert_eq!(encounter.paradigm, Paradigm::Strike);
        assert_eq!(encounter.last_round.as_ref().unwrap().joe_rolls, rolls);
    }

    #[test]
    fn auto_battle_stops_on_win() {
        let mut encounter = CombatEncounter::new(&Backpack::new());
        encounter.grid = [[CombatAction::Strike; GRID_COLS]; GRID_ROWS];
        encounter.foe.hp = 1;
        encounter.update(ROUND_SECONDS, |_| false);
        assert_eq!(encounter.foe.hp, 0);
        assert_eq!(encounter.round, 1);
        assert_stopped(&mut encounter);
    }

    #[test]
    fn auto_battle_stops_on_loss_until_retry() {
        let mut encounter = CombatEncounter::new(&Backpack::new());
        encounter.grid = [[CombatAction::Blank; GRID_COLS]; GRID_ROWS];
        for _ in 0..7 {
            encounter.update(ROUND_SECONDS, |_| false);
        }
        assert_eq!(encounter.joe.hp, 0);
        assert_eq!(encounter.round, 7);
        assert!(encounter.last_round.as_ref().unwrap().results[1].is_none());
        assert_stopped(&mut encounter);

        encounter.update(ROUND_SECONDS, |key| key == KeyCode::R);
        assert_eq!(encounter.round, 1);
        assert_eq!(encounter.seconds_left, ROUND_SECONDS);
        assert!(encounter.last_round.is_none());
        assert_eq!(encounter.joe.hp, MAX_HP);
        assert_eq!(encounter.foe, encounter.joe);
        encounter.update(ROUND_SECONDS, |_| false);
        assert_eq!(encounter.joe.hp, MAX_HP - 4);
    }

    #[test]
    fn foe_pattern_repeats_and_reveals_two_actions_per_round() {
        let round_one = foe_rolls_for_round(1);
        let round_two = foe_rolls_for_round(2);
        let round_three = foe_rolls_for_round(3);
        let round_four = foe_rolls_for_round(4);
        assert_eq!(
            round_one.map(|roll| roll.action),
            [CombatAction::Strike, CombatAction::Feint]
        );
        assert_eq!(
            round_two.map(|roll| roll.action),
            [CombatAction::Guard, CombatAction::Strike]
        );
        assert_eq!(
            round_three.map(|roll| roll.action),
            [CombatAction::Feint, CombatAction::Guard]
        );
        assert_eq!(round_four, round_one);
    }
}
