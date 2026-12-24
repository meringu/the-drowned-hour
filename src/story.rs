//! The story: the clock, what is so in this hour, what is kept from hour to hour, and the steps a talk is made of. What
//! people say is in `story/people.rs`, what things are in `story/things.rs`, what happens at which minute in `story/clock.rs`,
//! what the notebook holds in `story/facts.rs`, and how it ends in `story/ending.rs`.

mod clock;
mod ending;
mod facts;
mod hints;
mod people;
mod things;

pub use ending::ENDINGS;
pub use facts::{FACTS, Fact, SECTIONS, fact};
#[cfg(test)]
pub use hints::questions;
pub use people::name;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The minute (past eleven) you step off the bus.
pub const START: i32 = 2;
/// The minute by which the sluice must be open.
pub const LAST_CHANCE: i32 = 40;
/// The minute the dam goes.
pub const BREAKS: i32 = 58;

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Story {
    pub map: String,
    /// Your position (the sprite's centre).
    pub position: [f32; 2],
    /// How many hours have gone before this one.
    pub hour: u32,
    /// Minutes past eleven.
    pub now: i32,
    /// What is so in this hour. Gone at midnight.
    pub flags: BTreeSet<String>,
    /// What is kept from hour to hour, because you remember it.
    pub ever: BTreeSet<String>,
    /// The notebook, in the order things were learned.
    pub facts: Vec<String>,
    /// Facts not looked at yet.
    pub fresh: BTreeSet<String>,
    /// Lines heard before (a hash of each): they can be skipped.
    pub heard: BTreeSet<u32>,
    /// How many hints have been read, by the question they are about.
    pub hints: BTreeMap<String, usize>,
}

impl Default for Story {
    fn default() -> Self {
        let spawn = crate::map::get("square").spawn;
        Self {
            map: "square".into(),
            position: [spawn[0], spawn[1] + crate::player::FEET_ABOVE],
            hour: 0,
            now: START,
            flags: BTreeSet::new(),
            ever: BTreeSet::new(),
            facts: vec![],
            fresh: BTreeSet::new(),
            heard: BTreeSet::new(),
            hints: BTreeMap::new(),
        }
    }
}

/// An answer to pick.
#[derive(Clone)]
pub struct Answer {
    pub label: String,
    /// Picked before, in this hour or another: drawn dimmer.
    pub old: bool,
    pub then: Vec<Step>,
}

