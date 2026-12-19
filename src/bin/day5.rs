use std::collections::HashSet;

#[derive(Debug, Copy, Clone)]
pub enum Command {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

pub fn exec(display: u64, command: Command) -> u64 {
    match command {
        Command::Append(v) => append_digit(display, v),
        Command::Multiply(v) => display * v as u64,
        Command::Divide(v) => display / v as u64,
        Command::Replace(from, to) => replace_digit(display, from, to),
        Command::Octal => as_oct(display),
        Command::Backspace => display / 10,
    }
}

pub fn bounded_exec(display: u64, command: Command) -> u64 {
    let v = exec(display, command);
    if count_digits(v) > 4 { display } else { v }
}

fn count_digits(mut n: u64) -> usize {
    if n == 0 {
        return 1;
    }
    let mut result = 0;
    while n != 0 {
        result += 1;
        n /= 10;
    }
    result
}
fn append_digit(n: u64, v: u8) -> u64 {
    n * 10 + v as u64
}

fn replace_digit(mut n: u64, from: u8, to: u8) -> u64 {
    let from = from as u64;
    let to = to as u64;

    if n == 0 {
        if from == 0 {
            return to;
        } else {
            return 0;
        }
    }
    let mut result = 0;
    let mut place = 1;
    while n != 0 {
        let digit = n % 10;
        if digit == from {
            result += to * place;
        } else {
            result += digit * place;
        }

        n /= 10;
        place *= 10;
    }

    result
}

fn as_oct(mut n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut result = 0;
    let mut place = 1;
    while n != 0 {
        let digit = n % 8;
        result += digit * place;
        n /= 8;
        place *= 10;
    }

    result
}

fn all_reachable_numbers<'a>(
    commands: impl IntoIterator<Item = &'a Command> + Copy,
    exec: fn(u64, Command) -> u64,
    bounds: impl IntoIterator<Item = usize>,
) -> Box<[u64]> {
    let mut reached: HashSet<u64> = [0].into_iter().collect();
    let mut to_visit: HashSet<u64> = reached.clone();

    for _ in bounds {
        let mut fringe = HashSet::new();
        for n in to_visit {
            for command in commands {
                fringe.insert(exec(n, *command));
            }
        }
        let mut should_continue = false;
        for v in &fringe {
            if reached.contains(v) {
                continue;
            }

            reached.insert(*v);
            should_continue = true;
        }

        if !should_continue {
            break;
        }

        to_visit = fringe;
    }

    reached.into_iter().collect()
}

fn part_1<'a>(commands: impl IntoIterator<Item = &'a Command> + Copy) -> u64 {
    all_reachable_numbers(commands, exec, 0..3)
        .into_iter()
        .sum()
}

fn part_2<'a>(commands: impl IntoIterator<Item = &'a Command> + Copy) -> u64 {
    all_reachable_numbers(commands, bounded_exec, std::iter::repeat(0))
        .into_iter()
        .sum()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_append_0() {
        assert_eq!(exec(0, Command::Append(0)), 0);
    }

    #[test]
    fn test_execute_append_digit() {
        assert_eq!(exec(0, Command::Append(5)), 5);
    }

    #[test]
    fn test_execute_append_2() {
        let v = exec(0, Command::Append(5));
        let v = exec(v, Command::Append(2));
        assert_eq!(v, 52);
    }

    #[test]
    fn test_exec_mul() {
        assert_eq!(exec(0, Command::Multiply(11)), 0);
        assert_eq!(exec(123, Command::Multiply(11)), 1353);
    }

    #[test]
    fn test_exec_div() {
        let v = exec(118, Command::Divide(7));
        assert_eq!(v, 16);
        let v = exec(v, Command::Divide(7));
        assert_eq!(v, 2);
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace_digit(123123, 2, 7), 173173);
        assert_eq!(replace_digit(111, 1, 0), 0);
        assert_eq!(replace_digit(101, 1, 8), 808);
        assert_eq!(replace_digit(0, 0, 8), 8);
        assert_eq!(replace_digit(0, 1, 8), 0);
    }

    #[test]
    fn test_as_oct() {
        assert_eq!(as_oct(123), 173);
        assert_eq!(as_oct(173), 255);
    }

    #[test]
    fn test_back() {
        let v = exec(26, Command::Backspace);
        assert_eq!(v, 2);
        let v = exec(v, Command::Backspace);
        assert_eq!(v, 0);
    }

    #[test]
    fn test_all_reachable_numbers_simple() {
        let actual: HashSet<u64> = all_reachable_numbers(&[Command::Append(9)], exec, 0..3)
            .into_iter()
            .collect();
        assert_eq!(actual, HashSet::from([0, 9, 99, 999]));
    }

    #[test]
    fn test_all_reachable_numbers_two_commands() {
        let actual: HashSet<u64> =
            all_reachable_numbers(&[Command::Append(9), Command::Replace(9, 1)], exec, 0..3)
                .into_iter()
                .collect();
        assert_eq!(actual, HashSet::from([0, 9, 1, 19, 99, 11, 999]));
    }

    #[test]
    fn test_part_1() {
        let actual = part_1(&[
            Command::Append(9),
            Command::Multiply(9),
            Command::Divide(2),
            Command::Replace(1, 9),
            Command::Octal,
            Command::Backspace,
        ]);
        assert_eq!(actual, 4268);
    }

    #[test]
    fn test_bounded_exec() {
        assert_eq!(bounded_exec(4096, Command::Multiply(2)), 8192);
        assert_eq!(bounded_exec(8192, Command::Multiply(2)), 8192);
    }

    #[test]
    fn test_part_2() {
        let actual = part_2(&[
            Command::Append(9),
            Command::Multiply(9),
            Command::Divide(2),
            Command::Replace(1, 9),
            Command::Octal,
            Command::Backspace,
        ]);
        assert_eq!(actual, 35332647);
    }
}
