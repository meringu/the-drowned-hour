//! The last hour: who is behind the gallery's door, what proves it, and what is chosen.

use super::{LAST_CHANCE, Step, Story, answer, line, say};

/// The endings: the name `Step::End` has for it, the picture its credits roll over, its last words, and the hint the credits give
/// until it has been seen.
pub const ENDINGS: [(&str, &str, [&str; 2], &str); 3] = [
    ("midnight", "textures/scenes/midnight.png", ["At one minute past midnight it stopped raining.", "Lowmere is still there."], "One ending starts with the lever."),
    ("hour", "textures/scenes/flood.png", ["The last bus to Lowmere. It has rained all week.", "Two minutes past eleven."], "One ending starts with doing nothing."),
    (
        "quarter",
        "textures/scenes/train.png",
        ["Pearl Hale read The Salt Road to the end.", "She says he spoiled it."],
        "One ending needs something that comes at 11:20, and somebody who has to be told.",
    ),
];

/// What shows that the doctor remembers, or was where he says he wasn't.
pub const PROOFS: [&str; 8] = ["rib", "coat", "passed", "book", "ending", "watch", "out", "new"];
/// How many it takes.
pub const ENOUGH: usize = 3;

const TOO_LATE: &str = "It's past twenty to twelve. It wouldn't hold now, whoever pulled the lever.";

impl Story {
    /// The gallery's door, bolted from the inside.
    pub(super) fn bolted(&self) -> Vec<Step> {
        if !self.is("fitted") {
            return vec![
                line("The door is bolted from the inside. There's a light under it, and somebody standing in the light."),
                line("Before anything else, the handle has to get up to Fenn."),
            ];
        }
        if self.now > LAST_CHANCE {
            return vec![line("The door is bolted from the inside."), line(TOO_LATE)];
        }
        if self.is("named") {
            return vec![say("Dr Hale", "I'm still here."), Step::Then(|s| s.ask_proof())];
        }
        let wrong = || {
            vec![
                line("Nobody answers. There's only the water."),
                Step::Pass(3),
                Step::Then(|s| if s.now > LAST_CHANCE { vec![line(TOO_LATE)] } else { s.bolted() }),
            ]
        };
        vec![
            line("The door is bolted from the inside. There's a light under it, and somebody standing in the light."),
            line("Whoever it is, they've lived this hour before. You could call them by their name."),
            Step::Choose(vec![
                answer("\"Mr Crake!\"", wrong()),
                answer("\"Constable Dobbs!\"", wrong()),
                answer("\"Mr Tamblin!\"", wrong()),
                answer(
                    "\"Dr Hale!\"",
                    vec![
                        line("The light under the door moves."),
                        say("Dr Hale", "I'm at home with my wife. Anybody will tell you so. What makes you think I'm not?"),
                        Step::Set("named"),
                        Step::Then(|s| s.ask_proof()),
                    ],
                ),
                answer("\"Ivy!\"", wrong()),
                answer("Say nothing", vec![]),
            ]),
        ]
    }

    fn ask_proof(&self) -> Vec<Step> {
        vec![Step::Choose(vec![answer("Use the notebook...", vec![Step::Pick("door")]), answer("Go away", vec![])])]
    }

    fn proven(&self) -> usize {
        self.flags.iter().filter(|f| f.starts_with("proof_")).count()
    }

    /// Something from the notebook, through the door.
    pub(super) fn prove(&self, id: &str) -> Vec<Step> {
        let (flag, text) = match id {
            "rib" | "crossing" => ("proof_rib", "It's a broken umbrella. ... Yes. All right. It's mine."),
            "asked" => ("proof_asked", "You remember that? It was the first new thing I'd done in a year. I only wanted to hear somebody say something else."),
            "coat" => ("proof_coat", "You were in my surgery, then. While it dried."),
            "passed" => ("proof_passed", "I say good evening to Mrs Sedge every time. It seemed rude not to."),
            "book" | "ending" | "new" => ("proof_book", "I must have read it to her two hundred times. I cut the pages every time, too."),
            "watch" | "two" | "ledger" | "bill" => ("proof_watch", "He made two. I'd wondered where the other one went."),
            "out" | "denies" => ("proof_out", "She was awake? She never told me that. Not once."),
            _ => {
                let mut out = vec![say("Dr Hale", "I don't see what that has to do with me.")];
                out.extend(Self::after_proof());
                return out;
            }
        };
        if self.is(flag) {
            let mut out = vec![say("Dr Hale", "You've said that.")];
            out.extend(Self::after_proof());
            return out;
        }
        let mut out = vec![say("Dr Hale", text), Step::Set(flag)];
        out.extend(Self::after_proof());
        out
    }

    fn after_proof() -> Vec<Step> {
        vec![
            Step::Pass(1),
            Step::Then(|s| {
                if s.proven() >= ENOUGH {
                    vec![
                        line("Nothing, for a while. Then the bolt goes back."),
                        say("Dr Hale", "You had better come in. You're the first person I've talked to in a very long time."),
                        Step::Set("unlocked"),
                        Step::Walk("gallery".into()),
                        Step::Recast,
                        Step::Then(|s| s.confession()),
                    ]
                } else if s.now > LAST_CHANCE {
                    vec![say("Dr Hale", "It's gone twenty to, Inspector. It wouldn't hold now. I am sorry.")]
                } else {
                    s.ask_proof()
                }
            }),
        ]
    }

