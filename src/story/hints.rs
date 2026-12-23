//! "Think it over": the question you are at, and three hints for it, each plainer than the last. Only read when asked for.

use super::Story;
use super::ending::{ENOUGH, PROOFS};

/// A question: its name, how the notebook puts it, and its hints.
pub struct Question {
    pub id: &'static str,
    pub text: &'static str,
    pub hints: [&'static str; 3],
}

const fn q(id: &'static str, text: &'static str, hints: [&'static str; 3]) -> Question {
    Question { id, text, hints }
}

const DAM: Question = q("dam", "Why does the dam break?", [
    "Somebody looks after the dam. Ask them.",
    "The keeper is on top of the dam until 11:45. It's eleven minutes from the square by the bank walk.",
    "Ask Fenn about the dam, about letting water out, about the handle, and why it was taken.",
]);
const SAFE: Question = q("safe", "How do you get into Crake's safe?", [
    "He knows the numbers. He'll use them sooner or later.",
    "He won't open it with you in the room. The office has a window.",
    "Be in the mill yard, outside the office, at 11:10.",
]);
const OPEN: Question = q("open", "How do you open the sluice in time?", [
    "Mr Crake leaves his office every night at the same time. The handle goes to Fenn.",
    "He goes at 11:14. From the mill, the race path is the short way to the dam. The gallery's key is in Fenn's cottage.",
    "Open the safe at 11:14, follow the race to the dam, take the handle up to Fenn, fetch the key, and pull the lever before 11:40.",
]);
const WHY: Question = q("why", "Why did it break with the sluice open?", [
    "Somebody knows where that water goes.",
    "Ask the keeper of the dam.",
    "Ask Fenn whether it could still break with the sluice open.",
]);
const CHANGED: Question = q("changed", "Who else isn't repeating?", [
    "Everybody does the same thing every hour, unless something makes them do another. What's different now?",
    "Look in at the police station just after eleven, and in Mr Crake's safe after 11:14.",
    "Be in the police station before 11:05 and look at the back door. Then ask Wren who lives on Church Lane.",
]);
const PROOF: Question = q("proof", "What proves it?", [
    "Somebody on Church Lane isn't at home when they say they are.",
    "Two people on Church Lane are out all hour, where you can see them. Visit the third while they're away, and again when they're back.",
    "Go into the surgery before 11:35 and up the stairs after 11:15: ask about the watch, look at the book. After 11:35 look at the umbrella and the coat.",
]);
const FIRST: Question = q("first", "How do you get to the safe first?", [
    "It's robbed at 11:14, when Mr Crake goes. He would have to go sooner.",
    "There's something at the mill he's more afraid for than his money. Fenn told you.",
    "Be in the office before 11:14, tell Mr Crake his cellar is flooding, and open the safe while he's gone.",
]);
const LAST: Question = q("last", "How does it end?", [
    "Get the handle first, and take it to Fenn. Then the gallery.",
    "Somebody has bolted themselves in. They'll answer to their name.",
    "Call Dr Hale, and use three things from the notebook that show he was out, or that he remembers.",
]);
const MISSED: Question = q("missed", "What has the doctor missed?", [
    "He thinks he knows everything that happens in this hour. Something happens at 11:20.",
    "Be in the post office at 11:20. Look in the doctor's desk while he's out. Ask Fenn where all the water goes.",
    "Before you choose at the lever, use the wire on him, and then the overflow.",
]);
const DONE: Question = q("done", "Nothing. It's a quarter past twelve.", [
    "You have seen the best of it.",
    "There are other ways for it to end. The credits say how they start.",
    "Good night.",
]);

/// Every question, for the tests.
#[cfg(test)]
pub fn questions() -> [&'static Question; 10] {
    [&DAM, &SAFE, &OPEN, &WHY, &CHANGED, &PROOF, &FIRST, &LAST, &MISSED, &DONE]
}

impl Story {
    /// Three proofs that hold up are in the notebook.
    fn enough(&self) -> bool {
        let kinds = [&["rib"][..], &["coat"], &["passed"], &["book", "ending"], &["watch"], &["out"]];
        debug_assert!(kinds.iter().flat_map(|k| k.iter()).all(|k| PROOFS.contains(k)));
        kinds.iter().filter(|k| k.iter().all(|f| self.has(f))).count() >= ENOUGH
    }

    /// The question you are at.
    pub fn question(&self) -> &'static Question {
        let ended = |e: &str| self.knows(&format!("seen_{e}"));
        if ended("quarter") {
            &DONE
        } else if ended("midnight") || ended("hour") {
            &MISSED
        } else if !self.crossed() {
            if !self.has("safe") {
                &DAM
            } else if !self.has("code") {
                &SAFE
            } else {
                &OPEN
            }
        } else if !self.has("race") {
            &WHY
        } else if !(self.has("empty") && self.has("backs")) {
            &CHANGED
        } else if !self.enough() {
            &PROOF
        } else if !self.is("handle") && !self.knows("got_first") {
            &FIRST
        } else {
            &LAST
        }
    }

    /// The hints read so far on the question you are at.
    pub fn hinted(&self) -> usize {
        self.hints.get(self.question().id).copied().unwrap_or(0)
    }

    /// One hint more.
    pub fn think(&mut self) {
        let n = self.hints.entry(self.question().id.into()).or_insert(0);
        *n = (*n + 1).min(3);
    }
}
