//! What things are when you look at them, which doors are shut and why, and what there is to say on arriving somewhere.

use super::{LAST_CHANCE, Step, Story, answer, line, say};

/// A search takes this long.
const SEARCH: i32 = 2;

impl Story {
    /// People entries that are things (a note on a mat, an open safe): shown and hidden with the people, looked at as things.
    pub fn overlay(who: &str) -> bool {
        matches!(
            who,
            "note" | "prints" | "safe" | "safe_open" | "stand" | "stand_empty" | "coat" | "key" | "ladder" | "window_broken" | "race_gate" | "race_gate_down" | "winch_handle"
        )
    }

    /// Whether a thing is there to be looked at.
    pub fn tappable(&self, thing: &str) -> bool {
        match thing {
            "note" | "prints" | "coat" | "key" => self.present(&self.map, thing),
            _ => true,
        }
    }

    /// Whether something on a map moves now.
    pub fn animated(&self, _map: &str, what: &str) -> bool {
        matches!(what, "wheel" | "pendulum")
    }

    pub fn flowing(&self, _map: &str) -> bool {
        true
    }

    /// Why a door can't be gone through now.
    pub(super) fn shut(&self, door: &str) -> Option<Vec<Step>> {
        if self.first_hour() && door != "inn" {
            return Some(vec![line("It can wait till the morning. You're soaked, and the inn has its lights on.")]);
        }
        match door {
            "allotments" if self.map == "square" && !self.knows("allotments") => {
                let mut out = self.look("water_butt");
                out.push(Step::Then(|s| s.door("allotments")));
                Some(out)
            }
            "bank_foot" if self.present("bank", "dobbs_bank") && self.map == "bank" => {
                Some(vec![say("Dobbs", "Nobody strange goes up to that dam tonight. I've had a note.")])
            }
            "stairs" if self.map == "surgery" && self.doctor_in() => Some(vec![say("Dr Hale", "She's asleep. Please."), line("He is standing in front of the stairs.")]),
            "gallery" if self.map == "foot" => self.gallery_door(),
            _ => None,
        }
    }

    fn gallery_door(&self) -> Option<Vec<Step>> {
        if self.beaten() && !self.is("unlocked") {
            return Some(self.bolted());
        }
        if !self.is("key") {
            return Some(vec![line("The gallery's iron door is locked. There's a keeper's cottage across the path.")]);
        }
        None
    }

    /// What there is to see on arriving on a map.
    pub(super) fn arrive(&self, map: &str) -> Vec<Step> {
        let mut out = vec![];
        let new = !self.knows(&format!("been_{map}"));
        if new {
            out.push(Step::Ever(format!("been_{map}")));
        }
        let first = match map {
            "yard" => "Crake's mill. The wheel is turning. There's a light in the office window.",
            "bank" => "The bank walk runs along the river, up to the dam.",
            "foot" => "The dam goes up into the dark like the side of a ship. It's humming.",
            "top" => "The reservoir is a hand's width from the top of the wall, and it goes back as far as you can see.",
            "gallery" => "A low tunnel through the inside of the dam, ribbed like a whale. Everything drips.",
            "tower" => "The clock's works fill the whole back wall. Everything ticks.",
            _ => "",
        };
        if new && !first.is_empty() {
            out.push(line(first));
        }
        if map == "surgery" && !self.doctor_in() {
            out.push(line("There's no answer. The front door isn't locked."));
        }
        if map == "foot" && self.is("along") && self.is("handle") && !self.is("fitted") {
            out.extend(self.fit("Wren"));
        }
        if map == "office" && self.robbed() && !self.has("empty") {
            out.push(line("The back window is broken, and the safe is standing open."));
        }
        out
    }

