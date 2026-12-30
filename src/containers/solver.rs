use crate::containers::hand::Hand;
use crate::containers::tile::{Suit, Tile};
use std::collections::HashMap;
use std::u8;

pub fn find_sets(mut hand: Hand) -> HashMap<u8, i32> {
    hand.sort_by_number();
    // let mut hand_copy = sorted_hand.clone();
    // let mut sorted_hand = sort_by_number(&mut hand_copy);
    let mut val_map: HashMap<u8, i32> = HashMap::new();
    hand.tiles.dedup();
    for tile in hand.tiles {
        let curr_val = tile.value;
        val_map
            .entry(curr_val)
            .and_modify(|val| *val += 1)
            .or_insert(1);
    }
    for value in val_map.values_mut() {
        *value += hand.jokers
    }

    return val_map;
}

pub fn find_runs(mut hand: Hand) -> HashMap<Tile, i32> {
    // let mut hand_copy = sorted_hand.clone();
    // hand_copy = sort_by_suit(&mut hand_copy);
    // hand_copy.dedup();
    hand.sort_by_number();
    hand.sort_by_suit();
    hand.tiles.dedup();
    let mut val_map: HashMap<Tile, i32> = HashMap::new();

    // let s = Suit::Red;

    let all_suits = [Suit::Black, Suit::Blue, Suit::Orange, Suit::Red];
    for s in all_suits {
        let tiles_by_suit: Vec<Tile> = hand
            .tiles
            .clone()
            .into_iter()
            .filter(|tile| tile.suit == s)
            .collect();
        let win_size_max: usize = 7;
        let win_size = 2;

        for win_n in win_size..win_size_max {
            let bt_win = tiles_by_suit.windows(win_n);
            for win in bt_win {
                let run_span: i32 = (win[win_n - 1].value - win[0].value) as i32;
                for joker in 0..=hand.jokers {
                    let tile_start = win[0].clone();
                    if run_span == win_n as i32 - 1 + joker {
                        println!("passing");
                        val_map
                            .entry(tile_start)
                            .and_modify(|f| {
                                if run_span > *f {
                                    *f = run_span
                                }
                            })
                            .or_insert(run_span);
                    } else if run_span == 1 && joker > 0 {
                        if tile_start.value > 1 {
                            val_map
                                .entry(Tile {
                                    value: tile_start.value - 1,
                                    suit: tile_start.suit.clone(),
                                })
                                .and_modify(|f| *f = run_span + 1)
                                .or_insert(run_span + 1);
                        }
                        val_map
                            .entry(tile_start.clone())
                            .and_modify(|f| *f = run_span + 1)
                            .or_insert(run_span + 1);
                    }
                }
            }
        }
    }
    return val_map;
}

/// Calculates point value of a run, given it starting number ```n``` and its span ```k```.
/// The span ```k``` is how many tiles follow in a run after ```n```.
///
/// ## Examples
/// ```n``` = 9, ```k``` = 2.
/// That means the run is 9, 10, 11
///
/// The expected value is 9 + 10 + 11 = 30
pub fn get_run_value(n: i32, k: i32) -> i32 {
    return (k + 1) * (2 * n + k) / 2;
}

pub fn get_set_value(n: i32, k: i32) -> i32 {
    return n * k;
}

pub fn find_opening_play(hand: Hand) -> i32 {
    let sets_map = find_sets(hand.clone());
    let runs_map = find_runs(hand);

    // for tile_val in sets_map{
    // //    let set_score = get_set_value(tile_val.0 as i32, tile_val.1);
    //
    // }
    let mut run_value_total = 0;
    let mut set_value_total = 0;
    let mut hand_total = 0;
    for run in runs_map {
        let run_value = get_run_value(run.0.value as i32, run.1);
        run_value_total += run_value;
    }
    for set in sets_map {
        if set.1 < 3 {
            continue;
        };
        let set_value = get_set_value(set.0 as i32, set.1);
        set_value_total += set_value;
    }
    if run_value_total >= 30 {
        hand_total = run_value_total;
    } else if set_value_total >= 30 {
        hand_total = set_value_total;
    } else if (run_value_total + set_value_total) >= 30 {
        hand_total = run_value_total + set_value_total;
    }
    // our test hand is 3U 3A 3O  7R 8R 9R
    return hand_total;
}

#[cfg(test)]
mod tests {
    use crate::Hand;
    // use crate::containers::solver::HashMap;
    use crate::containers::solver::*;
    use crate::containers::tile::{Suit, Tile};
    use std::collections::HashMap;

    #[test]
    fn count_sets() {
        let test_hand = vec![
            Tile::new(13, Suit::Red),
            Tile::new(13, Suit::Blue),
            Tile::new(13, Suit::Black),
            Tile::new(13, Suit::Black),
            Tile::new(1, Suit::Red),
            Tile::new(1, Suit::Black),
            Tile::new(2, Suit::Orange),
        ];
        let hand = Hand {
            tiles: test_hand,
            jokers: 0,
        };

        let sets = find_sets(hand);
        let ans_map: HashMap<u8, i32> = HashMap::from([(13, 3), (1, 2), (2, 1)]);
        assert_eq!(sets, ans_map);
    }

