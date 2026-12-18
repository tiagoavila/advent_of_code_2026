use std::collections::HashMap;

const DAY: u8 = 2;

fn main() {
    let input = utils::read_input(DAY);

    println!("Day 02 - Part 01: {}", part_one(&input));
    println!("Day 02 - Part 02: {}", part_two(&input));
}

fn part_one(program: &str) -> usize {
    let waypoints: HashMap<char, usize> =
        HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
    let result = program
        .chars()
        .into_iter()
        .fold(0, |acc, c| acc + waypoints.get(&c).unwrap());
    result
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

    #[test]
    fn test_part_two_example() {
        let input = utils::read_test_input(DAY);
        assert_eq!(part_two(&input), 0);
    }
}
