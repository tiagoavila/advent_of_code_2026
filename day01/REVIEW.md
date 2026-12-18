# Code review: `day01/src/main.rs`

**Overall:** the solution is correct. Both example tests pass, and the challenge input gives
the same answer on every run. The problems are about how the code is written, plus one
correctness risk that doesn't affect today's input but could on other inputs: the result
can depend on `HashMap` iteration order. Clippy reports 4 warnings and `cargo fmt --check`
reports a formatting difference.

Findings are ordered by importance.

---

## 1. Correctness risk: tied counts make the result non-deterministic

```rust
let mut sorted = grouped_ids.into_iter().map(|(k, v)| (k, v)).collect::<Vec<_>>();
sorted.sort_by(|a, b| b.1.cmp(&a.1));
```

`HashMap` iteration order is **randomised per process** (SipHash with a random seed). Sorting
by count alone leaves tied IDs in that random order, and `sort_by` is stable, so it keeps
it. If two IDs have the same count at the cut-off (3rd and 4th place), `take(3)` picks
a different ID on different runs, so the answer changes from run to run.

It doesn't affect the current input. The top counts are `7, 6, 6`, and the next one is `5`.
But the code relies on that, not on a rule.

**Fix:** add a tie-breaker so the order is fully defined, for example by ID:

```rust
counts.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
```

> Which tie-breaker is *correct* depends on the puzzle rules (lowest ID? highest ID?).
> If the puzzle says nothing about ties, pick one deliberately and leave a comment saying so.

---

## 2. `_input` says the parameter is unused, but it is used

```rust
fn part_one(_input: &str) -> u64 {
```

In Rust, a leading underscore means "intentionally unused" and turns off the
`unused_variables` lint. The parameter is used here, so the name is misleading and the
lint can no longer warn you. Rename it to `input`. Leaving `_input` in `part_two` is fine
until you implement it.

---

## 3. Debug output inside the solution function

```rust
println!("{:?}", sorted);
```

`part_one` should be a pure function: input in, answer out. This line prints the entire
sorted list on every run, including in tests. Remove it before committing. While you're
investigating, prefer `dbg!(&sorted)`, which prints to stderr with the file and line and is
easy to search for and delete.

---

## 4. Unused import (compiler warning)

```rust
use std::collections::{HashMap, HashSet};
```

`HashSet` is never used. Change it to `use std::collections::HashMap;`.

---

## 5. Unnecessary intermediate `Vec`

```rust
let lines: Vec<u64> = _input.lines().map(|id| id.parse::<u64>().unwrap()).collect();
for id in lines { ... }
```

Collecting into a `Vec` just to loop over it once allocates for no reason. Iterators are
lazy, so loop over the iterator directly:

```rust
for id in input.lines().map(parse_id) { ... }
```

The name `lines` is also inaccurate, because it holds parsed IDs, not lines.

---

## 6. Counting: use the `entry` API

```rust
let current_count: u32 = *grouped_ids.get(&id).unwrap_or(&0);
grouped_ids.insert(id, current_count + 1);
```

This hashes the key twice (once in `get`, once in `insert`). The idiomatic version does it
once:

```rust
*counts.entry(id).or_insert(0) += 1;
```

Or build the map from an iterator with `fold`:

```rust
let counts = input.lines().map(parse_id).fold(HashMap::new(), |mut counts, id| {
    *counts.entry(id).or_insert(0) += 1;
    counts
});
```

---

## 7. Identity `map` (clippy: `map_identity`)

```rust
grouped_ids.into_iter().map(|(k, v)| (k, v))
```

This `map` returns each element unchanged. Remove it.

---

## 8. Sorting (clippy: `unnecessary_sort_by`)

```rust
sorted.sort_by(|a, b| b.1.cmp(&a.1));
```

- When you only compare one key, `sort_by_key` with `std::cmp::Reverse` makes the intent
  ("descending by count") clearer.
- Prefer `sort_unstable_*` when stability doesn't matter. It's faster and doesn't allocate.
  Stability *does* matter if you rely on the original order for ties, but here that original
  order is random anyway (see finding 1).

```rust
counts.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
```

If you only ever need the top 3, `select_nth_unstable_by` runs in O(n) instead of
O(n log n). That only matters for large inputs, so treat it as optional.

---

## 9. Manual product loop (clippy: `assign_op_pattern`)

```rust
let mut result: u64 = 1;
for (id, _) in sorted.iter().take(3) {
    result = result * id;
}
```

- `result = result * id` should be `result *= id`.
- Better: drop the mutable accumulator and use `Iterator::product`:

