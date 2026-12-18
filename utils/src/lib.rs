use std::fs;
use std::path::PathBuf;

const INPUTS_DIRECTORY: &str = "inputs";
const CHALLENGE_INPUT_FILE: &str = "challenge.txt";
const TEST_INPUT_FILE: &str = "test.txt";

/// Reads the puzzle input from `inputs/dayXX/challenge.txt` at the workspace root.
pub fn read_input(day: u8) -> String {
    read_day_file(day, CHALLENGE_INPUT_FILE)
}

/// Reads the example input from `inputs/dayXX/test.txt` at the workspace root.
pub fn read_test_input(day: u8) -> String {
    read_day_file(day, TEST_INPUT_FILE)
}

/// Parses each line of the input into `T`.
pub fn parse_lines<T>(input: &str) -> Vec<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Debug,
{
    input
        .lines()
        .map(|line| line.parse().expect("Failed to parse line"))
        .collect()
}

/// Splits the input on blank lines (useful for grouped input).
pub fn split_groups(input: &str) -> Vec<&str> {
    input.split("\n\n").collect()
}

fn read_day_file(day: u8, file_name: &str) -> String {
    let path = workspace_root()
        .join(INPUTS_DIRECTORY)
        .join(format!("day{day:02}"))
        .join(file_name);

    fs::read_to_string(&path).unwrap_or_else(|error| panic!("Failed to read {path:?}: {error}"))
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("utils crate must live inside the workspace root")
        .to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_lines() {
        let input = "1\n2\n3";
        let numbers: Vec<i32> = parse_lines(input);
        assert_eq!(numbers, vec![1, 2, 3]);
    }

    #[test]
    fn test_split_groups() {
        let input = "a\nb\n\nc\nd";
        let groups = split_groups(input);
        assert_eq!(groups, vec!["a\nb", "c\nd"]);
    }
}