    /// Look at something.
    pub fn look(&self, thing: &str) -> Vec<Step> {
        let t = self.now;
        if self.first_hour() {
            return vec![line("It's too dark and too wet. You'll look at everything in the morning.")];
        }
        match thing {
            // the square
            "pump" => vec![line("The town's pump. Its trough is full. Everything in Lowmere is full.")],
            "bus" if t >= 10 => vec![line("It's locked, and the engine's gone cold. The driver is asleep at the inn.")],
            "bus" => vec![line("The engine's still warm. The driver has gone in for a drink.")],
            "handcart" => vec![line("Sacks, tied down under a wet sheet. CRAKE'S MILL, it says on the side.")],
            "signpost" => vec![line("MILL, 6 minutes. DAM, by the bank walk, 8 minutes. CHURCH LANE. Whoever made it had a watch.")],
            "bus_stop" => vec![line("The last bus gets in at eleven. The next one is at seven in the morning.")],
            "water_butt" if self.knows("allotments") => vec![line("The path behind it goes over the allotments to the dam.")],
            "water_butt" => vec![
                line("It's full to the brim. Behind it there's a gap in the hedge, and a path going off over the allotments towards the dam."),
                Step::Ever("allotments".into()),
            ],
            // Church Lane
            "tamblin_house" => vec![line("TAMBLIN, CLOCKS. It's dark. He's at the tower.")],
            "sedge_house" => vec![line("Mrs Sedge's. It's dark, and nobody answers the door.")],
            // the inn
            "fireplace" => vec![line("You hold your hands out to it. It's the only dry place in Lowmere.")],
            // the post office
            "telegraph" if t < 6 => vec![line("Ivy is sending. The paper tape runs out from under her hand, stamped with the minutes from 11:00 on."), Step::Learn("sending")],
            "telegraph" => vec![line("What Ivy sent is still on its reel, stamped 11:00 to 11:06 without a gap."), Step::Learn("sending")],
            "basket" if (30..40).contains(&t) && !self.has("wire") => vec![
                line("Ivy is at her supper. There's a curl of tape on top, stamped 11:20."),
                line("PARCEL FOR HALE ON NIGHT TRAIN. HELD AT CUTTING, WATER ON LINE. MARSH."),
                Step::Learn("wire"),
            ],
            "basket" if self.present("post", "ivy") => vec![line("Used tape. Ivy moves it out of your reach with her foot.")],
            "basket" => vec![line("Used tape.")],
            "tray" if t < 20 => vec![line("The tray is marked SEVEN. It's empty.")],
            "tray" if self.present("post", "ivy") => vec![line("One wire, folded. Ivy puts her hand on it.")],
            "tray" => vec![line("One wire, folded and sealed. HALE, SURGERY. What it said will be on the tape.")],
            // the police station
            "note" => vec![
                line("A sheet of good paper, folded once. The writing is small and very neat. \"A stranger means to damage the dam tonight.\""),
                Step::Learn("note"),
                Step::Choose(vec![
                    answer("Take it", vec![line("You put it in your pocket."), Step::Set("note_taken"), Step::Recast]),
                    answer("Leave it on the mat", vec![]),
                ]),
            ],
            "prints" => vec![line("Wet footprints. They come in by the back door, stop at the mat, and go out again. They're a big man's."), Step::Learn("prints")],
            "cell" => vec![line("The town's one cell. There's a bicycle in it.")],
            "police_desk" => vec![line("The book for tonight says: 10.40, Mrs Sedge's cat. 10.55, found Mrs Sedge's cat.")],
            // the clock tower
            "ledger" if t < 15 => vec![
                Step::Choose(vec![
                    answer(
                        &format!("Read his account book ({SEARCH} min)"),
                        vec![
                            line("He's up the ladder with his back to you. You turn the pages quietly."),
                            line("\"Two watches, bell metal. One to Inspector Quill, a present. One, February, to settle a bill.\""),
                            Step::Learn("ledger"),
                            Step::Pass(SEARCH),
                        ],
                    ),
                    answer("Leave it", vec![]),
                ]),
            ],
            "ledger" => vec![line("His account book. He puts his elbow on it.")],
            "clockwork" => vec![line("It's older than the tower, and it doesn't care what day it is.")],
            // the surgery
            "desk" if self.doctor_in() => vec![line("Dr Hale's desk. He's watching you.")],
            "desk" => vec![Step::Choose(vec![
                answer(
                    &format!("Go through the desk ({SEARCH} min)"),
                    vec![
                        line("Bills, mostly not sent. Under them there's a letter from the fever hospital, folded and unfolded until it's soft."),
                        line("\"No serum to be had before the 19th. I will send it the hour I have it. Marsh.\" Today is the 19th."),
                        Step::Learn("letter"),
                        Step::Pass(SEARCH),
                    ],
                ),
                answer("Leave it", vec![]),
            ])],
            "umbrella_stand" if self.doctor_in() => vec![line("A black umbrella. One of its ribs is broken, and that side hangs down."), Step::Learn("rib")],
            "umbrella_stand" => vec![line("It's empty. There's a wet ring where an umbrella stood.")],
            "coat" => vec![line("His overcoat. It's dripping on the floorboards, and there's a puddle under it."), Step::Learn("coat")],
            "cabinet" => vec![line("Rows of bottles, all labelled in the same small, neat writing.")],
            "book" => vec![
                line("The Salt Road. After chapter two the pages are still joined at the edge. You'd have to cut them to read any further."),
                Step::Learn("book"),
            ],
            "bedroom_window" => vec![line("You can see the whole dam from here. If somebody carried a lantern along it, you'd see that too.")],
            // the mill
            "office_window" if self.crake_in() => vec![line("Mr Crake is at his desk, counting. You can see him, and the safe. He can't see you.")],
            "office_window" if self.robbed() => vec![line("The lamp's on, and there's nobody in. The safe is standing open.")],
            "office_window" => vec![line("The lamp's on, and there's nobody in.")],
            "race_gate" if self.gate_down() => vec![line("It's down, with the water piling up behind it. The rope has been cut.")],
            "race_gate" => vec![line("A wooden gate the size of a barn door, tied up out of the water with a rope. The rope is as old as you are.")],
            "safe" => self.safe(),
            "crake_desk" => vec![line("Bills for looms, belts, more looms. No bills for a dam.")],
            "wheel" => vec![line("It goes round faster than it ought to.")],
            // the bank walk
            "rowboat" => vec![line("Somebody's rowing boat, half full of rain.")],
            // the dam
            "wall" => vec![line("You put your hand on it. It's like touching a cat that isn't pleased.")],
            "winch" if self.is("fitted") && t >= 45 => vec![line("The handle's on, and there's nobody to turn it.")],
            "winch" if self.is("fitted") => vec![line("The handle's on. Fenn has both hands on it.")],
            "winch" => vec![line("The sluice's wheel. There's a square hole in the middle where a handle ought to be.")],
            "gauge" => vec![line("The white board says thirty-one feet. The red line is at twenty-nine.")],
            "key" => vec![line("GALLERY, says the tag. You take the key off its hook."), Step::Set("key"), Step::Recast],
            "stove" => vec![line("There's a kettle on it, and a photograph over it of Fenn, younger, with a very big fish.")],
            "crack" => vec![
                line("At the ninth rib there's a crack you can put your hand in. The water that comes through it is so cold it hurts."),
                line("Somebody has chalked dates beside it. The last one is a finger's length from the one before."),
                Step::Learn("crack"),
            ],
            "lever" => self.lever(),
            _ => vec![],
        }
    }

