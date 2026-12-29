// use rand::{rngs::ThreadRng, seq::SliceRandom};
// use std::collections::HashMap;
// use std::thread::Thread;
use std::{fmt, u8};

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub enum Suit {
    Blue,
    Red,
    Orange,
    Black,
    JokerR,
    JokerB,
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct Tile {
    pub value: u8,
    pub suit: Suit,
}
impl Tile {
    pub fn new(value: u8, suit: Suit) -> Tile {
        Tile {
            value: value,
            suit: suit,
        }
    }
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Suit::Black => write!(f, "A"),
            Suit::Orange => write!(f, "O"),
            Suit::Red => write!(f, "R"),
            Suit::Blue => write!(f, "U"),
            Suit::JokerR => write!(f, "JR"),
            Suit::JokerB => write!(f, "JB"),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}{}", self.value, self.suit)
    }
}

impl Default for Tile {
    fn default() -> Self {
        Tile {
            value: 1,
            suit: Suit::Black,
        }
    }
}