/// One beat of a conversation.
#[derive(Clone)]
pub enum Step {
    /// A line: who says it ("" for the narrator) and what.
    Say(&'static str, String),
    Choose(Vec<Answer>),
    /// So in this hour.
    Set(&'static str),
    Unset(&'static str),
    /// So from now on.
    Ever(String),
    /// Into the notebook.
    Learn(&'static str),
    /// Minutes go by, and what happens in them happens.
    Pass(i32),
    /// What can be said to someone, if they are still here.
    Menu(&'static str),
    /// Open the notebook to use something from it on someone.
    Pick(&'static str),
    /// Lines decided when they're reached.
    Then(fn(&Story) -> Vec<Step>),
    /// Someone moved: place the map's people again.
    Recast,
    /// Go through a door of the map you are on, and take the time it takes.
    Walk(String),
    /// A full-screen picture behind the talk box, until the next one or the end of the talk ("" clears it).
    Flash(&'static str),
    /// It is eleven o'clock again.
    Again,
    /// The end of the story, one of `ENDINGS`.
    End(&'static str),
}

/// What applying a step did, for whoever plays it (`Story::apply`).
#[derive(Default)]
pub struct Applied {
    pub note: Option<String>,
    /// Steps to play next, before the rest.
    pub then: Vec<Step>,
    /// What was still to come is forgotten: the water is here.
    pub cut: bool,
    pub recast: bool,
    /// Go to this map, feet here.
    pub goto: Option<(String, Vec2)>,
    pub flash: Option<&'static str>,
    pub pick: Option<&'static str>,
    pub ending: Option<&'static str>,
}

pub(crate) fn say(who: &'static str, text: &str) -> Step {
    Step::Say(who, text.to_string())
}

pub(crate) fn line(text: &str) -> Step {
    Step::Say("", text.to_string())
}

pub(crate) fn answer(label: &str, then: Vec<Step>) -> Answer {
    Answer { label: label.to_string(), old: false, then }
}

/// A line's hash, for `Story::heard`.
pub fn mark(who: &str, text: &str) -> u32 {
    who.bytes().chain([0]).chain(text.bytes()).fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

impl Story {
    /// So in this hour.
    pub fn is(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }

    /// Kept from hour to hour.
    pub fn knows(&self, what: &str) -> bool {
        self.ever.contains(what)
    }

    /// In the notebook.
    pub fn has(&self, fact: &str) -> bool {
        self.facts.iter().any(|f| f == fact)
    }

    pub fn first_hour(&self) -> bool {
        self.hour == 0
    }

    /// The clock, as it is written.
    pub fn time(&self) -> String {
        clock(self.now)
    }

    /// Whether a line has been heard in an earlier hour or earlier in this one.
    pub fn old_line(&self, who: &str, text: &str) -> bool {
        self.heard.contains(&mark(who, text))
    }

    pub fn apply(&mut self, step: Step) -> Applied {
        let mut done = Applied::default();
        match step {
            Step::Say(..) | Step::Choose(_) => unreachable!("the talk shows these"),
            Step::Set(f) => {
                self.flags.insert(f.into());
            }
            Step::Unset(f) => {
                self.flags.remove(f);
            }
            Step::Ever(f) => {
                self.ever.insert(f);
            }
            Step::Learn(id) => {
                let f = fact(id).unwrap_or_else(|| panic!("no fact {id}"));
                if !self.has(id) {
                    self.facts.push(id.into());
                    self.fresh.insert(id.into());
                    done.note = Some(format!("Notebook: {}", f.title));
                }
            }
            Step::Pass(minutes) => {
                let map = self.map.clone();
                let from = self.now;
                self.now += minutes;
                done.then = self.meanwhile(&map, from + 1, self.now);
                done.cut = self.flooded();
                done.recast = true;
            }
            Step::Menu(who) => {
                if self.here(who) {
                    done.then = self.menu(who);
                }
            }
            Step::Pick(who) => done.pick = Some(who),
            Step::Then(f) => done.then = f(self),
            Step::Recast => done.recast = true,
            Step::Walk(door) => {
                let exit = crate::map::get(&self.map).exits.iter().find(|e| e.door == door).expect("a door to walk to");
                let (to, arrive) = (exit.to.clone(), Vec2::from_array(exit.arrive.expect("arrive")));
                done.then = self.walk(&door, &to);
                done.cut = self.flooded();
                done.goto = Some((to, arrive));
            }
            Step::Flash(p) => done.flash = Some(p),
            Step::Again => {
                done.goto = Some(self.again());
                done.flash = Some("");
                done.then = self.morning();
            }
            Step::End(id) => {
                self.ever.insert(format!("seen_{id}"));
                done.goto = Some(self.again());
                done.ending = Some(id);
            }
        }
        done
    }

    /// The hour starts over: only what you know is kept. Gives where you are now, map and feet, to be put there.
    fn again(&mut self) -> (String, Vec2) {
        // whoever else remembers has seen the sluice opened, and will see to it that it isn't again
        if self.knows("opened") {
            self.ever.insert("crossed".into());
        }
        self.hour += 1;
        self.now = START;
        self.flags.clear();
        self.map = "square".into();
        let spawn = crate::map::get("square").spawn;
        self.position = [spawn[0], spawn[1] + crate::player::FEET_ABOVE];
        (self.map.clone(), Vec2::from_array(spawn))
    }

    /// Whether you are being worked against in this hour.
    pub fn crossed(&self) -> bool {
        self.knows("crossed")
    }

    /// Whether Wren walks with you here.
    pub fn along(&self, _map: &str) -> bool {
        self.is("along")
    }

    /// Go through a door to `to`: the minutes it takes, then what there is to see on arriving.
    fn walk(&mut self, door: &str, to: &str) -> Vec<Step> {
        self.now += minutes(door);
        self.map = to.to_string();
        if self.flooded() {
            return self.water();
        }
        let mut steps = self.arrive(to);
        steps.extend(self.meanwhile(to, self.now, self.now));
        steps
    }

    /// What a tap on a door does: where you go, or why you don't, or how long it would take.
    pub fn door(&self, door: &str) -> Vec<Step> {
        if let Some(shut) = self.shut(door) {
            return shut;
        }
        let m = minutes(door);
        if m < 3 {
            return vec![Step::Walk(door.to_string())];
        }
        vec![Step::Choose(vec![
            answer(&format!("{} ({m} minutes)", way(door)), vec![Step::Walk(door.to_string())]),
            answer("Stay here", vec![]),
        ])]
    }

    /// Wait: a minute, five, or for something to change here.
    pub fn wait(&self) -> Vec<Step> {
        if self.first_hour() {
            return vec![line("It's late, and it's wet. The inn has its lights on.")];
        }
        let quarter = (self.now / 15 + 1) * 15;
        let mut out = vec![answer("Wait 1 minute", vec![Step::Pass(1)]), answer("Wait 5 minutes", vec![Step::Pass(5)])];
        if quarter < BREAKS {
            out.push(answer(&format!("Wait until {}", clock(quarter)), vec![Step::Pass(quarter - self.now)]));
        }
        out.push(answer(
            "Let the hour run out",
            vec![Step::Choose(vec![answer("Back to eleven o'clock", self.water()), answer("Not yet", vec![])])],
        ));
        out.push(answer("Don't wait", vec![]));
        vec![Step::Choose(out)]
    }
}

/// Minutes past eleven as a clock shows them.
pub fn clock(now: i32) -> String {
    if now >= 60 { "12:00".into() } else { format!("11:{now:02}") }
}

/// How long a way takes. The two sides of a door take the same.
pub fn minutes(door: &str) -> i32 {
    match door {
        "inn" | "post" | "police" | "tower" | "lane" | "surgery" | "police_back" => 1,
        "mill_road" => 6,
        "bank_walk" | "bank_foot" => 4,
        "allotments" | "race" => 5,
        "steps" => 3,
        "office" | "cottage" | "gallery" | "stairs" => 0,
        _ => panic!("no such door: {door}"),
    }
}

/// What a long way is called before you set out on it.
fn way(door: &str) -> &'static str {
    match door {
        "mill_road" => "Take the mill road",
        "bank_walk" | "bank_foot" => "Take the bank walk",
        "allotments" => "Go over the allotments",
        "race" => "Follow the mill race",
        _ => "Climb the steps",
    }
}

#[cfg(test)]
pub(crate) mod tests;
