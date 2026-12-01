use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = parse_counts(input);

    let mut product = 1;
    for _ in 0..3 {
        let (key, value) = counts.iter_mut().max_by_key(|(_, v)| **v)?;
        product *= key;
        *value = 0;
    }

    Some(product)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = parse_counts(input);

    let mut product = 1;
    for _ in 0..3 {
        let (key, value) = counts.iter_mut().min_by_key(|(_, v)| **v)?;
        product *= key;
        *value = u64::MAX;
    }

    Some(product)
}

fn parse_counts(input: &str) -> HashMap<u64, u64> {
    let ids = input
        .lines()
        .map(|id| id.parse::<u64>().expect("id to be parsed"));

    ids.fold(HashMap::new(), |mut counts, id| {
        *counts.entry(id).or_default() += 1;
        counts
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