```rust
counts.iter().take(TOP_IDS).map(|&(id, _)| id).product()
```

- **Overflow:** in debug builds, `u64` multiplication panics on overflow. In release builds
  it **silently wraps** and gives a wrong answer. It's safe with today's values
  (`728 × 960 × 571 ≈ 4 × 10⁸`), but if the values could be large, use `checked_mul` with
  `try_fold`.

---

## 10. Magic number

```rust
.take(3)
```

Give it a name: `const TOP_IDS: usize = 3;`. Then the "3" is documented, and part two can
reuse it or change it.

---

## 11. Panicking parse with no context

```rust
id.parse::<u64>().unwrap()
```

If the input has a blank line or a stray character, this panics with
`ParseIntError { kind: InvalidDigit }` and doesn't say which line. For Advent of Code,
panicking is fine, but make the message useful:

```rust
fn parse_id(line: &str) -> u64 {
    line.trim()
        .parse()
        .unwrap_or_else(|error| panic!("Invalid id {line:?}: {error}"))
}
```

`str::lines()` already handles `\r\n`, but `trim()` also guards against trailing spaces.

---

## 12. Mixed integer types

IDs are `u64` and counts are `u32`. That works, but think it through: if IDs are small
non-negative numbers, `u32` is enough for both. If you keep `u64` because the answer is a
product, say so by widening only at the multiplication (`u64::from(id)`). Choose types
deliberately, not by accident.

---

## 13. Structure and testability

`part_one` does three things: parse, count, and pick the top 3 and multiply. Splitting it
into small functions lets you unit-test each step against the example, which helps a lot
when part two reuses the parsing and counting:

```rust
fn parse_ids(input: &str) -> impl Iterator<Item = u64> + '_
fn count_occurrences(ids: impl Iterator<Item = u64>) -> HashMap<u64, u32>
fn most_frequent(counts: &HashMap<u64, u32>, limit: usize) -> Vec<u64>
```

---

## 14. Tests

- `test_part_two_example` asserts `0` against the placeholder, so it **passes without
  testing anything**. Mark it `#[ignore]` until part two exists, so a green test run means
  something.
- Add a small test for the tie case (finding 1) that uses an inline `&str` input, so the
  tie-breaking rule is pinned down.

---

## 15. Formatting

`cargo fmt --check` reports a difference: trailing whitespace on the blank lines and the
`into_iter()` chain on line 23. Run `cargo fmt` (or turn on format-on-save) and
`cargo clippy` before committing.

---

## Suggested version (for reference)

Everything above applied. The tie-breaker (lowest ID first) is an **assumption**. Check it
against the puzzle text.

```rust
use std::cmp::Reverse;
use std::collections::HashMap;

const DAY: u8 = 1;
const TOP_IDS: usize = 3;

fn main() {
    let input = utils::read_input(DAY);

    println!("Day 01 - Part 01: {}", part_one(&input));
    println!("Day 01 - Part 02: {}", part_two(&input));
}

fn part_one(input: &str) -> u64 {
    let counts = count_occurrences(parse_ids(input));
    most_frequent(&counts, TOP_IDS).into_iter().product()
}

fn part_two(_input: &str) -> u64 {
    0
}

fn parse_ids(input: &str) -> impl Iterator<Item = u64> + '_ {
    input.lines().map(|line| {
        line.trim()
            .parse()
            .unwrap_or_else(|error| panic!("Invalid id {line:?}: {error}"))
    })
}

fn count_occurrences(ids: impl Iterator<Item = u64>) -> HashMap<u64, u32> {
    ids.fold(HashMap::new(), |mut counts, id| {
        *counts.entry(id).or_insert(0) += 1;
        counts
    })
}

/// Ties are broken by lowest id so the result does not depend on HashMap iteration order.
fn most_frequent(counts: &HashMap<u64, u32>, limit: usize) -> Vec<u64> {
    let mut ranked: Vec<(u64, u32)> = counts.iter().map(|(&id, &count)| (id, count)).collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    ranked.into_iter().take(limit).map(|(id, _)| id).collect()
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
    fn test_most_frequent_breaks_ties_by_lowest_id() {
        let counts = count_occurrences(parse_ids("5\n5\n9\n9\n1\n1\n7"));
        assert_eq!(most_frequent(&counts, 2), vec![1, 5]);
    }

    #[test]
    #[ignore = "part two not implemented yet"]
    fn test_part_two_example() {
        let input = utils::read_test_input(DAY);
        assert_eq!(part_two(&input), 0);
    }
}
```
