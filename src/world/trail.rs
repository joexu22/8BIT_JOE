use super::*;

pub(super) const FROM_TOWN: Vec2 = Vec2::new(1040.0, 510.0);
pub(super) const FROM_BELOW: Vec2 = Vec2::new(260.0, 260.0);
const EAST: Vec2 = Vec2::new(1140.0, 510.0);
const SCARF: Vec2 = Vec2::new(620.0, 510.0);
const HATCH: Vec2 = Vec2::new(160.0, 260.0);

// Forest banks leave a bend in the trail at the snagged scarf.
pub(super) const BANKS: [Rect; 4] = [
    Rect::new(0.0, 0.0, WORLD_W, 150.0),
    Rect::new(750.0, 150.0, 450.0, 250.0),
    Rect::new(0.0, 370.0, 490.0, 250.0),
    Rect::new(0.0, 620.0, WORLD_W, 180.0),
];

pub(super) fn prompt(joe: Vec2, story: Story, linked: bool) -> Prompt {
    if near(joe, EAST) {
        return (
            "E: Return to the wagon stop.",
            Action::Go(Place::Town, wagon::FROM_TRAIL),
        );
    }
    if near(joe, HATCH) && story.hatch_open() {
        return (
            "E: Descend to the old road.",
            Action::Go(Place::Passage, passage::FROM_TRAIL),
        );
    }
    let hint = match story {
        Story::Undecided => {
            "A buried hatch. The wagon driver in town may know more. Return east (right)."
        }
        Story::Declined => {
            "The wagon crew has taken up the search. Take the east path back to town."
        }
        Story::Helping(Step::FollowingTracks) if near(joe, SCARF) => {
            return (
                "A scrap of blue wool caught on a thorn.    E: Examine it.",
                Action::Advance(Step::FoundScarf),
            );
        }
        Story::Helping(Step::FollowingTracks) => {
            "Follow the boot prints to the blue cloth at the bend."
        }
        Story::Helping(Step::FoundScarf) if near(joe, HATCH) && linked => {
            return (
                "E: Catch the buried hatch's iron loop with Hook + Line and pull.",
                Action::Advance(Step::OpenedHatch),
            );
        }
        Story::Helping(Step::FoundScarf) if near(joe, HATCH) => {
            "B: Link Hook + Line edge to edge (start: Hook right twice). B: Close. E: Pull."
        }
        Story::Helping(Step::FoundScarf) => {
            "Pip's split ring! The prints turn north (up), then left to a buried hatch."
        }
        Story::Helping(_) => "The hatch is open in the northwest. Town is east.",
    };
    (hint, Action::None)
}

pub(super) fn draw(story: Story) {
    clear_background(Color::from_rgba(117, 155, 104, 255));
    for bank in BANKS {
        draw_rectangle(bank.x, bank.y, bank.w, bank.h, crate::TREE_DARK);
        for row in 0..(bank.h / 60.0) as i32 {
            for col in 0..(bank.w / 60.0) as i32 {
                let x = bank.x + 30.0 + col as f32 * 60.0;
                let y = bank.y + 55.0 + row as f32 * 60.0;
                draw_rectangle(x - 5.0, y - 16.0, 10.0, 16.0, BROWN);
                draw_triangle(
                    vec2(x, y - 54.0),
                    vec2(x - 24.0, y - 10.0),
                    vec2(x + 24.0, y - 10.0),
                    crate::TREE_COLOR,
                );
            }
        }
    }
    for (a, b) in [
        (EAST, SCARF),
        (SCARF, vec2(SCARF.x, HATCH.y)),
        (vec2(SCARF.x, HATCH.y), HATCH),
    ] {
        draw_line(a.x, a.y, b.x, b.y, 100.0, crate::PATH_COLOR);
        let stride = (b - a).normalize() * 30.0;
        for i in 1..(a.distance(b) / 30.0) as i32 {
            let foot =
                a + stride * i as f32 + stride.perp() * if i % 2 == 0 { 0.22 } else { -0.22 };
            draw_line(
                foot.x,
                foot.y,
                foot.x + stride.x * 0.42,
                foot.y + stride.y * 0.42,
                6.0,
                BROWN,
            );
        }
    }
    label(EAST, "Town >");
    draw_text(">>", EAST.x - 16.0, EAST.y + 8.0, 32.0, INK);
    draw_rectangle(SCARF.x - 22.0, SCARF.y - 19.0, 44.0, 38.0, BLUE);
    split_ring(SCARF);
    label(SCARF, "Blue cloth");
    draw_rectangle(HATCH.x - 34.0, HATCH.y - 24.0, 68.0, 48.0, INK);
    if story.hatch_open() {
        for i in 0..4 {
            draw_rectangle(
                HATCH.x - 25.0,
                HATCH.y - 20.0 + i as f32 * 9.0,
                50.0,
                4.0,
                GRAY,
            );
        }
        label(HATCH, "Old road");
    } else {
        draw_rectangle_lines(HATCH.x - 34.0, HATCH.y - 24.0, 68.0, 48.0, 8.0, BROWN);
        draw_circle_lines(HATCH.x, HATCH.y, 9.0, 4.0, LIGHTGRAY);
        label(HATCH, "Buried hatch");
    }
}
