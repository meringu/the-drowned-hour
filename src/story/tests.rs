//! The story played without a screen: steps applied one by one, answers picked by their labels, the way the talk box would.

use super::*;
use crate::live::{Act, Acts};
use std::collections::VecDeque;

/// A play-through: where things stand, and everything heard on the way.
struct Play {
    s: Story,
    queue: VecDeque<Step>,
    choice: Option<Vec<Answer>>,
    pick: Option<&'static str>,
    ending: Option<&'static str>,
    lines: Vec<(&'static str, String)>,
    /// What was done, for the same again through the screen (src/live.rs).
    acts: Acts,
}

impl Play {
    fn new() -> Self {
        let mut p = Play { s: Story::default(), queue: VecDeque::new(), choice: None, pick: None, ending: None, lines: vec![], acts: vec![] };
        p.run(p.s.resume());
        p
    }

    /// The second hour, with the first one behind you.
    fn second_hour() -> Self {
        let mut p = Play::new();
        p.go("inn").talk("nell");
        assert_eq!((p.s.hour, p.s.now, p.s.map.as_str()), (1, START, "square"));
        p
    }

    fn run(&mut self, steps: Vec<Step>) -> &mut Self {
        assert!(self.choice.is_none() && self.pick.is_none(), "still choosing");
        self.queue = steps.into();
        self.on()
    }

    fn on(&mut self) -> &mut Self {
        while let Some(step) = self.queue.pop_front() {
            match step {
                Step::Say(who, text) => self.lines.push((who, text)),
                Step::Choose(a) => {
                    self.choice = Some(a);
                    return self;
                }
                step => {
                    let done = self.s.apply(step);
                    if done.cut {
                        self.queue.clear();
                    }
                    if let Some(who) = done.pick {
                        self.queue.clear();
                        self.pick = Some(who);
                    }
                    if let Some(e) = done.ending {
                        self.queue.clear();
                        self.ending = Some(e);
                    }
                    for s in done.then.into_iter().rev() {
                        self.queue.push_front(s);
                    }
                }
            }
        }
        self
    }

    /// Note what was just done and where it leaves you.
    fn did(&mut self, act: Act) -> &mut Self {
        self.acts.push((act, (self.s.hour, self.s.now, self.s.map.clone())));
        self
    }

    fn choose(&mut self, label: &str) -> &mut Self {
        let mut all = self.choice.take().unwrap_or_else(|| panic!("nothing to choose {label:?} from"));
        let i = all.iter().position(|a| a.label.contains(label));
        let i = i.unwrap_or_else(|| panic!("no {label:?} in {:?} at {}", all.iter().map(|a| &a.label).collect::<Vec<_>>(), self.s.time()));
        let picked = all.swap_remove(i);
        for s in picked.then.into_iter().rev() {
            self.queue.push_front(s);
        }
        self.on().did(Act::Choose(picked.label))
    }

    fn done(&mut self) -> &mut Self {
        self.choose("Good night")
    }

    fn go(&mut self, door: &str) -> &mut Self {
        let from = self.s.map.clone();
        assert!(crate::map::get(&from).exits.iter().any(|e| e.door == door), "{from} has no door {door}");
        self.run(self.s.door(door)).did(Act::Go(door.into()));
        if self.choice.as_ref().is_some_and(|c| c[0].label.contains("minutes)")) {
            self.choose("minutes)");
        }
        self
    }

    fn talk(&mut self, spot: &str) -> &mut Self {
        assert!(spot == "wren" && self.s.is("along") || self.s.present(&self.s.map, spot), "{spot} isn't on {} at {}", self.s.map, self.s.time());
        self.run(self.s.talk(spot)).did(Act::Talk(spot.into()))
    }

    fn look(&mut self, thing: &str) -> &mut Self {
        assert!(crate::map::get(&self.s.map).things.iter().any(|t| t.name == thing), "no {thing} on {}", self.s.map);
        assert!(self.s.tappable(thing), "{thing} isn't there at {}", self.s.time());
        self.run(self.s.look(thing)).did(Act::Look(thing.into()))
    }

