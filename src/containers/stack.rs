use crate::containers::tile::{Suit, Tile};
use rand::{rngs::ThreadRng, seq::SliceRandom};
// use std::collections::HashMap;
// use std::thread::Thread;
use std::u8;

pub struct Stack {
    pub tile_stack: Vec<Tile>,
    pub num_tiles: usize,
}
impl Default for Stack {
    fn default() -> Self {
        Stack::new(13, 4, &mut rand::rng())
    }
}

// impl Iterator for Stack{
//     fn len
// }

impl Stack {
    pub fn new(max_tile: usize, num_suits: usize, rng: &mut ThreadRng) -> Stack {
        let max_n: u8 = max_tile.try_into().unwrap();
        let mut test_vect: Vec<Tile> = Vec::with_capacity(max_tile * num_suits * 2 + 2);
        for i in 0..max_tile * num_suits * 2 {
            let n: u8 = i.try_into().unwrap();
            // print!("{}\n", (n / 13 ) % 4);
            match (n / 13) % 4 {
                1 => test_vect.push(Tile {
                    value: n % max_n + 1,
                    suit: Suit::Blue,
                }),
                2 => test_vect.push(Tile {
                    value: n % max_n + 1,
                    suit: Suit::Orange,
                }),
                3 => test_vect.push(Tile {
                    value: n % max_n + 1,
                    suit: Suit::Red,
                }),
                _ => test_vect.push(Tile {
                    value: n % max_n + 1,
                    suit: Suit::Black,
                }),
            }
        }
        test_vect.push(Tile {
            value: u8::MAX,
            suit: Suit::JokerR,
        });
        test_vect.push(Tile {
            value: u8::MAX,
            suit: Suit::JokerB,
        });

        test_vect.shuffle(rng);
        return Stack {
            tile_stack: test_vect,
            num_tiles: max_tile * num_suits * 2 + 2,
        };
    }
}

#[cfg(test)]
mod tests {
    use crate::containers::stack::Stack;

    #[test]
    fn test_generation() {
        let mut rng = rand::rng();
        let stack = Stack::new(13, 4, &mut rng);
        assert_eq!(stack.num_tiles, 106);
    }
}
