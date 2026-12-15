use super::*;
use crate::{Controls, can_stand, move_joe};
use KeyCode::{E, N, Y};
use Story::Helping;

// Follow the actual roads with the 20x25 Joe sprite, without a graphics context.
struct Walk {
    world: World,
    joe: Rect,
    bag: Backpack,
}

impl Walk {
    fn new() -> Self {
        let world = World::new();
        let mut joe = Rect::new(0.0, 0.0, 20.0, 25.0);
        joe.move_center_to(world.town.spawn);
        Self {
            world,
            joe,
            bag: Backpack::new(),
        }
    }

    fn to(&mut self, x: f32, y: f32) {
        for _ in 0..500 {
            let delta = vec2(x, y) - self.joe.center();
            if delta == Vec2::ZERO {
                return;
            }
            let controls = Controls {
                left: delta.x < 0.0,
                right: delta.x > 0.0,
                up: delta.y < 0.0,
                down: delta.y > 0.0,
            };
            move_joe(&mut self.joe, controls, self.world.obstacles());
        }
        panic!("Couldn't reach ({x}, {y}) from {:?}", self.joe.center());
    }

    fn press(&mut self, key: KeyCode) {
        self.world.interact(&mut self.joe, &self.bag, key);
        assert!(can_stand(&self.joe, self.world.obstacles()));
    }

    fn west(&mut self) {
        self.to(80.0, 408.0);
        self.press(E);
        assert_eq!(self.world.place, Place::Trail);
    }

    fn east(&mut self) {
        self.to(1110.0, 510.0);
        self.press(E);
        assert!(self.world.in_town());
    }

    fn hint(&self) -> &'static str {
        self.world.prompt(&self.joe, &self.bag).0
    }
}

#[test]
fn decline_gets_a_reaction_and_keeps_the_road_and_fishing_playable() {
    let mut run = Walk::new();
    assert_eq!(run.world.story.karma(), 0);
    assert!(run.hint().contains("missing"));
    run.press(N);
    assert!(run.hint().contains("twins"));
    run.press(N);
    run.press(Y);
    run.west();
    run.bag.shift(2, 0);
    run.to(620.0, 510.0);
    run.press(E);
    run.to(620.0, 260.0);
    run.to(190.0, 260.0);
    run.press(E);
    assert_eq!(run.world.place, Place::Trail);
    assert!(!run.world.story.hatch_open());
    run.to(620.0, 260.0);
    run.to(620.0, 510.0);
    run.east();
    run.to(930.0, 408.0);
    run.press(E);
    assert!(run.world.town.pearl_found);
    assert_eq!(run.world.story, Story::Declined);
    assert_eq!(run.world.story.karma(), -1);
}

#[test]
fn only_the_driver_takes_a_choice_and_tracks_cannot_be_skipped() {
    let mut run = Walk::new();
    run.west();
    run.press(Y);
    run.press(N);
    run.east();
    run.press(Y);
    assert_eq!(run.world.story, Story::Undecided);
    run.to(470.0, 408.0);
    run.press(Y);
    run.press(N);
    run.west();
    run.bag.shift(2, 0);
    run.to(620.0, 510.0);
    run.to(620.0, 260.0);
    run.to(190.0, 260.0);
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::FollowingTracks));
    assert_eq!(run.world.place, Place::Trail);
}

#[test]
fn town_detour_keeps_the_pearl_pack_and_trail_progress_independent() {
    let mut run = Walk::new();
    run.press(Y);
    run.west();
    run.to(620.0, 510.0);
    run.press(E);
    run.east();
    run.to(930.0, 408.0);
    run.bag.shift(2, 0);
    assert!(run.hint().contains("fish"));
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::FoundScarf));
    run.west();
    run.to(620.0, 510.0);
    run.to(620.0, 260.0);
    run.to(190.0, 260.0);
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::OpenedHatch));
    assert!(run.world.town.pearl_found);
    assert!(run.bag.linked());
}

#[test]
fn rescue_uses_the_live_pack_and_the_mark_then_returns_to_the_driver() {
    let mut run = Walk::new();
    run.press(Y);
    assert_eq!(run.world.story.karma(), 1);
    run.west();
    run.to(620.0, 510.0);
    run.press(E);
    run.to(620.0, 260.0);
    run.to(190.0, 260.0);
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::FoundScarf));
    assert!(run.hint().contains("Hook + Line"));
    run.bag.shift(1, 0);
    run.bag.shift(1, 0);
    let cells = run.bag.combat_cells();
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::OpenedHatch));
    assert_eq!(run.bag.combat_cells(), cells);
    run.press(E);
    assert_eq!(run.world.place, Place::Passage);
    run.to(180.0, 400.0);
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::OpenedHatch));
    run.to(630.0, 400.0);
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::ReadMark));
    assert!(run.hint().contains("split ring"));

    // Even a pack change underground can't close the way out or erase progress.
    run.bag.shift(-1, 0);
    assert!(!run.bag.linked());
    run.to(1080.0, 400.0);
    run.press(E);
    assert_eq!(run.world.place, Place::Trail);
    run.to(190.0, 260.0);
    run.press(E);
    assert_eq!(run.world.place, Place::Passage);
    assert_eq!(run.world.story, Helping(Step::ReadMark));
    run.to(180.0, 400.0);
    run.press(E);
    assert!(run.world.in_town());
    assert!(run.hint().contains("Pip's safe"));
    assert!(run.hint().contains("Who carved"));
    run.press(N);
    run.press(E);
    assert_eq!(run.world.story, Helping(Step::Rescued));
    assert_eq!(run.world.story.karma(), 1);
    assert!(!run.world.town.pearl_found);
}
