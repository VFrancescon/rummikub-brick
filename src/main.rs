#![allow(dead_code)]
pub mod containers;

use containers::hand::Hand;
use containers::solver::*;
use containers::stack::Stack;

fn main() {
    let mut rng = rand::rng();
    let mut starting_stack = Stack::new(13, 4, &mut rng);
    let mut hand = Hand::new();
    hand.draw_tiles(&mut starting_stack, 14);

    // let hand_by_num = sort_by_number(&mut hand);

    let sets_map = find_sets(hand.clone());
    let runs_map = find_runs(hand.clone());

    println!("Generated random hand:");
    for tile in hand.tiles.clone() {
        print!("{} ", tile);
    }

    println!("Sets result: {:?}", sets_map);
    println!("Runs result: {:?}", runs_map);
}
