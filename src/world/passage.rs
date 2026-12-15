use super::*;

pub(super) const FROM_TRAIL: Vec2 = Vec2::new(1010.0, 400.0);
const STAIRS: Vec2 = Vec2::new(1110.0, 400.0);
const MARK: Vec2 = Vec2::new(600.0, 400.0);
const PIP: Vec2 = Vec2::new(150.0, 400.0);
pub(super) const WALLS: [Rect; 4] = [
    Rect::new(0.0, 0.0, WORLD_W, 250.0),
    Rect::new(0.0, 550.0, WORLD_W, 250.0),
    Rect::new(450.0, 250.0, 300.0, 70.0),
    Rect::new(450.0, 480.0, 300.0, 70.0),
];

pub(super) fn prompt(joe: Vec2, story: Story) -> Prompt {
    if near(joe, STAIRS) {
        return (
            "E: Climb out to Pine Trail.",
            Action::Go(Place::Trail, trail::FROM_BELOW),
        );
    }
    let hint = match story {
        Story::Helping(Step::OpenedHatch) if near(joe, MARK) => {
            return (
                "E: Brush the dust off the paving stone.",
                Action::Advance(Step::ReadMark),
            );
        }
        Story::Helping(Step::OpenedHatch) => {
            "A gold glint in the middle of the road. Inspect the paving stone."
        }
        Story::Helping(Step::ReadMark) if near(joe, PIP) => {
            return (
                "Pip: My ankle! I can't climb out alone.    E: Help Pip back to the wagon.",
                Action::Rescue,
            );
        }
        Story::Helping(Step::ReadMark) => {
            "The scarf's split ring, carved into ancient stone. Someone is coughing to the left."
        }
        _ => "Only the split ring remains. The stairs back to Pine Trail are on the right.",
    };
    (hint, Action::None)
}

pub(super) fn draw(story: Story) {
    clear_background(Color::from_rgba(62, 67, 89, 255));
    for i in 0..20 {
        draw_rectangle_lines(i as f32 * 60.0, 350.0, 60.0, 100.0, 3.0, INK);
    }
    for wall in WALLS {
        draw_rectangle(wall.x, wall.y, wall.w, wall.h, INK);
        let edge = if wall.y < MARK.y {
            wall.bottom() - 24.0
        } else {
            wall.y
        };
        for i in 0..(wall.w / 60.0) as i32 {
            draw_rectangle(wall.x + 60.0 * i as f32, edge, 57.0, 24.0, DARKGRAY);
        }
    }
    for x in [240.0, 960.0] {
        draw_rectangle(x - 5.0, 218.0, 10.0, 28.0, BROWN);
        draw_circle(x, 210.0, 32.0, Color::new(1.0, 0.7, 0.2, 0.12));
        draw_circle(x, 210.0, 12.0, ORANGE);
        draw_circle(x, 214.0, 6.0, YELLOW);
    }
    label(STAIRS, "Pine Trail >");
    for i in 0..5 {
        draw_rectangle(
            STAIRS.x - 25.0 + i as f32 * 10.0,
            STAIRS.y - 25.0,
            7.0,
            50.0,
            LIGHTGRAY,
        );
    }
    draw_rectangle(MARK.x - 28.0, MARK.y - 28.0, 56.0, 56.0, INK);
    if story == Story::Helping(Step::OpenedHatch) {
        draw_rectangle(MARK.x - 4.0, MARK.y - 4.0, 8.0, 8.0, GOLD);
        label(MARK, "Dusty stone");
    } else {
        split_ring(MARK);
        label(MARK, "Split ring");
    }
    if story == Story::Helping(Step::ReadMark) {
        person(PIP, SKYBLUE);
        label(PIP, "Pip");
    }
}
