advent_of_code::solution!(2);

const COLORS: u64 = 6;

pub fn part_one(input: &str) -> Option<u64> {
    let program = input
        .trim()
        .chars()
        .map(color_to_idx)
        .collect::<Option<Vec<_>>>()?;

    let mut dist = 0;
    let mut current_color = 0;
    for next_color in program {
        dist += distance(current_color, next_color);
        current_color = next_color;
    }

    Some(dist)
}

fn distance(current_color: u64, next_color: u64) -> u64 {
    (next_color + COLORS - current_color - 1) % COLORS + 1
}

fn color_to_idx(char: char) -> Option<u64> {
    match char {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut program = input
        .trim()
        .chars()
        .map(color_to_idx)
        .collect::<Option<Vec<_>>>()?;

    let mut dist = 0;
    let mut current_color = 0;

    program.sort_by_cached_key(|&color| distance(current_color, color));

    while let Some(next_color) = program.pop() {
        dist += distance(current_color, next_color);
        current_color = next_color;
        program.sort_by_cached_key(|&color| distance(current_color, color));
    }

    Some(dist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