    fn safe(&self) -> Vec<Step> {
        if self.crake_in() {
            return vec![line("Mr Crake moves his chair in front of it.")];
        }
        let book = || vec![line("There's an account book left in it. Nine hundred pounds, received, to mend the dam. Nothing spent."), Step::Learn("repair")];
        if self.robbed() {
            let mut out = vec![line("Whoever it was knew the numbers. The dial says 4. There's no handle.")];
            out.push(Step::Learn("empty"));
            out.extend(book());
            return out;
        }
        if self.is("handle") {
            return book();
        }
        if !self.has("code") {
            return vec![line("It wants three numbers, and you don't have them.")];
        }
        let mut open = vec![
            line("Seven. Nineteen. Four. It opens."),
            Step::Pass(SEARCH),
            Step::Then(|s| {
                if s.robbed() || s.flooded() {
                    return vec![];
                }
                vec![line("There it is: an iron handle as long as your arm. You put it under your coat."), Step::Set("handle"), Step::Ever(if s.crossed() { "got_first" } else { "got" }.into()), Step::Recast]
            }),
        ];
        if !self.has("repair") {
            open.extend(book());
        }
        vec![Step::Choose(vec![answer(&format!("Turn 7, 19, 4 ({SEARCH} min)"), open), answer("Leave it", vec![])])]
    }

    fn lever(&self) -> Vec<Step> {
        if self.is("open") {
            return vec![line("It's all the way over. The water is roaring under the floor.")];
        }
        if self.is("unlocked") {
            return vec![line("The pin that holds it is missing. Dr Hale has it.")];
        }
        if !self.is("fitted") {
            return vec![line("The sluice's lever. It won't move until somebody turns the wheel on top of the dam.")];
        }
        if self.now > LAST_CHANCE {
            return vec![line("It goes over, and the water roars. But the wall doesn't stop humming. It's too late.")];
        }
        vec![
            line("The lever goes over. Overhead the wheel groans, and then the water is roaring away under the floor."),
            line("It goes on and on. The wall stops humming. It's going to hold."),
            Step::Set("open"),
            Step::Ever("opened".into()),
            Step::Pass(1),
        ]
    }
}
