//! What people say. Everyone has a greeting, a list of things to ask, and an answer to whatever the notebook has on it.

use super::{Answer, Step, Story, line, say};

/// Something to ask: its name (for remembering it was asked), its label, whether it can be asked, and what is said.
struct Ask(&'static str, &'static str, bool, Vec<Step>);

/// Who somebody is on the name tab.
pub fn name(who: &str) -> &'static str {
    match who {
        "wren" => "Wren",
        "nell" => "Nell",
        "driver" => "Driver",
        "crake" => "Crake",
        "ivy" => "Ivy",
        "dobbs" => "Dobbs",
        "tamblin" => "Tamblin",
        "sedge" => "Mrs Sedge",
        "fenn" => "Fenn",
        "doctor" => "Dr Hale",
        "pearl" => "Pearl",
        _ => "",
    }
}

fn learn(mut steps: Vec<Step>, facts: &[&'static str]) -> Vec<Step> {
    steps.extend(facts.iter().map(|f| Step::Learn(f)));
    steps
}

impl Story {
    /// Walk up to someone (by their spot on the map).
    pub fn talk(&self, spot: &str) -> Vec<Step> {
        let who = spot.split('_').next().unwrap_or(spot);
        if self.first_hour() {
            return self.first_talk(who);
        }
        match spot {
            "ivy" if self.now < 6 => return vec![line("The postmistress holds up one finger. She doesn't stop tapping.")],
            "tamblin_ladder" => return vec![say("Tamblin", "Eh? Can't hear you! I'm down at a quarter past!"), Step::Learn("ladder")],
            "pearl_asleep" => return vec![line("Pearl Hale is asleep. Her breath sounds like paper tearing.")],
            "dobbs_square" => return vec![say("Dobbs", "Evening. I'm on my round. Come and see me at the station, if it's a crime.")],
            "stranger_square" => return vec![line("They don't stop. By the time you have thought of something to say, there's only rain.")],
            "doctor_gallery" => return self.confession(),
            _ => {}
        }
        let mut out = vec![];
        if !self.is(met(who)) {
            out.extend(self.greeting(who));
            out.push(Step::Set(met(who)));
        }
        out.push(Step::Menu(ID.iter().find(|i| **i == who).copied().unwrap_or("wren")));
        out
    }

    fn first_talk(&self, who: &str) -> Vec<Step> {
        match who {
            "wren" if self.map == "lane" => vec![say("Wren", "Mind the puddles. I'm not done with the lamps yet.")],
            "wren" => vec![say("Wren", "Mind the puddle. The inn's that one, with the lights on.")],
            "dobbs" => vec![say("Dobbs", "Evening. Get in out of the wet, I should.")],
            "driver" => vec![say("Driver", "You're my only passenger all night. Hope it's worth it.")],
            "nell" => vec![
                say("Nell", "You'll be the dam inspector! Look at you, you're soaked. Your room's at the top of the stairs."),
                say("Nell", "Mr Quill had that room every November for twenty years. Sleep well, love."),
                line("You're asleep before you've got both boots off."),
                Step::Then(|s| s.water()),
            ],
            _ => vec![],
        }
    }

    fn greeting(&self, who: &str) -> Vec<Step> {
        match who {
            "wren" if self.map == "lane" => vec![say("Wren", "Mind the puddles. I'm not done with the lamps yet.")],
            "wren" => vec![say("Wren", "Mind the puddle. The inn's that one, with the lights on.")],
            "nell" => vec![say("Nell", "You'll be the dam inspector! Look at you, you're soaked. Sit down, love.")],
            "driver" => vec![say("Driver", "If it's about the bus, there isn't another one.")],
            "crake" if self.crake_in() => vec![say("Crake", "We're shut. Who let you in?")],
            "crake" => vec![say("Crake", "Crake. I own the mill. Not now, I'm in the middle of a hand.")],
            "ivy" if self.map == "inn" => vec![say("Ivy", "I'm at my supper. The post office is open again at twenty to twelve.")],
            "ivy" => vec![say("Ivy", "Yes? What is it?")],
            "dobbs" if self.noted() => vec![say("Dobbs", "Stop there. You'd be a stranger, wouldn't you?")],
            "dobbs" => vec![say("Dobbs", "Constable Dobbs. Is it a crime, or have you lost something?")],
            "tamblin" => vec![say("Tamblin", "Mind the pendulum. It won't stop for you.")],
            "sedge" => vec![say("Mrs Sedge", "Sit down, if you can find a dry bit. I'm listening.")],
            "fenn" if self.map == "cottage" => vec![say("Fenn", "Come in out of that. You're the inspector? They said you'd be here in the morning.")],
            "fenn" => vec![say("Fenn", "Hold on to that rail. You're the inspector? They said you'd be here in the morning.")],
            "doctor" => vec![say("Dr Hale", "Good evening. Would you keep your voice down? My wife is asleep.")],
            "pearl" => vec![say("Pearl", "Oh. You're not Anselm. Don't come too near, it's catching.")],
            _ => vec![],
        }
    }

    /// What can be said to someone now.
    pub(super) fn menu(&self, who: &'static str) -> Vec<Step> {
        let mut out = vec![];
        for Ask(key, label, when, steps) in self.asks(who) {
            if !when {
                continue;
            }
            let id = format!("ask_{who}_{key}");
            let mut then = steps;
            then.extend([Step::Ever(id.clone()), Step::Pass(1), Step::Menu(who)]);
            out.push(Answer { label: label.into(), old: self.knows(&id), then });
        }
        out.push(super::answer("Use the notebook...", vec![Step::Pick(who)]));
        out.push(super::answer("Good night", vec![]));
        vec![Step::Choose(out)]
    }

    fn asks(&self, who: &str) -> Vec<Ask> {
        let trust = self.is("trust");
        let crossed = self.crossed();
        match who {
            "wren" => vec![
                Ask("who", "Who are you?", !trust, vec![say("Wren", "Wren. I light the lamps. Mr Tamblin's knees won't go up a ladder twice in one night.")]),
                Ask(
                    "break",
                    "The dam breaks at midnight.",
                    !trust,
                    learn(
                        vec![
                            say("Wren", "Oh, does it? If you know so much, what have I got in my left pocket?"),
                            line("You don't know."),
                            say("Wren", "A brass button. It's off my dad's coat. I've never shown anybody that. So you don't know much, do you?"),
                        ],
                        &["button"],
                    ),
                ),
                Ask("come", "Come with me.", trust && !self.is("along"), vec![say("Wren", "Good. I hate waiting."), Step::Set("along"), Step::Recast]),
                Ask("stay", "Wait here for me.", self.is("along") && self.map == "square", vec![say("Wren", "Fine. But come back."), Step::Unset("along"), Step::Recast]),
                Ask(
                    "way",
                    "What's the quickest way to the dam?",
                    trust,
                    vec![say("Wren", "Over the allotments, behind the water butt. Five minutes. The bank walk takes eight."), Step::Ever("allotments".into())],
                ),
                Ask("crake", "What's Mr Crake like?", trust, vec![say("Wren", "He thinks he owns the place. He's at the inn by twenty past eleven every night, for cards. He's never missed.")]),
                Ask("doctor", "What's Dr Hale like?", trust, vec![say("Wren", "He's all right. He used to whistle on his rounds. He stopped when Mrs Hale got ill.")]),
                Ask(
                    "lane",
                    "Who lives on Church Lane?",
                    trust && self.has("prints"),
                    learn(vec![say("Wren", "Mr Tamblin, Mrs Sedge and the doctor. And the station's back door is there. Why?")], &["backs"]),
                ),
            ],
            "nell" => vec![
                Ask(
                    "quill",
                    "Did you know Inspector Quill?",
                    true,
                    vec![say("Nell", "Twenty years he had that room, every November. He had a watch just like yours. Oh. That's his, isn't it? I am sorry, love.")],
                ),
                Ask(
                    "ill",
                    "Is anybody ill?",
                    true,
                    learn(vec![say("Nell", "Only poor Mrs Hale. Diphtheria, nine days now. The doctor sits with her and won't let a soul in. He says she won't see the morning.")], &["ill"]),
                ),
                Ask(
                    "tamblin",
                    "What about the clockmaker?",
                    true,
                    learn(
                        vec![
                            say("Nell", "His wife was ill, two winters ago. Dr Hale sat up with her for eleven nights, and she's right as rain."),
                            say("Nell", "Tamblin hadn't two pennies. I never did hear how he paid for it."),
                        ],
                        &["bill"],
                    ),
                ),
                Ask("crake", "What's Mr Crake like?", true, vec![say(
                    "Nell",
                    if self.present("inn", "crake_inn") {
                        "He loses at cards and says he let them win. There he sits."
                    } else if self.now < 21 {
                        "He loses at cards and says he let them win. He'll be in at twenty past."
                    } else {
                        "He loses at cards and says he let them win. He's late tonight. He's never late."
                    },
                )]),
                Ask("break", "The dam is going to break.", true, vec![say("Nell", "Then you'd better have something hot first.")]),
            ],
            "driver" => vec![
                Ask(
                    "train",
                    "Is there a train?",
                    true,
                    learn(
                        vec![
                            say("Driver", "The night train. But there's water on the line, so it'll be sat at the Cutting till that's gone."),
                            say("Driver", "You could walk there. It's forty minutes, and forty back."),
                        ],
                        &["cutting"],
                    ),
                ),
                Ask("alone", "Did you bring anybody else tonight?", true, vec![say("Driver", "Just you. And the four o'clock had nobody at all, only a box of books for the post office.")]),
            ],
            "crake" => vec![
                Ask(
                    "handle",
                    "Where's the sluice handle?",
                    self.has("sluice"),
                    vec![
                        say("Crake", "Away being mended. These things take time."),
                        line(if self.crake_in() { "He looks at the safe, and then as if he hadn't." } else { "He plays a card without looking at it. It's the wrong one." }),
                    ],
                ),
                Ask("dam", "The dam breaks at midnight.", true, vec![say("Crake", "It's stood for fifty years. You've been listening to Fenn.")]),
                Ask("safe", "What's in the safe?", self.crake_in(), vec![say("Crake", "Money. What did you think, cheese?")]),
                Ask(
                    "cellar",
                    "Your cellar is flooding.",
                    self.has("cellar") && self.crake_in(),
                    vec![say("Crake", "My machines!"), line("He goes down the cellar stairs three at a time. He doesn't stop for his hat."), Step::Set("cellar"), Step::Recast],
                ),
            ],
            "ivy" => vec![
                Ask("late", "Do you get many wires this late?", true, vec![say("Ivy", "One or two. Anything that comes after eleven goes in the tray till seven. Those are the rules.")]),
                Ask("private", "What does a wire say?", self.now >= 20, vec![say("Ivy", "That's for whoever it's addressed to. At seven.")]),
                Ask("by", "Did anyone go by at eleven?", crossed, learn(vec![say("Ivy", "I was sending until six minutes past. You could have led an elephant through.")], &["sending"])),
                Ask(
                    "book",
                    "Do you know a book called The Salt Road?",
                    self.has("ending") || self.has("book"),
                    learn(vec![say("Ivy", "That's Mrs Hale's. It came on the four o'clock bus, brand new, with the pages still joined. The doctor fetched it at six.")], &["new"]),
                ),
            ],
            "dobbs" => vec![
                Ask("break", "The dam is going to break.", !self.noted(), vec![say("Dobbs", "Have you got that in writing?")]),
                Ask("round", "Where are you at eleven?", !self.noted(), vec![say("Dobbs", "I sweep the mats, front and back, and then I go once round the square. Five minutes. Every night.")]),
                Ask("past", "Let me past.", self.noted(), vec![say("Dobbs", "Not tonight. I've had a note.")]),
                Ask("who", "Who sent the note?", self.noted(), vec![say("Dobbs", "It wasn't signed. But it was very good handwriting.")]),
                Ask(
                    "by",
                    "Has anyone gone by?",
                    self.noted() && self.map == "bank",
                    if self.now >= 29 && !self.beaten() {
                        learn(vec![say("Dobbs", "Nobody. Only the doctor, coming back from a call. That was at 11:29.")], &["passed"])
                    } else {
                        vec![say("Dobbs", "Nobody at all.")]
                    },
                ),
            ],
            "tamblin" => vec![
                Ask(
                    "bell",
                    "Where does the bell come from?",
                    true,
                    learn(vec![say("Tamblin", "Out of the water. It hung in Old Lowmere and went under with the rest. They sent a diver down for it the summer after.")], &["bell"]),
                ),
                Ask(
                    "watch",
                    "Do you know this watch?",
                    true,
                    learn(vec![say("Tamblin", "Know it? I made it. That's metal off the bell's own lip. There's a little bell on the back, see? I made two.")], &["two"]),
                ),
                Ask("other", "Who has the other one?", self.has("two"), vec![say("Tamblin", "That's between him and me. A man's debts are private.")]),
            ],
            "sedge" => vec![
                Ask("listen", "What are you listening for?", true, vec![say("Mrs Sedge", "The bell. I was born under that water. Old Lowmere. They gave us a week to get out and then they let it in.")]),
                Ask(
                    "rang",
                    "Did the bell ring, that night?",
                    self.knows("ask_sedge_listen"),
                    learn(
                        vec![
                            say("Mrs Sedge", "Under the water, at midnight. My mother always said we had that hour over again."),
                            say("Mrs Sedge", "Nobody knew it but the sexton. He had his watch going. He was never right after."),
                        ],
                        &["sexton"],
                    ),
                ),
                Ask("go", "You should get to high ground.", true, vec![say("Mrs Sedge", "I moved for that water once. I'm not moving twice.")]),
                Ask(
                    "by",
                    "Has anyone gone by?",
                    true,
                    if crossed && self.now >= 29 && !self.beaten() {
                        learn(
                            vec![say(
                                "Mrs Sedge",
                                if self.now < 33 {
                                    "Dr Hale, just now, from the dam. He said good evening. He always does."
                                } else {
                                    "Dr Hale, about half past, from the dam. He said good evening. He always does."
                                },
                            )],
                            &["passed"],
                        )
                    } else {
                        vec![say("Mrs Sedge", "Not a soul. Who'd be out in this?")]
                    },
                ),
            ],
            "fenn" => vec![
                Ask(
                    "crack",
                    "Is the dam sound?",
                    true,
                    vec![
                        say("Fenn", "No. There's a crack, down in the gallery. I've told Mr Crake three times. He's paid to see to it."),
                        say(
                            "Fenn",
                            match (self.is("key"), self.map.as_str()) {
                                (true, _) => "You've got the key. Go and look at it.",
                                (_, "cottage") => "The key's on that hook, if you want to look.",
                                _ => "The key's in my cottage, if you want to look.",
                            },
                        ),
                    ],
                ),
                Ask(
                    "sluice",
                    "Can't you let some water out?",
                    true,
                    learn(
                        vec![
                            say("Fenn", "Through the sluice, yes. If it was open by twenty to twelve she'd hold."),
                            say(
                                "Fenn",
                                if self.map == "top" {
                                    "It takes two. One turns this wheel, and one pulls the lever in the gallery. But the wheel's no good without its handle."
                                } else {
                                    "It takes two. One turns the wheel on top, and one pulls the lever in the gallery. But the wheel's no good without its handle."
                                },
                            ),
                        ],
                        &["sluice"],
                    ),
                ),
                Ask("handle", "Where's the handle?", self.has("sluice"), learn(vec![say("Fenn", "Mr Crake took it away in September. It'll be in his safe, at the mill. That man locks up his sandwiches.")], &["safe"])),
                Ask(
                    "why",
                    "Why would he take it?",
                    self.has("safe"),
                    learn(vec![say("Fenn", "Open the sluice and the race fills up, and his cellar with it. He's got new machines down there. He's scared to death for them.")], &["cellar"]),
                ),
                Ask(
                    "overflow",
                    "Where does all this water go?",
                    true,
                    learn(vec![say("Fenn", "Over the side, and across the railway at the Cutting. Open the sluice and that stops. The line'd be clear in half an hour.")], &["overflow"]),
                ),
                Ask(
                    "still",
                    "Could it break with the sluice open?",
                    self.has("opened") && !self.has("race"),
                    learn(
                        vec![
                            say("Fenn", "Only if the race gate was down, at the mill. Then the water's got nowhere to go, and it backs up."),
                            say("Fenn", "But it's been tied up for years. You'd have to cut the rope."),
                        ],
                        &["race"],
                    ),
                ),
                Ask(
                    "splash",
                    "Did you hear a splash?",
                    self.robbed() && self.now >= 22,
                    learn(vec![say("Fenn", "Over at the far end of the dam, about twenty past. I took it for a fish. It wasn't a fish, was it?")], &["splash"]),
                ),
                Ask("give", "Here's the handle.", self.map == "top" && self.is("handle") && !self.is("fitted"), self.fit("You")),
            ],
            "doctor" => vec![
                Ask(
                    "ill",
                    "How is your wife?",
                    true,
                    learn(
                        vec![
                            say("Dr Hale", "It's diphtheria. Nine days. There's a serum for it, and the fever hospital has none to send."),
                            say("Dr Hale", "She won't see the morning. I've stopped thinking of it as a thing I can change."),
                        ],
                        &["ill"],
                    ),
                ),
                Ask("read", "Do you read to her?", true, learn(vec![say("Dr Hale", "The Salt Road. I'm reading it to her. She marries the ferryman, in the end.")], &["ending"])),
                Ask("out", "Have you been out tonight?", true, learn(vec![say("Dr Hale", "No. I've been with her since ten o'clock.")], &["denies"])),
                Ask(
                    "time",
                    "Have you got the time?",
                    true,
                    vec![line("His hand goes to his waistcoat pocket. Then he looks at the clock on the wall instead."), say("Dr Hale", "I'm afraid I haven't a watch.")],
                ),
                Ask(
                    "break",
                    "The dam breaks at midnight.",
                    true,
                    vec![say("Dr Hale", "Then you should get up the hill, Inspector."), line("He doesn't ask how you know. He only looks tired.")],
                ),
            ],
            "pearl" => vec![
                Ask(
                    "where",
                    "Where's the doctor?",
                    true,
                    learn(vec![say("Pearl", "He went out as the clock struck eleven. I heard the front door. He thinks I'm asleep. Let him think it.")], &["out"]),
                ),
                Ask(
                    "book",
                    "What are you reading?",
                    true,
                    vec![say("Pearl", "The Salt Road. It only came today, and I'm on chapter two. Don't tell me how it ends.")],
                ),
                Ask(
                    "watch",
                    "Has your husband got a watch?",
                    true,
                    learn(vec![say("Pearl", "He takes my pulse by it. It's an ugly old thing with a bell cut into the back. He won't be parted from it."), line("You look at the back of yours. There's a bell.")], &["watch"]),
                ),
                Ask("how", "How do you feel?", true, vec![say("Pearl", "Like the worst sore throat in the world. Anselm looks worse. He looks as if he'd been awake for a year.")]),
            ],
            _ => vec![],
        }
    }

    /// The handle goes on the wheel.
    pub(super) fn fit(&self, by: &str) -> Vec<Step> {
        let mut out = vec![];
        if by == "Wren" {
            out.push(say("Wren", "Give me the handle. I'll run it up to Fenn. You do the lever."));
            out.push(line("She goes up the steps two at a time. After a while a lantern swings, on top of the dam."));
            out.push(Step::Unset("along"));
        } else {
            out.push(say("Fenn", "Where did you... No, never mind. Get down to the gallery. I'll turn when I feel the lever go."));
        }
        out.extend([Step::Set("fitted"), Step::Recast]);
        out
    }

    /// Use something from the notebook on someone.
    pub fn show(&self, who: &'static str, id: &str) -> Vec<Step> {
        if who == "door" {
            return self.prove(id);
        }
        if who == "choice" {
            return self.argue(id);
        }
        let mut out = self.reply(who, id);
        out.extend([Step::Pass(1), Step::Menu(who)]);
        out
    }

    pub(super) fn reply(&self, who: &str, id: &str) -> Vec<Step> {
        match (who, id) {
            ("wren", "button") if !self.is("trust") => vec![
                line("\"In your left pocket,\" you say, \"there's a brass button off your dad's coat.\""),
                say("Wren", "Nobody knows that. I've never shown anybody that."),
                line("You tell her about the hour. She listens to all of it."),
                say("Wren", "Then we've got till midnight. What do we do?"),
                Step::Set("trust"),
            ],
            ("wren", _) if !self.is("trust") => vec![say("Wren", "Why are you telling me? I don't know you.")],
            ("wren", "crossing" | "asked") => vec![say("Wren", "A black umbrella? That's half the town. A broken one, though. Somebody will have it drying by their door.")],
            ("wren", "prints" | "note" | "swept") => learn(
                vec![say(
                    "Wren",
                    if self.map == "lane" {
                        "The back door? You get to it from this lane. There's only Mr Tamblin, Mrs Sedge and the doctor on it."
                    } else {
                        "The back door? That's on Church Lane. There's only Mr Tamblin, Mrs Sedge and the doctor down there."
                    },
                )],
                &["backs"],
            ),
            ("wren", "empty" | "race" | "opened") => vec![say("Wren", "But everybody does the same thing every time. You said so. So who doesn't?")],
            ("wren", "rib" | "passed" | "coat" | "watch") => vec![say("Wren", "Dr Hale? He set my arm when I was six. You'd better be sure.")],
            ("wren", "wire" | "letter") => vec![say("Wren", "Does he know? Has anybody told him?")],
            ("dobbs", "repair") => vec![say("Dobbs", "Nine hundred pounds? That's fraud, that is. I'll take it all down. It'll be about an hour.")],
            ("dobbs", "note") if self.noted() => vec![say("Dobbs", "That's the one. In writing.")],
            ("dobbs", _) => vec![say("Dobbs", "I'd need that in writing.")],
            ("crake", "crack") => vec![say("Crake", "There's no crack. A lot of money was paid for there to be no crack."), line("He mops his face.")],
            ("crake", "repair") => vec![line("He goes the colour of flour."), say("Crake", "I was going to do it in the spring.")],
            ("crake", "code") => vec![say("Crake", "What are those? Are those meant to mean something?"), line("He has stopped blinking.")],
            ("crake", "empty" | "race" | "opened") => vec![say("Crake", "Not me! Why would I burgle my own safe?")],
            ("crake", _) => vec![say("Crake", "Is that supposed to interest me?")],
            ("fenn", "crack") => vec![say("Fenn", "You've been in there. Then you know. The ninth rib. It was a finger wide in August.")],
            ("fenn", "repair") => vec![say("Fenn", "Nine hundred. And he told me there wasn't a penny.")],
            ("fenn", "opened") => vec![say("Fenn", "Open, and it still went? Then somebody shut the race gate. There's no other way."), Step::Learn("race")],
            ("fenn", _) => vec![say("Fenn", "I only know about water.")],
            ("tamblin", "bill" | "ledger" | "watch") => vec![say("Tamblin", "I'd have given him ten watches. She was blue, and he wouldn't let her go.")],
            ("tamblin", "sexton" | "again") => vec![say("Tamblin", "That's what they say about that metal. I never wind mine. I sold them both.")],
            ("tamblin", _) => vec![say("Tamblin", "I do clocks.")],
            ("sedge", "again" | "two" | "asked") => vec![line("She takes hold of your sleeve."), say("Mrs Sedge", "Then you've got your watch going. Whoever winds it knows. That's what the sexton said.")],
            ("sedge", _) => vec![say("Mrs Sedge", "I couldn't tell you, dear.")],
            ("ivy", "wire") => vec![say("Ivy", "How do you know what... That's private. It goes out at seven.")],
            ("ivy", _) if self.map == "inn" => vec![say("Ivy", "Not over my supper, thank you.")],
            ("ivy", _) => vec![say("Ivy", "That's no business of the post office.")],
            ("nell", _) => vec![say("Nell", "I wouldn't know about that, love. Ask me about people.")],
            ("driver", _) => vec![say("Driver", "I just do the driving.")],
            ("pearl", "wire" | "letter") => vec![say("Pearl", "From Dr Marsh? He's to have that at once! But I can't get to the stairs. You'll have to find him.")],
            ("pearl", _) => vec![say("Pearl", "Ask Anselm. He knows everything, lately.")],
            ("doctor", "rib" | "crossing" | "asked") => vec![say("Dr Hale", "In this wind, half the umbrellas in town are broken.")],
            ("doctor", "coat") => vec![say("Dr Hale", "I went out to the pump. For water.")],
            ("doctor", "passed") => vec![say("Dr Hale", "I'm often on the bank walk. They'll have mixed up the nights.")],
            ("doctor", "book" | "new") => vec![say("Dr Hale", "I guessed how it ends. One can, with that sort of book.")],
            ("doctor", "watch" | "ledger" | "bill" | "two") => vec![say("Dr Hale", "I had one once. I must have put it down somewhere.")],
            ("doctor", "out" | "denies") => vec![say("Dr Hale", "She has a high fever. She hears a good many things.")],
            ("doctor", "wire" | "letter") => vec![line("He looks at you for a long time."), say("Dr Hale", "I don't know who told you that name. It's a cruel thing to make up. Good night.")],
            ("doctor", _) => vec![say("Dr Hale", "I don't see what I can do about that.")],
            _ => vec![],
        }
    }
}

const ID: [&str; 11] = ["wren", "nell", "driver", "crake", "ivy", "dobbs", "tamblin", "sedge", "fenn", "doctor", "pearl"];

/// The flag that somebody has been greeted in this hour.
fn met(who: &str) -> &'static str {
    match who {
        "wren" => "met_wren",
        "nell" => "met_nell",
        "driver" => "met_driver",
        "crake" => "met_crake",
        "ivy" => "met_ivy",
        "dobbs" => "met_dobbs",
        "tamblin" => "met_tamblin",
        "sedge" => "met_sedge",
        "fenn" => "met_fenn",
        "doctor" => "met_doctor",
        _ => "met_pearl",
    }
}
