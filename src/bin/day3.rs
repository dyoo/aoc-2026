use std::collections::HashSet;
use std::io;

#[derive(Debug, PartialEq, Eq)]
struct Grid {
    pub rows: Box<[Box<[u8]>]>,
    pub trees: HashSet<(usize, usize)>,
}

fn parse(line_source: impl IntoIterator<Item: AsRef<str>>) -> Grid {
    let rows: Box<[Box<[u8]>]> = line_source
        .into_iter()
        .map(|line| line.as_ref().as_bytes().into())
        .collect();
    let row_count = 0..rows.len();
    let col_count = rows[0].len();

    let mut trees = HashSet::new();
    for row in row_count {
        for col in 0..col_count {
            if rows[row][col] == b'#' {
                trees.insert((row, col));
            }
        }
    }

    Grid { rows, trees }
}

impl Grid {
    fn count_squares(&self) -> usize {
        let mut count = 0;

        let row_count = 0..self.rows.len();
        let col_count = self.rows[0].len();

        for upper_row in row_count {
            for left_column in 0..col_count {
                // Look for a possible upper-left corner
                if self.rows[upper_row][left_column] != b'#' {
                    continue;
                }

                // Look for upper_right
                for right_column in left_column + 1..col_count {
                    if self.rows[upper_row][right_column] != b'#' {
                        continue;
                    }

                    let dx = right_column - left_column;
                    // Confirm bottom left and bottom right indices.

                    let Some(row) = self.rows.get(upper_row + dx) else {
                        continue;
                    };

                    if row[left_column] != b'#' || row[right_column] != b'#' {
                        continue;
                    }

                    // At this point, we've found a square.
                    count += 1;
                }
            }
        }
        count
    }

    fn count_rotated(&self) -> usize {
        let mut count = 0;
        for tree1 in &self.trees {
            for tree2 in &self.trees {
                if tree1 == tree2 {
                    continue;
                }
                let Some(dy) = tree2.0.checked_sub(tree1.0) else {
                    continue;
                };
                let Some(dx) = tree2.1.checked_sub(tree1.1) else {
                    continue;
                };
                if dx == 0 {
                    continue;
                }

                let (Some(tree3y), Some(tree3x)) =
                    (tree2.0.checked_add(dx), tree2.1.checked_sub(dy))
                else {
                    continue;
                };
                if !self.trees.contains(&(tree3y, tree3x)) {
                    continue;
                }

                let (Some(tree4y), Some(tree4x)) = (tree3y.checked_sub(dy), tree3x.checked_sub(dx))
                else {
                    continue;
                };
                if !self.trees.contains(&(tree4y, tree4x)) {
                    continue;
                }
                count += 1;
            }
        }
        count
    }
}

fn main() {
    let grid = parse(io::stdin().lines().enumerate().filter_map(|(i, result)| {
        result
            .inspect_err(|err| eprintln!("Error on line {} {}", i + 1, err))
            .ok()
    }));

    println!("Part 1: {}", grid.count_squares());
    println!("Part 2: {}", grid.count_rotated());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let parsed = parse(["abc", "def"]);
        assert_eq!(parsed.rows, [(*b"abc").into(), (*b"def").into()].into());
    }

    #[test]
    fn test_count() {
        let parsed = parse(
            "#...#
.....
.....
.....
#...#"
                .lines(),
        );
        assert_eq!(parsed.count_squares(), 1);
    }

    #[test]
    fn test_count_rotated1() {
        let parsed = parse(
            "#...#
.....
.....
.....
#...#"
                .lines(),
        );
        assert_eq!(parsed.count_rotated(), 1);
    }

    #[test]
    fn test_count_rotated2() {
        let parsed = parse(
            ".#...
....#
.....
#....
...#.
"
            .lines(),
        );
        assert_eq!(parsed.count_rotated(), 1);
    }

    #[test]
    fn test_count_rotated3() {
        let parsed = parse(
            "..#..
.....
#...#
.....
..#.."
                .lines(),
        );
        assert_eq!(parsed.count_rotated(), 1);
    }

    #[test]
    fn test_count_rotated4() {
        let parsed = parse(
            "#.###
.##.#
##.##
.#.#.
.##.#"
                .lines(),
        );
        assert_eq!(parsed.count_rotated(), 5);
    }

    #[test]
    fn test_count_2() {
        let parsed = parse(
            "#.###
.##.#
##.##
.#.#.
.##.#"
                .lines(),
        );
        assert_eq!(parsed.count_squares(), 1);
    }

    #[test]
    fn test_count_3() {
        let parsed = parse(
            "#.#.#
.....
#.#.#
.....
#.#.#"
                .lines(),
        );
        assert_eq!(parsed.count_squares(), 5);
    }

    #[test]
    fn test_count_4() {
        let parsed = parse(
            "#####
#####
#####
#####
#####"
                .lines(),
        );
        assert_eq!(parsed.count_squares(), 30);
    }
}
