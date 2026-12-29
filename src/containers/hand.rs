use crate::containers::stack::Stack;
use crate::containers::tile::Tile;
// use crate::containers::stack::Stack;
// use rand::{rngs::ThreadRng, seq::SliceRandom};
// use std::collections::HashMap;
// use std::thread::Thread;
// use std::{fmt, u8};

#[derive(Clone)]
pub struct Hand {
    pub tiles: Vec<Tile>,
}

impl Hand {
    pub fn new() -> Hand {
        Hand { tiles: Vec::new() }
    }

    pub fn draw_tiles(&mut self, current_stack: &mut Stack, to_draw: usize) {
        if current_stack.num_tiles < to_draw {
            return;
        }

        for _ in 0..to_draw {
            let curr_last = current_stack.tile_stack.last().unwrap();
            self.tiles.push(curr_last.clone());
            current_stack.tile_stack.pop();
        }
    }

    pub fn sort_by_number(&mut self) {
        self.tiles.sort_by(|a, b| a.value.cmp(&b.value));
    }

    pub fn sort_by_suit(&mut self) {
        self.tiles.sort_by(|a, b| a.suit.cmp(&b.suit));
    }
}

impl Default for Hand {
    fn default() -> Self {
        Hand::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::containers::hand::Hand;
    use crate::containers::stack::Stack;
    use crate::containers::tile::{Suit, Tile};

    #[test]
    fn test_draw_tiles() {
        //1. generate stack
        let mut rng = rand::rng();
        let mut stack = Stack::new(13, 4, &mut rng);
        let mut hand = Hand::new();
        //2. draw a hand
        hand.draw_tiles(&mut stack, 14);
        //3. assert size of hand
        assert_eq!(hand.tiles.len(), 14);
        //4. assert size of stack now that player has drawn
        assert_eq!(stack.tile_stack.len(), 106 - 14);
    }

    #[test]
    fn test_sorting_num() {
        let test_hand = vec![
            Tile::new(8, Suit::Blue),
            Tile::new(10, Suit::Blue),
            Tile::new(5, Suit::Red),
            Tile::new(1, Suit::Orange),
        ];
        let mut hand = Hand { tiles: test_hand };
        hand.sort_by_number();
        assert_eq!(
            hand.tiles,
            vec![
                Tile::new(1, Suit::Orange),
                Tile::new(5, Suit::Red),
                Tile::new(8, Suit::Blue),
                Tile::new(10, Suit::Blue),
            ]
        );
    }

    #[test]
    fn test_sorting_suit() {
        let test_hand = vec![
            Tile::new(1, Suit::Orange),
            Tile::new(1, Suit::Blue),
            Tile::new(1, Suit::Red),
            Tile::new(1, Suit::Black),
        ];
        let mut hand = Hand { tiles: test_hand };
        hand.sort_by_suit();
        assert_eq!(
            hand.tiles,
            vec![
                Tile::new(1, Suit::Blue),
                Tile::new(1, Suit::Red),
                Tile::new(1, Suit::Orange),
                Tile::new(1, Suit::Black),
            ]
        );
    }

    #[test]
    fn sort_by_both() {
        // order by the sorter is Blue, Red, Orange, Black
        let test_hand = vec![
            Tile::new(1, Suit::Red),
            Tile::new(5, Suit::Blue),
            Tile::new(10, Suit::Red),
            Tile::new(5, Suit::Blue),
            Tile::new(12, Suit::Blue),
            Tile::new(1, Suit::Black),
            Tile::new(5, Suit::Orange),
            Tile::new(11, Suit::Orange),
        ];
        let mut hand = Hand { tiles: test_hand };
        hand.sort_by_number();
        hand.sort_by_suit();

        assert_eq!(
            hand.tiles,
            vec![
                Tile::new(5, Suit::Blue),
                Tile::new(5, Suit::Blue),
                Tile::new(12, Suit::Blue),
                Tile::new(1, Suit::Red),
                Tile::new(10, Suit::Red),
                Tile::new(5, Suit::Orange),
                Tile::new(11, Suit::Orange),
                Tile::new(1, Suit::Black),
            ]
        )
    }
}
