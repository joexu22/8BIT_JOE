//! One provisional, session-only story shared by three walkable screens.
mod passage;
mod trail;
mod wagon;

use crate::{Backpack, Rect, Town, WORLD_H, WORLD_W};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Town,
    Trail,
    Passage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Story {
    Undecided,
    Declined,
    Helping(Step),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    FollowingTracks,
    FoundScarf,
    OpenedHatch,
    ReadMark,
    Rescued,
}

impl Story {
    // Trial values for this choice only. Revisiting a screen can't award them again.
    fn karma(self) -> i8 {
        match self {
            Self::Undecided => 0,
            Self::Declined => -1,
            Self::Helping(_) => 1,
        }
    }

    fn hatch_open(self) -> bool {
        matches!(
            self,
            Self::Helping(Step::OpenedHatch | Step::ReadMark | Step::Rescued)
        )
    }
}

// A location supplies both the prompt and the one action available there.
type Prompt = (&'static str, Action);
enum Action {
    None,
    Ask,
    Fish,
    Advance(Step),
    Go(Place, Vec2),
    Rescue,
}

pub struct World {
    pub town: Town,
    place: Place,
    story: Story,
}

impl World {
    pub fn new() -> Self {
        let mut town = Town::new();
        town.obstacles.push(wagon::CART);
        Self {
            town,
            place: Place::Town,
            story: Story::Undecided,
        }
    }

    pub fn in_town(&self) -> bool {
        self.place == Place::Town
    }

    pub fn obstacles(&self) -> &[Rect] {
        match self.place {
            Place::Town => &self.town.obstacles,
            Place::Trail => &trail::BANKS,
            Place::Passage => &passage::WALLS,
        }
    }

    fn prompt(&self, joe: &Rect, bag: &Backpack) -> Prompt {
        match self.place {
            Place::Town if self.town.near_pond(joe) => {
                (self.town.pond_hint(joe, bag).1, Action::Fish)
            }
            Place::Town => wagon::prompt(joe.center(), self.story),
            Place::Trail => trail::prompt(joe.center(), self.story, bag.linked()),
            Place::Passage => passage::prompt(joe.center(), self.story),
        }
    }

    pub fn interact(&mut self, joe: &mut Rect, bag: &Backpack, key: KeyCode) {
        match (self.prompt(joe, bag).1, key) {
            (Action::Fish, KeyCode::E) => self.town.fish(joe, bag),
            (Action::Ask, KeyCode::Y) => self.story = Story::Helping(Step::FollowingTracks),
            (Action::Ask, KeyCode::N) => self.story = Story::Declined,
            (Action::Advance(step), KeyCode::E) => self.story = Story::Helping(step),
            (Action::Go(place, arrival), KeyCode::E) => {
                self.place = place;
                joe.move_center_to(arrival);
            }
            (Action::Rescue, KeyCode::E) => {
                self.story = Story::Helping(Step::Rescued);
                self.place = Place::Town;
                joe.move_center_to(self.town.spawn);
            }
            _ => {}
        }
    }

    pub fn draw(&self) {
        match self.place {
            Place::Town => {
                self.town.draw();
                wagon::draw(self.story);
            }
            Place::Trail => trail::draw(self.story),
            Place::Passage => passage::draw(self.story),
        }
    }

    pub fn draw_hints(&self, joe: &Rect, bag: &Backpack) {
        let name = match self.place {
            Place::Town => "WAGON STOP",
            Place::Trail => "PINE TRAIL",
            Place::Passage => "OLD ROAD",
        };
        let y = if joe.bottom() > WORLD_H - 76.0 {
            0.0
        } else {
            WORLD_H - 68.0
        };
        draw_rectangle(0.0, y, WORLD_W, 68.0, INK);
        let status = format!("{name}   /   Karma {:+}", self.story.karma());
        draw_text(&status, 16.0, y + 25.0, 21.0, GOLD);
        draw_text(
            "Arrows: move   E: interact   B: bag   Q/Esc: quit",
            320.0,
            y + 25.0,
            20.0,
            WHITE,
        );
        if self.in_town() {
            draw_text("C: encounter", 1020.0, y + 25.0, 20.0, WHITE);
            self.town.draw_pond_hint(joe, bag);
        }
        let hint = self.prompt(joe, bag).0;
        draw_text(hint, 16.0, y + 54.0, 22.0, WHITE);
    }
}

const INK: Color = Color::new(0.09, 0.13, 0.19, 1.0);

fn near(joe: Vec2, point: Vec2) -> bool {
    joe.distance(point) <= 70.0
}

fn label(point: Vec2, text: &str) {
    let width = measure_text(text, None, 20, 1.0).width;
    let x = (point.x - width / 2.0).clamp(6.0, WORLD_W - width - 6.0);
    draw_rectangle(x - 5.0, point.y - 54.0, width + 10.0, 24.0, INK);
    draw_text(text, x, point.y - 36.0, 20.0, GOLD);
}

fn person(p: Vec2, coat: Color) {
    draw_rectangle(p.x - 10.0, p.y - 6.0, 20.0, 20.0, INK);
    draw_rectangle(p.x - 8.0, p.y - 5.0, 16.0, 15.0, coat);
    draw_rectangle(p.x - 7.0, p.y - 19.0, 14.0, 14.0, BEIGE);
    draw_rectangle(p.x - 10.0, p.y - 22.0, 20.0, 6.0, coat);
    for x in [-4.0, 2.0] {
        draw_rectangle(p.x + x, p.y - 13.0, 2.0, 3.0, INK);
    }
}

fn split_ring(p: Vec2) {
    draw_circle_lines(p.x, p.y, 12.0, 4.0, GOLD);
    draw_rectangle(p.x - 3.0, p.y - 14.0, 6.0, 28.0, INK);
}

#[cfg(test)]
mod tests;
