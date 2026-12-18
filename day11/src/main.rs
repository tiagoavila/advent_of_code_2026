const DAY: u8 = 11;

fn main() {
    let input = utils::read_input(DAY);

    println!("Day 11 - Part 01: {}", part_one(&input));
    println!("Day 11 - Part 02: {}", part_two(&input));
}

fn part_one(_input: &str) -> u64 {
    0
}

fn part_two(_input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example() {
        let input = utils::read_test_input(DAY);
        assert_eq!(part_one(&input), 0);
    }

    #[test]
    fn test_part_two_example() {
        let input = utils::read_test_input(DAY);
        assert_eq!(part_two(&input), 0);
    }
}
