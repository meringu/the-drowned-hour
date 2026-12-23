//! The notebook: everything there is to find out. An entry says what was seen or heard, when and where, and never what it means.

pub struct Fact {
    pub id: &'static str,
    pub section: &'static str,
    pub title: &'static str,
    pub text: &'static str,
}

/// The notebook's pages, in order.
pub const SECTIONS: [&str; 4] = ["The hour", "The dam", "Seen", "Heard"];

pub fn fact(id: &str) -> Option<&'static Fact> {
    FACTS.iter().find(|f| f.id == id)
}

const fn f(id: &'static str, section: &'static str, title: &'static str, text: &'static str) -> Fact {
    Fact { id, section, title, text }
}

pub const FACTS: &[Fact] = &[
    f("again", "The hour", "It's eleven again", "At midnight you drowned. Then you were on the bus, and it was eleven. Everyone does the same things over again."),
    f("asked", "The hour", "A man asked the time", "In the first hour a man at the bus stop asked you the time, and you wound the watch. His umbrella had a broken rib. He hasn't been there since."),
    f("sexton", "The hour", "Old Lowmere's hour", "Mrs Sedge: the night Old Lowmere was drowned the bell rang under the water, and they had the hour over again. Only the sexton knew. He had his watch going."),
    f("bell", "The hour", "The bell", "Tamblin: the tower's bell comes from Old Lowmere. It went under with the village, and a diver brought it up the summer after."),
    f("two", "The hour", "Two watches", "Tamblin made your watch out of metal filed off the bell. He made two."),
    f("ledger", "The hour", "Paid with a watch", "Tamblin's account book: \"Two watches, bell metal. One to Inspector Quill. One, February, to settle a bill.\""),
    f("breaks", "The dam", "Two minutes to midnight", "That's when the dam breaks."),
    f("crack", "The dam", "The crack", "At the ninth rib of the gallery inside the dam there's a crack you can put your hand in. Water comes through it."),
    f("sluice", "The dam", "The sluice", "Fenn: open the sluice by 11:40 and the dam will hold. The wheel on top and the lever in the gallery have to turn together. The wheel's handle is gone."),
    f("safe", "The dam", "The handle", "Fenn: Mr Crake took the sluice handle away in September. He'll have it in the safe at the mill."),
    f("cellar", "The dam", "Crake's cellar", "Fenn: open the sluice and the race fills up, and Crake's cellar with it. He has new machines down there."),
    f("overflow", "The dam", "The overflow", "Fenn: the overflow runs across the railway at the Cutting. Open the sluice and it stops, and the line is clear in half an hour."),
    f("opened", "The dam", "It still broke", "You opened the sluice in time, and the dam broke all the same."),
    f("race", "The dam", "The race gate", "The race gate at the mill was dropped, so the water from the sluice had nowhere to go. Somebody did that by hand."),
    f("code", "Seen", "7, 19, 4", "The numbers of Mr Crake's safe. You saw him turn them through the office window at 11:10."),
    f("repair", "Seen", "The second account book", "In Mr Crake's safe: nine hundred pounds, received, to mend the dam. Nothing spent."),
    f("empty", "Seen", "The safe was empty", "This time somebody was at Mr Crake's safe before you, at 11:14. The handle is gone. Before, it was always there."),
    f("crossing", "Seen", "Somebody at 11:05", "Somebody with a broken black umbrella came out of Church Lane at 11:05 and took the mill road. They never used to."),
    f("shape", "Seen", "Behind the wheel", "Somebody was hiding behind the mill wheel at 11:11."),
    f("splash", "Seen", "A splash", "At 11:22 somebody dropped something heavy into the reservoir from the top of the dam."),
    f("prints", "Seen", "Wet footprints", "They come into the police station by the back door, the one on Church Lane, and go out the same way."),
    f("rib", "Seen", "The doctor's umbrella", "The umbrella in Dr Hale's surgery is black, and one of its ribs is broken."),
    f("coat", "Seen", "The doctor's coat", "Dr Hale's coat was dripping on its hook at 11:35."),
    f("book", "Seen", "Pearl's book", "The Salt Road, by Pearl Hale's bed. After chapter two the pages are still joined. Nobody can have read them."),
    f("letter", "Seen", "The hospital's letter", "In Dr Hale's desk, from a Dr Marsh at the fever hospital: \"No serum before the 19th. I will send it the hour I have it.\" Today is the 19th."),
    f("wire", "Heard", "The wire", "It came at 11:20: PARCEL FOR HALE ON NIGHT TRAIN. HELD AT CUTTING, WATER ON LINE. MARSH. Ivy put it by for the morning."),
    f("button", "Heard", "Wren's button", "In her left pocket Wren has a brass button off her father's coat. She has never shown anybody."),
    f("note", "Heard", "The note", "\"A stranger means to damage the dam tonight.\" It was on the police station's back mat at five past eleven. There was never a note before."),
    f("swept", "Heard", "The mat", "Constable Dobbs swept the back mat at eleven, and there was nothing on it. At 11:05 there was the note."),
    f("backs", "Heard", "Church Lane", "Wren: three people live on Church Lane. Mr Tamblin, Mrs Sedge and the doctor."),
    f("ladder", "Heard", "Up the ladder", "Tamblin is up his ladder oiling the clock until a quarter past eleven."),
    f("sending", "Heard", "Ivy's tape", "The tape says Ivy was sending without a break from 11:00 to 11:06."),
    f("bill", "Heard", "Tamblin's bill", "Nell: two winters ago Dr Hale sat up eleven nights with Tamblin's wife. Tamblin had no money, and nobody knows how he paid."),
    f("ill", "Heard", "Pearl Hale", "The doctor's wife has had diphtheria for nine days. He says she won't see the morning."),
    f("denies", "Heard", "\"Since ten o'clock\"", "Dr Hale says he has been at his wife's bedside since ten and hasn't left the house."),
    f("ending", "Heard", "The Salt Road", "Dr Hale is reading his wife The Salt Road. He says she marries the ferryman in the end."),
    f("new", "Heard", "A new book", "Ivy: Mrs Hale's book came by the four o'clock bus today, brand new, with its pages still joined."),
    f("out", "Heard", "The front door", "Pearl heard her husband go out as the clock struck eleven. He thinks she was asleep."),
    f("watch", "Heard", "The doctor's watch", "Pearl: he takes her pulse by an old watch with a little bell cut into the back. Yours has the same bell."),
    f("passed", "Heard", "On the bank walk", "Dr Hale came back from the dam along the bank walk at 11:29."),
    f("cutting", "Heard", "The Cutting", "The driver: the night train waits at the Cutting while there's water on the line. It's forty minutes on foot, and forty back."),
];
