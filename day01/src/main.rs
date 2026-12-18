use std::collections::{HashMap, HashSet};

const DAY: u8 = 1;

fn main() {
    let input = utils::read_input(DAY);

    println!("Day 01 - Part 01: {}", part_one(&input));
    println!("Day 01 - Part 02: {}", part_two(&input));
}

fn part_one(input: &str) -> u64 {
    let mut ids_and_count: Vec<(u64, u32)> =
        input.lines().fold(HashMap::new(), |mut grouped_ids, id| {
            let parsed_id = id.parse::<u64>().unwrap();

            grouped_ids
                .entry(parsed_id)
                .and_modify(|count| *count += 1)
                .or_insert(1);

            return grouped_ids;
        })
        .into_iter()
        .map(|(k, v)| (k, v))
        .collect::<Vec<_>>();

    ids_and_count.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));

    ids_and_count
        .iter()
        .map(|(id, _)| id)
        .take(3)
        .into_iter()
        .product()
}

fn part_two(_input: &str) -> u64 {
    let mut grouped_ids: HashMap<u64, u32> = HashMap::new();
    let lines: Vec<u64> = _input
        .lines()
        .map(|id| id.parse::<u64>().unwrap())
        .collect();
    for id in lines {
        let current_count: u32 = *grouped_ids.get(&id).unwrap_or(&0);
        grouped_ids.insert(id, current_count + 1);
    }

    let mut sorted = grouped_ids
        .into_iter()
        .map(|(k, v)| (k, v))
        .collect::<Vec<_>>();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));

    let mut result: u64 = 1;
    for (id, _) in sorted.iter().take(3) {
        result = result * id;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example() {
        let input = utils::read_test_input(DAY);
        assert_eq!(part_one(&input), 186276);
    }

    #[test]
    fn test_part_two_example() {
        let input = utils::read_test_input(DAY);
        assert_eq!(part_two(&input), 193050);
    }
}
