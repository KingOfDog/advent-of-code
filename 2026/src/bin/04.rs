advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let sum = input
        .lines()
        .map(|barcode| shortest_subsequence_len(barcode))
        .sum();
    Some(sum)
}

fn shortest_subsequence_len(barcode: &str) -> u64 {
    let barcode: Vec<_> = barcode.chars().collect();

    for len in 1..barcode.len() {
        let mut substr = barcode[..len].to_vec();

        let fits = (len..barcode.len()).all(|i| {
            if substr[i % len] == barcode[i] || barcode[i] == '?' {
                return true;
            }

            if substr[i % len] == '?' {
                substr[i % len] = barcode[i];
                return true;
            }

            false
        });

        if fits {
            return len as u64;
        }
    }

    barcode.len() as u64
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = input.lines().collect::<Vec<_>>().join("");
    Some(shortest_subsequence_len(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(
            "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        );
        assert_eq!(result, Some(16));
    }
}