    /// Use something from the notebook on whoever it is open for.
    fn show(&mut self, id: &str) -> &mut Self {
        if self.pick.is_none() {
            self.choose("Use the notebook");
        }
        assert!(self.s.has(id), "{id} isn't in the notebook");
        let who = self.pick.take().expect("the notebook is open");
        self.run(self.s.show(who, id)).did(Act::Show(id.into()))
    }

    fn until(&mut self, minute: i32) -> &mut Self {
        assert!(self.s.now <= minute, "it is {} already", self.s.time());
        self.run(vec![Step::Pass(minute - self.s.now)]).did(Act::Until(minute))
    }

    /// Let the hour run out.
    fn drown(&mut self) -> &mut Self {
        let hour = self.s.hour;
        self.run(self.s.wait()).did(Act::Wait).choose("run out").choose("Back to");
        assert_eq!(self.s.hour, hour + 1);
        self
    }

    fn learned(&self, facts: &[&str]) {
        for f in facts {
            assert!(self.s.has(f), "{f} isn't in the notebook: {:?}", self.s.facts);
        }
    }
}

/// Everything there is to find before the sluice is opened for the first time, up to opening it.
fn first_opening() -> Play {
    let mut p = Play::second_hour();
    // Fenn, by the bank walk
    p.go("bank_walk").go("bank_foot").go("steps");
    assert_eq!(p.s.now, 13, "eleven minutes from the square");
    p.talk("fenn").choose("let some water").choose("Where's the handle").choose("Why would he").choose("all this water").done();
    p.learned(&["sluice", "safe", "cellar", "overflow"]);
    assert_eq!(p.s.question().id, "safe");
    p.drown();
    // the safe's numbers, through the window
    p.go("mill_road").until(10).learned(&["code"]);
    assert_eq!(p.s.question().id, "open");
    // and the same night: the safe once he has gone, the race path, Fenn, the key, the lever
    p.until(14).go("office").look("safe").choose("Turn 7");
    assert!(p.s.is("handle"));
    p.learned(&["repair"]);
    p.go("office").go("race").go("steps").talk("fenn").choose("Here's the handle").done();
    p.go("steps").go("cottage").look("key").go("cottage").go("gallery").look("crack").look("lever");
    assert!(p.s.is("open") && p.s.now <= LAST_CHANCE, "open at {}", p.s.time());
    p
}

/// The hour after: somebody works against you.
fn crossed() -> Play {
    let mut p = first_opening();
    p.drown();
    assert!(p.s.crossed());
    p.learned(&["opened"]);
    p
}

/// Every proof, and what the endings need.
fn everything() -> Play {
    let mut p = crossed();
    assert_eq!(p.s.question().id, "why");
    // the police station: the note comes by the back door
    p.go("police").look("prints").look("note").choose("Leave it").until(6);
    p.learned(&["prints", "note", "swept"]);
    p.drown();
    p.until(5).learned(&["crossing"]);
    p.go("post").talk("ivy").choose("go by").done();
    p.until(20).learned(&["wire", "sending"]);
    p.drown();
    // Wren
    p.talk("wren").choose("The dam breaks").show("button").choose("Come with me").choose("Church Lane").choose("What's Dr Hale").choose("quickest way").done();
    p.learned(&["backs"]);
    // the surgery, while he is out
    p.go("lane").go("surgery").look("desk").choose("Go through").until(15).go("stairs").talk("pearl");
    p.choose("Where's the doctor").choose("reading").choose("a watch").done().look("book");
    p.learned(&["letter", "out", "watch", "book"]);
    p.go("stairs").until(35).look("umbrella_stand").look("coat").talk("doctor").choose("out tonight").choose("read to her").choose("your wife").done();
    p.learned(&["rib", "coat", "denies", "ending", "ill"]);
    p.drown();
    // the mill, from the yard and the office: robbed
    p.go("mill_road").until(11).learned(&["shape"]);
    p.until(14).go("office").look("safe").learned(&["empty"]);
    p.go("office").go("race").go("steps").until(22).talk("fenn").choose("with the sluice open").choose("splash").done();
    p.learned(&["splash", "race"]);
    p.drown();
    // the tower, the inn and the bank walk
    p.go("tower").talk("tamblin_ladder").look("ledger").choose("Read").until(15).talk("tamblin").choose("bell come").choose("this watch").choose("other one").done();
    p.learned(&["ladder", "ledger", "bell", "two"]);
    p.drown();
    p.go("inn").talk("driver").choose("train").done().talk("nell").choose("clockmaker").done();
    p.go("inn").go("bank_walk").talk("sedge").choose("listening").choose("Did the bell").done().until(29);
    p.learned(&["cutting", "bill", "sexton", "passed"]);
    p.drown();
    p.go("post").until(6).talk("ivy").choose("Salt Road").done().learned(&["new"]);
    p.drown();
    p
}

/// To the gallery's door in the last hour, with the handle fitted.
fn at_the_door(mut p: Play) -> Play {
    p.go("mill_road").go("office").talk("crake").choose("cellar is flooding");
    if p.choice.is_some() {
        p.done();
    }
    p.look("safe").choose("Turn 7");
    assert!(p.s.is("handle") && !p.s.robbed(), "too late, at {}", p.s.time());
    p.go("office").go("race").go("steps").talk("fenn").choose("Here's the handle").done().go("steps");
    p.go("gallery").choose("Dr Hale");
    p
}

/// Three proofs through the door, and in.
fn inside(p: Play) -> Play {
    let mut p = at_the_door(p);
    p.show("rib").show("watch").show("out");
    assert!(p.s.map == "gallery" && p.s.now <= LAST_CHANCE, "on {} at {}", p.s.map, p.s.time());
    p
}

/// Everything there is to do, down to one of the endings.
pub fn script(ending: &str) -> Acts {
    let mut p = inside(everything());
    match ending {
        "midnight" => p.choose("pull the lever"),
        "hour" => p.choose("Leave the lever"),
        _ => p.show("wire").show("overflow"),
    };
    assert_eq!(p.ending, Some(crate::story::ENDINGS.iter().map(|e| e.0).find(|e| *e == ending).unwrap()));
    p.acts
}

#[test]
fn the_town_drowns_within_two_minutes_of_play() {
    let p = Play::second_hour();
    let words: usize = p.lines.iter().map(|(_, l)| l.split(' ').count()).sum();
    assert!(words < 420, "{words} words before you are let loose");
    p.learned(&["again", "asked", "breaks"]);
}

#[test]
fn the_sluice_alone_does_not_save_it() {
    let mut p = first_opening();
    assert!(!p.s.crossed());
    p.go("gallery").until(50).learned(&["race"]);
    p.run(vec![Step::Pass(20)]);
    assert!(p.s.crossed() && p.s.now == START);
}

#[test]
fn everything_in_the_notebook_can_be_found() {
    let p = everything();
    let missing: Vec<_> = FACTS.iter().map(|f| f.id).filter(|f| !p.s.has(f)).collect();
    assert!(missing.is_empty(), "never found: {missing:?}");
    assert_eq!(p.s.question().id, "first");
}

#[test]
fn the_lever_ends_it() {
    let mut p = inside(everything());
    p.choose("pull the lever");
    assert_eq!(p.ending, Some("midnight"));
    assert!(p.s.knows("seen_midnight") && p.s.now == START, "the game goes on after an ending");
}

#[test]
fn doing_nothing_ends_it_too() {
    let mut p = inside(everything());
    p.choose("Leave the lever");
    assert_eq!(p.ending, Some("hour"));
}

#[test]
fn the_third_ending_takes_two_things_in_order() {
    let mut p = inside(everything());
    p.show("overflow").show("cutting").show("wire").show("cutting").show("overflow");
    assert_eq!(p.ending, Some("quarter"));
    assert_eq!(p.s.question().id, "done");
}

/// With Wren along, she carries the handle up: minutes saved.
#[test]
fn wren_saves_you_the_steps() {
    let mut p = everything();
    p.talk("wren").show("button").choose("Come with me").done();
    p.go("mill_road").go("office").talk("crake").choose("cellar is flooding");
    if p.choice.is_some() {
        p.done();
    }
    p.look("safe").choose("Turn 7").go("office").go("race");
    assert!(p.s.is("fitted") && !p.s.is("along"), "{}", p.s.time());
}

/// Calling the wrong name costs time, and there is only so much of it.
#[test]
fn guessing_at_the_door_runs_out_of_time() {
    let mut p = at_the_door(everything());
    p.show("rib").show("rib").show("bell");
    assert_eq!(p.s.map, "foot");
    while p.choice.is_some() {
        p.show("bell");
    }
    assert!(p.s.now > LAST_CHANCE && p.ending.is_none());
}

/// Taking the note keeps the constable off the bank walk; leaving it puts him there.
#[test]
fn the_note_shuts_the_bank_walk() {
    for take in [true, false] {
        let mut p = crossed();
        p.go("police").look("note").choose(if take { "Take it" } else { "Leave it" }).until(6).go("police").go("bank_walk");
        assert_eq!(p.s.shut("bank_foot").is_none(), take);
    }
}

/// Every question is reached in turn, and each has hints that get read one at a time.
#[test]
fn hints_come_one_at_a_time() {
    let mut p = Play::second_hour();
    assert_eq!((p.s.question().id, p.s.hinted()), ("dam", 0));
    for n in [1, 2, 3, 3] {
        p.s.think();
        assert_eq!(p.s.hinted(), n);
    }
}

/// Where the things lines point at can be seen. A line that says "this lever" or "that hook", or tells you somebody looks at the
/// safe, is only said where there is one.
const IN_SIGHT: &[(&str, &[&str])] = &[
    ("safe", &["office", "yard"]), ("desk", &["office", "surgery", "police", "yard"]), ("stairs", &["inn", "surgery", "bedroom", "office"]),
    ("pendulum", &["tower"]), ("ladder", &["tower", "square", "lane"]), ("telegraph", &["post"]), ("tray", &["post"]), ("mat", &["police"]),
    ("cards", &["inn"]), ("card", &["inn"]), ("glass", &["inn"]), ("fire", &["inn"]), ("lever", &["gallery"]), ("bolt", &["foot", "gallery"]), ("wheel", &["yard", "top", "gallery"]),
    ("rail", &["top"]), ("gauge", &["top"]), ("hook", &["cottage", "surgery"]), ("kettle", &["cottage"]),
    ("bench", &["bank", "lane", "square"]), ("clock on the wall", &["surgery"]), ("inn's that one", &["square"]), ("lamps", &["square", "lane"]),
    ("puddle", &["square", "lane", "surgery"]), ("puddles", &["square", "lane"]), ("lane", &["lane"]), ("one", &["square"]),
];
/// What "this" and "that" may stand before anywhere: not things in the room.
const ANYWHERE: &[&str] = &[
    "hour", "night", "time", "water", "metal", "watch", "book", "sort", "man", "name", "late", "is", "was", "she", "he", "you", "i", "to", "in", "for", "it", "with", "off",
    "at", "down", "hasn't", "meant", "supposed", "changes", "holds", "stops", "when", "a", "comes", "over", "the", "word", "letter", "by", "doesn't", "side", "gone", "yet", "as",
    "too", "you're", "isn't", "things", "are", "room", "i've", "wind",
];

/// Whoever says a line, wherever and whenever they can be made to say it, what it points at is there.
#[test]
fn lines_only_point_at_what_is_there() {
    let all = inside(everything()).s;
    let (mut wrong, mut heard) = (BTreeSet::new(), BTreeSet::new());
    fn lines(steps: Vec<Step>, s: &Story, deep: usize, out: &mut Vec<(&'static str, String)>) {
        for step in steps {
            match step {
                Step::Say(w, t) => out.push((w, t)),
                Step::Choose(all) if deep > 0 => all.into_iter().for_each(|a| lines(a.then, s, deep - 1, out)),
                Step::Then(f) if deep > 0 => lines(f(s), s, deep - 1, out),
                Step::Menu(w) if deep > 0 => lines(s.menu(w), s, 1, out),
                _ => {}
            }
        }
    }
    for crossed in [false, true] {
        for flags in [&[][..], &["trust", "along"], &["trust", "key"], &["handle", "note_taken"], &["handle", "fitted", "open"], &["note_taken", "cellar"]] {
            for now in START..BREAKS {
                for map in crate::map::MAP_NAMES {
                    let mut s = all.clone();
                    (s.hour, s.now, s.map) = (5, now, map.to_string());
                    s.flags = flags.iter().map(|f| f.to_string()).collect();
                    if !crossed {
                        s.ever.remove("crossed");
                    }
                    let mut said = vec![];
                    let there: Vec<_> = s.cast(map).into_iter().filter(|w| !Story::overlay(w)).collect();
                    for spot in &there {
                        lines(s.talk(spot), &s, 3, &mut said);
                    }
                    for who in ["wren", "nell", "driver", "crake", "ivy", "dobbs", "tamblin", "sedge", "fenn", "doctor", "pearl"] {
                        if there.iter().any(|t| t.split('_').next() == Some(who)) || who == "wren" && s.is("along") {
                            for f in FACTS {
                                lines(s.reply(who, f.id), &s, 1, &mut said);
                            }
                        }
                    }
                    for t in &crate::map::get(map).things {
                        if s.tappable(&t.name) {
                            lines(s.look(&t.name), &s, 0, &mut said);
                        }
                    }
                    for (who, text) in said {
                        if !heard.insert((map, who, text.clone())) {
                            continue;
                        }
                        let plain = text.to_lowercase();
                        let words: Vec<&str> = plain.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).collect();
                        let seen = |thing: &str| IN_SIGHT.iter().find(|(n, _)| *n == thing).map(|(_, maps)| maps.contains(map));
                        let clauses: Vec<Vec<&str>> = plain.split(['.', ',', '?', '!', ':']).map(|c| c.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).collect()).collect();
                        for pair in clauses.iter().flat_map(|c| c.windows(2)).filter(|p| matches!(p[0], "this" | "that" | "these" | "those")) {
                            if !ANYWHERE.contains(&pair[1]) && seen(pair[1]) != Some(true) {
                                wrong.insert(format!("{map}, {who}: \"{} {}\" in: {text}", pair[0], pair[1]));
                            }
                        }
                        // what is told, not said, is what you see
                        for (thing, maps) in IN_SIGHT.iter().filter(|(n, _)| if n.contains(' ') { plain.contains(n) } else { who.is_empty() && words.contains(n) }) {
                            if !maps.contains(map) && !["one", "lane"].contains(thing) {
                                wrong.insert(format!("{map}, {who}: no {thing} here: {text}"));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{} lines by place", heard.len());
    for (map, who, text) in heard.iter().filter(|(_, w, _)| !w.is_empty()) {
        println!("{map} | {who}: {text}");
    }
    assert!(heard.len() > 300, "only {} lines by place", heard.len());
    assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

/// Lines fit the box in three lines, and answers fit their buttons.
#[test]
fn everything_said_fits() {
    let p = inside(everything());
    let mut lines = p.lines.clone();
    let mut labels: Vec<String> = vec![];
    // everybody's every answer to everything, before and after
    let mut states = vec![];
    for (hour, crossed, now) in [(0, false, 2), (2, false, 3), (2, false, 24), (5, true, 3), (5, true, 24), (5, true, 36), (5, true, 50)] {
        for trust in [false, true] {
            let mut s = p.s.clone();
            (s.hour, s.now) = (hour, now);
            s.flags = if trust { ["trust", "along", "told"].map(String::from).into() } else { BTreeSet::new() };
            if !crossed {
                s.ever.remove("crossed");
            }
            states.push(s);
        }
    }
    let mut heard = BTreeSet::new();
    fn gather(steps: Vec<Step>, s: &Story, deep: usize, lines: &mut Vec<(&'static str, String)>, labels: &mut Vec<String>, seen: &mut BTreeSet<u32>) {
        for step in steps {
            match step {
                Step::Say(w, t) => {
                    if seen.insert(mark(w, &t)) {
                        lines.push((w, t));
                    }
                }
                Step::Choose(all) => {
                    for a in all {
                        labels.push(a.label.clone());
                        if deep > 0 {
                            gather(a.then, s, deep - 1, lines, labels, seen);
                        }
                    }
                }
                Step::Then(f) if deep > 0 => gather(f(s), s, deep - 1, lines, labels, seen),
                Step::Menu(w) if deep > 0 => gather(s.menu(w), s, 1, lines, labels, seen),
                _ => {}
            }
        }
    }
    let mut most = 0;
    for s in &mut states {
        for map in crate::map::MAP_NAMES {
            s.map = map.to_string();
            let mut all = vec![s.arrive(map), s.wait()];
            all.extend(crate::map::get(map).exits.iter().map(|e| s.door(&e.door)));
            all.extend(crate::map::get(map).things.iter().map(|t| s.look(&t.name)));
            all.extend(s.cast(map).into_iter().filter(|w| !Story::overlay(w)).map(|w| s.talk(w)));
            all.extend((START..BREAKS).flat_map(|t| s.at(map, t)).map(|(_, steps)| steps));
            for steps in all {
                gather(steps, s, 3, &mut lines, &mut labels, &mut heard);
            }
        }
        for who in ["wren", "nell", "driver", "crake", "ivy", "dobbs", "tamblin", "sedge", "fenn", "doctor", "pearl", "door", "choice"] {
            for f in FACTS {
                gather(s.show(who, f.id), s, 0, &mut lines, &mut labels, &mut heard);
            }
            if !name(who).is_empty() {
                for step in s.menu(who) {
                    if let Step::Choose(a) = step {
                        most = most.max(a.len());
                    }
                }
            }
        }
    }
    assert!(lines.len() > 250, "only {} lines gathered", lines.len());
    let known = ["", "Man", "Wren", "Nell", "Driver", "Crake", "Ivy", "Dobbs", "Tamblin", "Mrs Sedge", "Fenn", "Dr Hale", "Pearl"];
    let mut wrong = vec![];
    for (who, text) in &lines {
        if crate::font::wrap(text, crate::talk::TEXT_WIDTH).len() > 3 || !known.contains(who) {
            wrong.push(format!("{who}: {text}"));
        }
        if let Some(c) = text.chars().find(|c| !crate::font::has(*c)) {
            wrong.push(format!("{c:?} isn't in the font: {text}"));
        }
    }
    for l in &labels {
        if crate::font::width(l) + 8.0 > crate::talk::CHOICE_WIDTH {
            wrong.push(format!("answer too long: {l}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // and the longest list of answers fits the smallest screens
    for (w, h) in [(236.0, 566.0), (566.0, 236.0), (480.0, 270.0)] {
        let view = crate::ui::View { w, h };
        let hits = crate::talk::choice_hits(most, &view);
        assert!(hits.iter().all(|h| h.at.y < view.top() && h.at.x >= view.left() && h.at.x + h.size.x <= view.right() + 1.0), "{most} answers on {w}x{h}");
    }
}
