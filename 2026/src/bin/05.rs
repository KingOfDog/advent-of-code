use itertools::Itertools;
use std::{collections::HashSet, str::FromStr};

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = input
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, ()>>()
        .ok()?;

    let buttons1 = std::iter::repeat_n(buttons.into_iter(), 3);
    let sum = buttons1
        .multi_cartesian_product()
        .flat_map(|buttons| {
            let mut state = 0;
            let mut states = Vec::new();
            for button in buttons {
                state = button.apply_to(&state);
                states.push(state);
            }
            states
        })
        .unique()
        .sum();
    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = input
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, ()>>()
        .ok()?;

    let mut states = HashSet::new();
    states.insert(0);

    loop {
        let mut new_states = HashSet::new();

        for state in &states {
            for button in &buttons {
                let new_state = button.apply_to(state);
                if new_state < 10_000 && !states.contains(&new_state) {
                    new_states.insert(new_state);
                }
            }
        }

        if new_states.is_empty() {
            break;
        }

        states.extend(new_states.into_iter());
    }

    Some(states.iter().sum())
}

#[derive(Clone, Copy)]
enum Button {
    Digit(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn apply_to(&self, state: &u64) -> u64 {
        match self {
            Button::Digit(digit) => state * 10 + digit,
            Button::Multiply(digit) => state * digit,
            Button::Divide(digit) => state / digit,
            Button::Replace(from, to) => state
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{state:o}").parse().unwrap(),
            Button::Backspace => state / 10,
        }
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim_matches(&['[', ']']) {
            "oct" => Ok(Button::Octal),
            "bksp" => Ok(Button::Backspace),
            s if s.starts_with('*') => s[1..].parse().map(Button::Multiply).map_err(|_| ()),
            s if s.starts_with('/') => s[1..].parse().map(Button::Divide).map_err(|_| ()),
            s if s.contains("->") => {
                let a = s[..1].parse().unwrap();
                let b = s[3..].parse().unwrap();

                Ok(Button::Replace(a, b))
            }
            number => number.parse().map(Button::Digit).map_err(|_| ()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
