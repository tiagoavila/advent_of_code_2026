use std::{collections::HashMap, ops::Add};

const DAY: u8 = 2;

struct Accumulator {
    total_distance: usize,
    current_waypoint: char,
}

impl Accumulator {
    pub fn new() -> Self {
        Self {
            total_distance: 0,
            current_waypoint: 'r',
        }
    }
}

fn main() {
    let input = utils::read_input(DAY);

    println!("Day 02 - Part 01: {}", part_one(&input));
    println!("Day 02 - Part 02: {}", part_two(&input));
}

fn part_one(program: &str) -> usize {
    let waypoints: HashMap<char, usize> =
        HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
    let waypoints_count: usize = 6;
    let result = program
        .chars()
        .into_iter()
        .fold(Accumulator::new(), |mut acc: Accumulator, c| {
            let next_waypoint = *waypoints.get(&c).unwrap();
            let current_waypoint: usize = *waypoints.get(&acc.current_waypoint).unwrap();

            if next_waypoint > current_waypoint {
                acc.total_distance += next_waypoint - current_waypoint;
            } else if next_waypoint == current_waypoint {
                acc.total_distance += 6;
            } else {
                acc.total_distance += waypoints_count - current_waypoint + next_waypoint;
            }
            
            acc.current_waypoint = c;
            acc
        });
    result.total_distance
}

fn part_two(_input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example_1() {
        let input = String::from("obbvb");
        assert_eq!(part_one(&input), 16);
    }

    #[test]
    fn test_part_one_example_2() {
        let input = String::from("roygbv");
        assert_eq!(part_one(&input), 11);
    }

    #[test]
    fn test_part_one_example_3() {
        let input = String::from("vbgyor");
        assert_eq!(part_one(&input), 30);
    }

    #[test]
    fn test_part_one_example_4() {
        let input = String::from("vvvvvv");
        assert_eq!(part_one(&input), 35);
    }
}
