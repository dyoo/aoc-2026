use std::io;

#[derive(Debug, PartialEq, Eq)]
struct Grid {
    pub rows: Box<[Box<[u8]>]>,
}

fn parse(line_source: impl IntoIterator<Item: AsRef<str>>) -> Grid {
    Grid {
        rows: line_source
            .into_iter()
            .map(|line| line.as_ref().as_bytes().into())
            .collect(),
    }
}

#[test]
fn test_parse() {
    let parsed = parse(["abc", "def"]);
    assert_eq!(
        parsed,
        Grid {
            rows: [(*b"abc").into(), (*b"def").into()].into()
        }
    );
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

                    let square_width = right_column - left_column + 1;
                    // Confirm bottom left and bottom right indices.

                    let Some(row) = self.rows.get(upper_row + square_width - 1) else {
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

fn main() {
    let grid = parse(io::stdin().lines().enumerate().filter_map(|(i, result)| {
        result
            .inspect_err(|err| eprintln!("Error on line {} {}", i + 1, err))
            .ok()
    }));

    println!("Part 1: {}", grid.count_squares());
}
