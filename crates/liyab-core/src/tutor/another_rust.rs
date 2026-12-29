//! "How do I clone hemp in Rust", "can rust be removed from metal": Rust is a game as well, and it is what iron gets in the rain.
//!
//! Round 27, 29 December 2026. Of 655 questions with that word that a search box suggests, some fifty are about one of these two, and "how to
//! god clone in rust" was answered with the trait Clone. She says which Rust she knows, and does not guess.

use super::wires::{is_in, plain};
use super::*;

/// Words of the game that stand in no question about the language.
const OF_THE_GAME: &str = "hemp berry berries zerg pve pvp fob zorp snowball raid raiding raids scrap sulfur airdrop bradley helicopter heli camper aiming targeting mlrs burst turret turrets crosshair painting \
    paintings steam ps4 ps5 xbox skins loot monument monuments cupboard furnace bodies died respawn teammate teammates clan roleplay singleplayer biweekly warfare twitch biome biomes hazmat players player steamcharts gameplay";
/// And what is said of it in more than one word.
const SAID_OF_THE_GAME: &[&str] = &[
    "god clone", "clone calculator", "clone breeder", "clone plants", "clone seeds", "clone plant", "clone seed", "drop box", "brain box", "bind box", "locked crate", "tool cupboard", "tc mean", "wipe mean", "fake sleep", "go sleep",
    "sleep without disconnecting", "without disconnecting", "join a server", "join server", "keep timing out", "keeps timing out", "launch error", "debug camera", "when you die", "last wipe", "next wipe", "mobile out", "mobile release", "mobile offline", "mobile download", "is mobile",
    "duplicate items", "on console", "in console edition", "why does happen", "why does form", "can kill you", "is fatal",
];
/// Words of the red dust on iron.
const OF_IRON: &str = "metal metals steel iron tetanus stain stains remover removed removal converter paint clothes orange brown infect infects spread spreads corrosion corrode proofing coating coatings \
    vinegar wd40 chemical chemically";
/// With one of these it is the language after all, unless a word of the game stands beside it.
const OF_THE_LANGUAGE: &str = "code coding program programs programming function functions trait traits struct structs enum enums vec vector string strings array arrays crate crates cargo compiler compile compiled macro macros variable \
    variables loop loops match lifetime lifetimes borrow ownership closure closures embedded esp32 esp8266 arduino pico stm32 microcontroller pin pins led sensor sensors serial language async thread threads generic generics panic iterator";

/// Whether a question with the word "rust" in it is about the game or about iron.
fn is_another(question: &str) -> bool {
    let words = plain(question);
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    // Bare metal is what a chip without an operating system is called.
    let is_bare_metal = words.windows(2).any(|pair| pair[0] == "bare" && pair[1] == "metal");
    if !says("rust rusted") || is_bare_metal || words.len() > 14 || question.contains(['`', '{', '(', '=', ';', '&']) {
        return false;
    }
    let line = format!(" {} ", words.iter().filter(|word| !matches!(word.as_str(), "in" | "a" | "the" | "rust")).cloned().collect::<Vec<_>>().join(" "));
    let is_whole = ["how to duplicate", "how to duplicate pc", "how to duplicate console", "how to duplicate items"].contains(&line.trim());
    let is_said = is_whole || SAID_OF_THE_GAME.iter().any(|said| line.contains(&format!(" {} ", said.split(' ').filter(|word| !matches!(*word, "in" | "a" | "the")).collect::<Vec<_>>().join(" "))));
    says(OF_THE_GAME) || is_said || says(OF_IRON) && !says(OF_THE_LANGUAGE)
}

/// Which Rust she knows, for who asks about another one.
pub(super) fn reply(question: &str) -> Option<Answer> {
    let related = ["why-rust", "begin-rust"].iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect();
    is_another(question).then(|| Answer { related, ..begun("Another Rust?", "another-rust").in_the_manner(Manner::Unknown) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_and_the_iron_are_no_language() {
        for question in [
            "how to clone hemp in rust",
            "how to god clone in rust",
            "rust clone calculator",
            "what does wipe mean in rust",
            "how to use camper vehicle module rust",
            "how to use targeting module in rust",
            "what is a drop box in rust",
            "what is a locked crate in rust",
            "how to fake sleep in rust",
            "why does rust keep crashing when i join a server",
            "can rust be removed from metal",
            "why is rust associated with tetanus",
            "is rust color orange",
            "why does rust form",
            "is rust converter paint effective",
            "how to import maps in rusted warfare",
        ] {
            assert!(reply(question).is_some(), "{question}");
        }
        for question in [
            "how to clone a struct in rust",
            "how to duplicate a vector in rust",
            "rust clone",
            "how to sleep in rust",
            "what is a crate in rust",
            "how do i use a module in rust",
            "rust remove element from vector",
            "how is a string formed in rust",
            "convert int to string in rust",
            "why does rust panic",
            "rust drop trait",
            "make a calculator in rust",
            "what happens when an iterator is dropped in rust",
            "why is my rust code slow",
            "my iron is hot",
            "bare metal rust",
            "what happens on overflow in rust",
            "how do i kill a task in rust",
        ] {
            assert!(reply(question).is_none(), "{question}");
        }
    }
}
