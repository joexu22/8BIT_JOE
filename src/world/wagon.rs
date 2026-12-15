//! A stop on the existing town's west road, not a second copy of town.
use super::*;

pub(super) const CART: Rect = Rect::new(360.0, 286.0, 116.0, 66.0);
pub(super) const FROM_TRAIL: Vec2 = Vec2::new(140.0, 408.0);
const DRIVER: Vec2 = Vec2::new(510.0, 408.0);
const WEST: Vec2 = Vec2::new(50.0, 408.0);

pub(super) fn prompt(joe: Vec2, story: Story) -> Prompt {
    if near(joe, WEST) {
        return (
            "E: Take the west road to Pine Trail.",
            Action::Go(Place::Trail, trail::FROM_TOWN),
        );
    }
    if near(joe, DRIVER) {
        match story {
            Story::Undecided => {
                return (
                    "Driver: A traveler named Pip is missing! Blue scarf, split ring.  Y: Help  N: Decline",
                    Action::Ask,
                );
            }
            Story::Declined => {
                return (
                    "Driver: I'll send the twins to look. Safe travels, Joe.  Town and trail are open.",
                    Action::None,
                );
            }
            Story::Helping(Step::Rescued) => {
                return (
                    "Pip's safe!  Pip: I designed that ring today. Who carved it into the ancient road?",
                    Action::None,
                );
            }
            _ => {}
        }
    }
    let hint = match story {
        Story::Undecided => "Talk to the driver beside the wagon in the plaza.",
        Story::Declined => {
            "The twins are searching. Explore town, fish at the east pond or take the west road."
        }
        Story::Helping(Step::FollowingTracks) => {
            "Driver: Those are Pip's boot prints! Follow them left to Pine Trail."
        }
        Story::Helping(Step::Rescued) => {
            "Pip is safe at the wagon. Who carved the split ring into the old road?"
        }
        Story::Helping(_) => "Take the west road back to the buried hatch on Pine Trail.",
    };
    (hint, Action::None)
}

pub(super) fn draw(story: Story) {
    let (x, y) = (CART.x, CART.y);
    draw_rectangle(x, y, CART.w, CART.h, BROWN);
    draw_rectangle(x, y, CART.w, 41.0, BEIGE);
    for dx in [8.0, 52.0, 96.0] {
        draw_rectangle(x + dx, y, 12.0, 41.0, MAROON);
    }
    for dx in [22.0, 94.0] {
        draw_circle(x + dx, CART.bottom(), 13.0, INK);
        draw_circle(x + dx, CART.bottom(), 6.0, BROWN);
    }
    person(DRIVER, MAROON);
    label(DRIVER, "Driver");
    if story == Story::Helping(Step::Rescued) {
        person(vec2(450.0, 413.0), SKYBLUE);
    } else if let Story::Helping(_) = story {
        for i in 0..11 {
            draw_rectangle(
                438.0 - i as f32 * 32.0,
                400.0 + (i % 2) as f32 * 12.0,
                12.0,
                6.0,
                BROWN,
            );
        }
    }
    label(WEST, "< Pine Trail");
    draw_text("<<", WEST.x - 18.0, WEST.y + 8.0, 32.0, INK);
}
