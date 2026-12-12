use std::io::stdin;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
enum Color {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
    Question = b'?',
}

impl Color {
    const ALL: [Color; 7] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
        Color::Question,
    ];

    // Try to unify color with self.
    pub fn unify(self, other: Self) -> Option<Self> {
        if self == Color::Question {
            Some(other)
        } else if other == Color::Question {
            Some(self)
        } else if self == other {
            Some(self)
        } else {
            None
        }
    }

    pub const fn as_char(self) -> char {
        self as u8 as char
    }

    pub const fn from_char(ch: char) -> Option<Color> {
        let mut i = 0;
        while i < Self::ALL.len() {
            let item = Self::ALL[i];
            if item.as_char() == ch {
                return Some(item);
            }
            i += 1;
        }
        None
    }
}

fn parse_line(line: impl AsRef<str>) -> Box<[Color]> {
    line.as_ref().chars().filter_map(Color::from_char).collect()
}

trait FindMinimum {
    fn find_minimum(&self) -> usize;
}

impl<T: AsRef<[Color]>> FindMinimum for T {
    fn find_minimum(&self) -> usize {
        let colors = self.as_ref();
        'outer: for candidate_size in 1..=colors.len() {
            let mut unified = vec![Color::Question; candidate_size];
            for j in 0..colors.len() {
                let unified_color = unified[j % candidate_size];
                if let Some(updated_unified_color) = unified_color.unify(colors[j]) {
                    unified[j % candidate_size] = updated_unified_color;
                } else {
                    continue 'outer;
                }
            }
            return candidate_size;
        }
        colors.len()
    }
}

fn part_1(colors: &[Box<[Color]>]) -> usize {
    colors.iter().map(FindMinimum::find_minimum).sum()
}

fn main() {
    let lines: Vec<Box<[Color]>> = stdin()
        .lines()
        .filter_map(Result::ok)
        .map(parse_line)
        .collect();

    println!("Part 1: {}", part_1(&lines));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_minimum() {
        assert_eq!(parse_line("rgbrgbrgbr").find_minimum(), 3);
        assert_eq!(parse_line("?rv").find_minimum(), 2);
        assert_eq!(parse_line("o??v???y").find_minimum(), 5);
        assert_eq!(parse_line("??bg?v??").find_minimum(), 4);
        assert_eq!(parse_line("??b?????").find_minimum(), 1);
        assert_eq!(parse_line("???").find_minimum(), 1);
    }
}
