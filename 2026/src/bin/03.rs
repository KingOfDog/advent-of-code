advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = grid(input);
    Some(count_tree_squares(&grid, 0))
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = grid(input);
    Some(count_tree_squares(&grid, usize::MAX))
}

fn count_tree_squares(grid: &Vec<Vec<char>>, max_rotation: usize) -> u64 {
    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;

    for y in 0..height - 1 {
        for x in 0..width - 1 {
            if grid[y][x] != '#' {
                continue;
            }

            for size in 1..width.min(height) {
                for rotate in 0..=(size - 1).min(max_rotation) {
                    if y + size >= height || x + size - rotate >= width || x < rotate {
                        continue;
                    }
                    if grid[y + rotate][x + size - rotate] == '#'
                        && grid[y + size][x + size - rotate * 2] == '#'
                        && grid[y + size - rotate][x - rotate] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        ".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        "#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        "#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        "#####
#####
#####
#####
#####",
        30
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        ".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        6
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        5
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), Some(expected));
    }
}
