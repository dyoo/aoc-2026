use std::io;

fn parse(content: &str) -> Vec<u32> {
    let mut result = Vec::new();
    for ch in content.chars() {
        let n = match ch {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => continue,
        };
        result.push(n);
    }
    result
}

fn compute_distance(instructions: &[u32]) -> u32 {
    let mut distance = 0;
    for n in instructions {
        let n = *n;
        let offset = distance % 6;
        if offset < n {
            distance += n - offset;
        } else {
            distance += 6 + n - offset;
        }
    }
    distance
}

#[test]
fn test_simple() {
    let prog = parse("o");
    assert_eq!(compute_distance(&prog), 1);
}

#[test]
fn test_ex1() {
    let prog = parse("roygbv");
    assert_eq!(compute_distance(&prog), 11);
}

#[test]
fn test_ex2() {
    let prog = parse("vbgyor");
    assert_eq!(compute_distance(&prog), 30);
}

#[test]
fn test_ex3() {
    let prog = parse("vvvvvv");
    assert_eq!(compute_distance(&prog), 35);
}

fn compute_distance2(instructions: &[u32]) -> u32 {
    let mut distance: u32 = 0;

    let mut instruction_count = [0u32; 6];
    let mut instruction_len = 0;
    for n in instructions {
        instruction_count[*n as usize] += 1;
        instruction_len += 1;
    }

    for _ in 0..instruction_len {
        let offset = distance % 6;

        // scan backwards to see which instruction maximises distance.
        let mut best_n = offset;
        for _ in 0..6 {
            if instruction_count[best_n as usize] > 0 {
                // When we find a candidate, mark it as used.
                instruction_count[best_n as usize] -= 1;
                break;
            }
            best_n = (best_n + 5) % 6;
        }

        if offset < best_n {
            distance += best_n - offset;
        } else {
            distance += 6 + best_n - offset;
        }
    }
    distance
}

#[test]
fn test_ex4() {
    let prog = parse("rybryb");
    assert_eq!(compute_distance2(&prog), 32);
}

#[test]
fn test_ex5() {
    let prog = parse("groovyyoyo");
    assert_eq!(compute_distance2(&prog), 55);
}

#[test]
fn test_ex6() {
    let prog = parse("roygbvroygbvroygbv");
    assert_eq!(compute_distance2(&prog), 103);
}

fn main() {
    let Ok(content) = io::read_to_string(io::stdin()) else {
        println!("Could not read content");
        return;
    };

    let parsed = parse(&content);
    println!("Part 1: {}", compute_distance(&parsed));
    println!("Part 2: {}", compute_distance2(&parsed));
}