    pub(super) fn confession(&self) -> Vec<Step> {
        if self.is("confessed") {
            return vec![say("Dr Hale", "Well?"), Step::Then(|s| s.choice())];
        }
        vec![
            line("He's standing at the lever. The iron pin that holds it is in his hand."),
            say("Dr Hale", "The first night, I was taking her pulse by that watch when the water came. Then it was eleven again, and she was alive."),
            say("Dr Hale", "I didn't break the dam. That was Crake, and the rain. I only see to it that nobody mends it."),
            say("Dr Hale", "Out there she dies tonight. In here nobody ever does. They all have their supper, and it's over before they know."),
            line("He holds out the pin."),
            say("Dr Hale", "I won't fight you for it. I'm a doctor. But if you do it, you do it. I can't."),
            Step::Set("confessed"),
            Step::Then(|s| s.choice()),
        ]
    }

    fn choice(&self) -> Vec<Step> {
        vec![Step::Choose(vec![
            answer("Take the pin and pull the lever", midnight()),
            answer("Leave the lever alone", hour()),
            answer("Use the notebook...", vec![Step::Pick("choice")]),
        ])]
    }

    /// Something from the notebook, before the choice.
    pub(super) fn argue(&self, id: &str) -> Vec<Step> {
        let mut out = match id {
            "wire" => vec![
                say("Dr Hale", "Marsh. I have never said that name to you. I've never said it to anybody, in here."),
                line("He asks you to say it again, all of it, and you do."),
                say("Dr Hale", "Every night at twenty past eleven. And I never once asked. I thought I knew what everybody had to say."),
                say("Dr Hale", "But it's held at the Cutting. There's water on the line. It never gets here. There isn't time."),
                Step::Set("told"),
            ],
            "letter" if !self.is("told") => vec![say("Dr Hale", "The 19th. I know that letter by heart. Nothing came.")],
            "overflow" if self.is("told") => return quarter(),
            "cutting" if self.is("told") => vec![say("Dr Hale", "Forty minutes there, and forty back. That's what I mean. It can't be done in an hour.")],
            "sluice" if self.is("told") => vec![say("Dr Hale", "I know what the sluice does to the dam. What has it got to do with the train?")],
            _ => vec![say("Dr Hale", "That doesn't change anything for her.")],
        };
        out.push(Step::Then(|s| s.choice()));
        out
    }

    /// The notebook was closed without using anything.
    pub fn unpick(&self, who: &'static str) -> Vec<Step> {
        match who {
            "door" => self.ask_proof(),
            "choice" => self.choice(),
            _ => vec![Step::Menu(who)],
        }
    }
}

fn midnight() -> Vec<Step> {
    vec![
        line("You put the pin in, and pull. On top of the dam Fenn feels it go, and turns the wheel."),
        line("The water roars away under the floor. The wall stops humming."),
        line("Dr Hale listens to it. Then he goes home, and you let him."),
        Step::Flash("textures/scenes/midnight.png"),
        line("The clock in the square strikes twelve, and goes on to a minute past. Nobody in Lowmere looks up."),
        line("There's a light in the upstairs window on Church Lane. A little before six it goes out."),
        line("At seven Ivy opens the tray, and finds a wire for the doctor. PARCEL ON NIGHT TRAIN. It has been at the station since ten past twelve."),
        Step::End("midnight"),
    ]
}

fn hour() -> Vec<Step> {
    vec![
        line("You leave it. Neither of you says anything for a while."),
        say("Dr Hale", "Thank you. I'll read to her. There's time for a chapter or two."),
        Step::Flash("textures/scenes/flood.png"),
        line("At two minutes to midnight you don't run. The bell rings under the water."),
        line("The last bus to Lowmere. It has rained all week. There's a man at the bus stop, under a black umbrella."),
        say("Man", "Excuse me. Have you got the time?"),
        Step::End("hour"),
    ]
}

fn quarter() -> Vec<Step> {
    vec![
        line("You tell him where the overflow goes: across the railway, at the Cutting."),
        line("If the sluice is open the overflow stops. In half an hour the line is clear, and the train comes in."),
        say("Dr Hale", "After midnight."),
        line("After midnight. That's why it never came."),
        say("Dr Hale", "I've never seen a minute past twelve. I told myself I knew what was in it."),
        line("He puts the pin in himself. He pulls the lever with both hands."),
        line("The water roars away under the floor, and the wall stops humming. He's already running."),
        Step::Flash("textures/scenes/train.png"),
        line("The clock strikes twelve, and nothing happens. At ten past, the night train comes in, very wet."),
        line("There's a box on it no bigger than a loaf. The doctor doesn't wait for his change, or his hat."),
        line("At a quarter past twelve, by two watches, Pearl Hale has her serum."),
        line("Wren puts out the lamps at seven, and whistles. After a while somebody on Church Lane whistles back."),
        Step::End("quarter"),
    ]
}
