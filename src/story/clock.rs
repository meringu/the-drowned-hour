//! What happens at which minute, and where everybody is. This is the timetable in docs/story.md.

use super::{BREAKS, Step, Story, line, say};

impl Story {
    /// Everyone and everything on a map that comes and goes, by their name in the map's file. A second spot for the same person
    /// is named after them ("wren_lane").
    pub(crate) fn cast(&self, map: &str) -> Vec<&'static str> {
        let t = self.now;
        let crossed = self.crossed();
        let mut out: Vec<&'static str> = vec![];
        let mut add = |when: bool, who: &'static str| {
            if when {
                out.push(who);
            }
        };
        match map {
            "square" => {
                add(!self.is("along") && !(7..30).contains(&t), "wren");
                add(self.is("along") || !(7..30).contains(&t), "ladder");
                add(self.first_hour() && !self.is("asked"), "stranger");
                add(t < 5, "dobbs_square");
                add(crossed && t == 5, "stranger_square");
            }
            "lane" => {
                add(!self.is("along") && (7..30).contains(&t), "wren_lane");
                add(!self.is("along") && (7..30).contains(&t), "ladder");
            }
            "inn" => {
                add(true, "nell");
                add(t < 10, "driver");
                add(self.crake_at_inn(), "crake_inn");
                add((30..40).contains(&t), "ivy_inn");
            }
            "post" => add(!(30..40).contains(&t), "ivy"),
            "police" => {
                add(t >= 5 && !(self.noted() && t >= 6), "dobbs");
                add(crossed && !self.is("note_taken") && t < 5, "note");
                add(crossed && t < 20, "prints");
            }
            "tower" => {
                add(t < 15, "tamblin_ladder");
                add(t >= 15, "tamblin");
            }
            "bank" => {
                add(true, "sedge");
                add(self.noted() && t >= 10, "dobbs_bank");
            }
            "office" => {
                add(self.crake_in(), "crake");
                add(self.robbed(), "window_broken");
                add(!self.safe_open(), "safe");
                add(self.safe_open(), "safe_open");
            }
            "yard" => add(true, if self.gate_down() { "race_gate_down" } else { "race_gate" }),
            "top" => {
                add(t < 45, "fenn");
                add(self.is("fitted"), "winch_handle");
            }
            "cottage" => {
                add(t >= 45, "fenn_cottage");
                add(!self.is("key"), "key");
            }
            "gallery" => add(self.is("unlocked"), "doctor_gallery"),
            "surgery" => {
                add(self.doctor_in(), "doctor");
                add(self.doctor_in(), "stand");
                add(!self.doctor_in(), "stand_empty");
                add(crossed && self.doctor_in(), "coat");
            }
            "bedroom" => {
                add(t < 15, "pearl_asleep");
                add(t >= 15, "pearl");
            }
            _ => {}
        }
        out
    }

    /// The constable has read the note, and is off to guard the dam.
    pub(super) fn noted(&self) -> bool {
        self.crossed() && !self.is("note_taken")
    }

    pub(super) fn crake_in(&self) -> bool {
        self.now < 14 && !self.is("cellar")
    }

    fn crake_at_inn(&self) -> bool {
        self.now >= 21 && (!self.is("cellar") || self.now >= 30)
    }

    /// You beat the other one to the safe.
    pub(super) fn beaten(&self) -> bool {
        self.crossed() && self.is("handle")
    }

    /// Somebody else has been at the safe.
    pub(super) fn robbed(&self) -> bool {
        self.crossed() && !self.is("handle") && self.now >= 14
    }

    /// The race gate has been dropped.
    pub(super) fn gate_down(&self) -> bool {
        self.is("open") && self.now >= 50
    }

    pub(super) fn safe_open(&self) -> bool {
        self.is("handle") || self.is("safe_opened") || self.robbed()
    }

    pub(super) fn doctor_in(&self) -> bool {
        !self.crossed() || self.now >= 35 && !self.beaten()
    }

    /// Whether a person or a thing that comes and goes is on a map now.
    pub fn present(&self, map: &str, who: &str) -> bool {
        self.cast(map).contains(&who)
    }

    /// Whether someone is here to talk to, by any of their spots.
    pub(super) fn here(&self, who: &str) -> bool {
        who == "wren" && self.is("along") || self.cast(&self.map).iter().any(|c| c.split('_').next() == Some(who))
    }

    pub(super) fn flooded(&self) -> bool {
        self.now >= BREAKS
    }

    /// What happens on `map` from one minute to another (both included), seen by whoever is there.
    pub(super) fn meanwhile(&mut self, map: &str, from: i32, to: i32) -> Vec<Step> {
        if self.flooded() {
            return self.water();
        }
        let mut out = vec![];
        for t in from..=to {
            for (id, steps) in self.at(map, t) {
                // once an hour each: arriving on the minute something happens doesn't make it happen twice
                if self.flags.insert(format!("saw_{id}")) {
                    out.extend(steps);
                }
            }
        }
        out
    }

    pub(super) fn at(&self, map: &str, t: i32) -> Vec<(&'static str, Vec<Step>)> {
        let crossed = self.crossed();
        let mut out = vec![];
        match (map, t) {
            ("square", 5) if crossed => out.push((
                "crossing",
                vec![
                    line("Somebody comes out of Church Lane under a black umbrella. One rib is broken, and that side hangs down."),
                    line("They cross the square with their head low and take the mill road."),
                    Step::Learn("crossing"),
                ],
            )),
            ("square", 7) if !self.is("along") => out.push(("lamps", vec![line("Wren picks up the ladder and goes off to light Church Lane.")])),
            ("square", 30) if !self.is("along") => out.push(("lamps_back", vec![line("Wren comes back from Church Lane, dripping.")])),
            ("lane", 30) if !self.is("along") => out.push(("lamps_done", vec![line("Wren lights the last lamp and goes back to the square.")])),
            ("inn", 10) => out.push(("driver", vec![line("The driver finishes his glass, says good night to nobody in particular, and goes up to bed.")])),
            ("inn", 21) if !self.is("cellar") => out.push(("cards", vec![line("Mr Crake comes in shaking his hat, and has the cards out before he sits down.")])),
            ("inn", 30) => out.push(("jug", vec![line("The postmistress comes in for her supper.")])),
            ("post", 6) => out.push(("sent", vec![line("The tapping stops. The postmistress looks up.")])),
            ("post", 20) => out.push((
                "wire",
                vec![
                    line("The telegraph starts to click. Ivy writes it down, and her lips move as she writes."),
                    say("Ivy", "Parcel for Hale on night train... held at Cutting, water on line... Marsh."),
                    line("She folds it up and puts it in the tray marked SEVEN."),
                    Step::Learn("wire"),
                ],
            )),
            ("post", 30) => out.push(("supper", vec![line("Ivy takes off her cuffs. \"Ten minutes,\" she tells the telegraph, and goes across to the inn.")])),
            ("post", 40) => out.push(("supper_over", vec![line("Ivy comes back and puts her cuffs on again.")])),
            ("police", 5) => {
                let mut steps = vec![line("Constable Dobbs comes in from his turn round the square and wipes his boots.")];
                if self.noted() {
                    steps.extend([
                        say("Dobbs", "What's this? There was nothing on that mat at eleven. I swept it myself."),
                        say("Dobbs", "\"A stranger means to damage the dam tonight.\" Well. That's in writing, that is."),
                        Step::Learn("note"),
                        Step::Learn("swept"),
                    ]);
                }
                out.push(("round", steps));
            }
            ("police", 6) if self.noted() => out.push((
                "guard",
                vec![line("He looks at you, and at the note, and puts his helmet back on."), say("Dobbs", "I'll be on the bank walk. Nobody strange is getting to that dam tonight.")],
            )),
            ("bank", 10) if self.noted() => out.push(("guarding", vec![line("Constable Dobbs comes up the path and plants himself across it.")])),
            ("bank", 29) if crossed && !self.beaten() => out.push((
                "home",
                vec![line("Somebody comes from the dam under an umbrella."), say("Dr Hale", "Good evening, Mrs Sedge. A bad night for it."), line("Dr Hale walks on towards the town."), Step::Learn("passed")],
            )),
            ("tower", 15) => out.push(("down", vec![line("The clock strikes the quarter. Tamblin comes down the ladder one rung at a time.")])),
            ("yard", 10) if !self.is("cellar") => out.push((
                "dial",
                vec![
                    line("Through the office window you can see Mr Crake. He looks over his shoulder at the empty room and turns the dial on his safe."),
                    line("Seven. Nineteen. Four. He puts a book inside and shuts it."),
                    Step::Learn("code"),
                ],
            )),
            ("office", 10) if !self.is("cellar") => out.push(("watched", vec![line("Mr Crake looks at his safe, and then at you. He leaves it shut.")])),
            ("yard", 11) if crossed => out.push((
                "shape",
                vec![line("Somebody is standing in the dark behind the mill wheel. You take a step, and they aren't."), Step::Learn("shape")],
            )),
            ("yard", 14) if !self.is("cellar") => {
                let mut steps = vec![line("Mr Crake locks nothing, turns up his collar and sets off for the inn.")];
                if crossed {
                    steps.push(line("Behind the office, a window breaks."));
                }
                out.push(("leaves", steps));
            }
            ("office", 14) if !self.is("cellar") => {
                let mut steps = vec![say("Crake", "Out, please. I've a card game to win.")];
                if crossed {
                    steps.extend([
                        line("You follow him as far as the door. Behind you a window breaks."),
                        line("When you turn round the safe is open, and the rain is coming in."),
                    ]);
                }
                out.push(("leaves", steps));
            }
            ("office", 14) if self.robbed() => out.push((
                "window",
                vec![line("The back window breaks. You duck. When you look up the safe is open, and the rain is coming in.")],
            )),
            ("foot", 19) if self.robbed() => out.push((
                "climb",
                vec![line("Somebody comes along the mill race without a lantern. When you call out, they turn their umbrella towards you and take the steps.")],
            )),
            ("top", 22) if self.robbed() => out.push((
                "splash",
                vec![line("At the far end of the dam somebody leans over the rail. There is a splash. By the time you get there, there's nobody."), Step::Learn("splash")],
            )),
            ("top", 45) => out.push(("bed", vec![say("Fenn", "That's my last reading. I'm going down."), line("Fenn takes her lantern to her cottage.")])),
            (_, 50) if self.is("open") => out.push(("race", self.race(map))),
            _ => {}
        }
        out
    }

    /// The first time the sluice is open, and it doesn't help.
    fn race(&self, map: &str) -> Vec<Step> {
        match map {
            "yard" => vec![
                line("Something drops with a crash, up the race. The gate is shut, and its rope has been cut."),
                line("On the far bank a black umbrella goes off into the rain. One side of it hangs down."),
                Step::Learn("race"),
            ],
            "gallery" | "top" => vec![
                line("The sound of the water changes. It's coming back up the race."),
                line("There's one gate on it, down at the mill. Somebody has dropped it, and the water has nowhere to go."),
                Step::Learn("race"),
            ],
            // Fenn has come down to the cottage by now
            "foot" | "cottage" => vec![
                line("The sound of the water changes. It's coming back up."),
                say("Fenn", "Somebody's dropped the race gate, down at the mill! It's got nowhere to go!"),
                Step::Learn("race"),
            ],
            _ => vec![],
        }
    }

    /// The dam goes, wherever you are.
    pub(super) fn water(&self) -> Vec<Step> {
        let mut out = vec![Step::Flash("textures/scenes/flood.png")];
        if self.first_hour() {
            out.extend([
                line("The noise wakes you. It sounds like a train, but it's coming from the hill."),
                line("You get as far as the window. The clock in the square says two minutes to midnight."),
                line("There is a wall of black water where the end of the street was."),
                line("The bell rings once, under it."),
            ]);
        } else if self.is("open") {
            out.extend([line("You opened the sluice in time. It should have held."), line("The dam goes at two minutes to midnight, all the same.")]);
        } else {
            out.push(line("At two minutes to midnight the dam goes. The water comes down the hill, and the bell rings under it."));
        }
        out.push(Step::Again);
        out
    }

    /// What there is to say on starting or carrying on a game: the bus, if the hour has only just begun.
    pub fn resume(&self) -> Vec<Step> {
        if self.is("up") { vec![] } else { self.morning() }
    }

    /// Eleven o'clock, on the bus.
    pub(super) fn morning(&self) -> Vec<Step> {
        let mut out = match self.hour {
            0 => vec![
                line("The last bus to Lowmere. It has rained all week, and you're the only one on it."),
                line("You are the new dam inspector. You'll look at the dam in the morning. Tonight you want a bed."),
                Step::Set("off"),
                line("Two minutes past eleven, by the clock in the square."),
                line("There's a man at the bus stop, under a black umbrella. One of its ribs is broken."),
                say("Man", "Excuse me. Have you got the time?"),
                line("You take out Inspector Quill's old watch, which came to you with the job. It has stopped."),
                line("You wind it, set it by the clock, and tell him."),
                say("Man", "So it is. Thank you. Good night."),
                line("He goes off down Church Lane. The inn has its lights on."),
                Step::Set("asked"),
                Step::Recast,
            ],
            1 => vec![
                line("You are on a bus. It's raining. You're dry."),
                line("It's the last bus to Lowmere, and it's eleven o'clock. You put your hand in your pocket. Quill's watch has stopped."),
                line("You wind it. It's the only thing you can think of to do."),
                Step::Set("off"),
                line("There's nobody at the bus stop."),
                Step::Learn("again"),
                Step::Learn("asked"),
                Step::Learn("breaks"),
                line("At two minutes to midnight the dam will break. You are the dam inspector."),
            ],
            2 => vec![
                line("The bus. The rain. You wind the watch."),
                line("The clock only moves when you do something, or when you wait. Everything you find out goes in the notebook, and stays there."),
                line("If you're stuck, turn to Think in the notebook. It gives hints, one at a time, and the third says what to do."),
            ],
            _ => vec![line("The bus. The rain. You wind the watch.")],
        };
        if self.crossed() && !self.has("opened") {
            out.extend([line("The sluice was open in time, and the dam still broke."), Step::Learn("opened")]);
        }
        out.push(Step::Set("up"));
        out
    }
}