    // #[test]
    // fn count_runs() {
    //     let test_hand = vec![
    //         Tile::new(1, Suit::Red),
    //         Tile::new(2, Suit::Red),
    //         Tile::new(3, Suit::Red),
    //         Tile::new(4, Suit::Red),
    //         Tile::new(5, Suit::Red),
    //         Tile::new(3, Suit::Red),
    //         Tile::new(10, Suit::Red),
    //         Tile::new(10, Suit::Orange),
    //         Tile::new(11, Suit::Orange),
    //         Tile::new(12, Suit::Orange),
    //         Tile::new(13, Suit::Orange),
    //     ];
    //     let hand = Hand {
    //         tiles: test_hand,
    //         jokers: 0,
    //     };

    //     // hand.sort_by_number();
    //     let counted_runs = find_runs(hand);
    //     let ans_map: HashMap<Tile, i32> = HashMap::from([
    //         (Tile::new(1, Suit::Red), 4),
    //         (Tile::new(2, Suit::Red), 3),
    //         (Tile::new(3, Suit::Red), 2),
    //         (Tile::new(10, Suit::Orange), 3),
    //         (Tile::new(11, Suit::Orange), 2),
    //     ]);
    //     assert_eq!(counted_runs, ans_map);
    // }

    fn runs_value() {
        let n = 9;
        let k = 2;
        assert_eq!(get_run_value(n, k), 30);
    }

    #[test]
    fn sets_value() {
        let n = 9;
        let k = 3;
        assert_eq!(27, get_set_value(n, k));
    }

    // #[test]
    // fn pick_run_or_sets() {
    //     let test_hand = vec![
    //         Tile::new(9, Suit::Black),
    //         Tile::new(9, Suit::Blue),
    //         Tile::new(9, Suit::Red),
    //         Tile::new(10, Suit::Red),
    //         Tile::new(11, Suit::Red),
    //     ];
    //     let mut hand = Hand {
    //         tiles: test_hand,
    //         jokers: 0,
    //     };

    //     hand.sort_by_number();
    //     // test_hand = sort_by_number(&mut test_hand);
    //     assert_eq!(find_opening_play(hand), 30);
    // }

    // #[test]
    // fn combine_run_sets() {
    //     let test_hand = vec![
    //         Tile::new(3, Suit::Black),
    //         Tile::new(3, Suit::Blue),
    //         Tile::new(3, Suit::Orange),
    //         Tile::new(7, Suit::Red),
    //         Tile::new(8, Suit::Red),
    //         Tile::new(9, Suit::Red),
    //     ];
    //     let mut hand = Hand {
    //         tiles: test_hand,
    //         jokers: 0,
    //     };
    //     hand.sort_by_suit();
    //     assert_eq!(find_opening_play(hand), 33);
    // }

    #[test]
    fn count_sets_wjoker() {
        let test_hand = vec![
            Tile::new(13, Suit::Red),
            Tile::new(13, Suit::Blue),
            Tile::new(1, Suit::Red),
            Tile::new(1, Suit::Black),
        ];
        let hand = Hand {
            tiles: test_hand,
            jokers: 1,
        };

        let sets = find_sets(hand);
        let ans_map: HashMap<u8, i32> = HashMap::from([(13, 3), (1, 3)]);
        assert_eq!(sets, ans_map);
    }

    #[test]
    fn count_runs_wjoker() {
        let test_hand = vec![
            Tile::new(1, Suit::Red),
            Tile::new(2, Suit::Red),
            Tile::new(3, Suit::Red),
            Tile::new(5, Suit::Red),
            Tile::new(10, Suit::Orange),
            Tile::new(11, Suit::Orange),
        ];
        let hand = Hand {
            tiles: test_hand,
            jokers: 1,
        };

        // hand.sort_by_number();
        let counted_runs = find_runs(hand);
        let ans_map: HashMap<Tile, i32> = HashMap::from([
            (Tile::new(1, Suit::Red), 4),
            (Tile::new(2, Suit::Red), 3),
            (Tile::new(3, Suit::Red), 2),
            (Tile::new(9, Suit::Orange), 2),
            (Tile::new(10, Suit::Orange), 2),
        ]);
        assert_eq!(counted_runs, ans_map);
    }

    #[test]
    fn count_sets_w2joker() {
        let test_hand = vec![
            Tile::new(13, Suit::Red),
            Tile::new(13, Suit::Blue),
            Tile::new(1, Suit::Red),
            Tile::new(1, Suit::Black),
        ];
        let hand = Hand {
            tiles: test_hand,
            jokers: 2,
        };

        let sets = find_sets(hand);
        let ans_map: HashMap<u8, i32> = HashMap::from([(13, 4), (1, 4)]);
        assert_eq!(sets, ans_map);
    }

    // #[test]
    // fn count_runs_w2joker(){
    //     let test_hand = vec![
    //         Tile::new(1, Suit::Red),
    //         Tile::new(3, Suit::Red),
    //         Tile::new(5, Suit::Red),
    //     ];
    //     let hand = Hand {
    //         tiles: test_hand,
    //         jokers: 2,
    //     };

    //     // hand.sort_by_number();
    //     let counted_runs = find_runs(hand);
    //     let ans_map: HashMap<Tile, i32> = HashMap::from([
    //         (Tile::new(1, Suit::Red), 4),
    //         (Tile::new(2, Suit::Red), 3),
    //         (Tile::new(3, Suit::Red), 2),
    //         (Tile::new(9, Suit::Orange), 2),
    //         (Tile::new(10, Suit::Orange), 2),
    //     ]);
    //     assert_eq!(counted_runs, ans_map);
    // }
}
