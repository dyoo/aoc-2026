use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::io;
use std::iter::Product;

fn key_product<T1, T2>(entries: &[(T1, T2)]) -> T1
where
    T1: Copy + Product,
{
    entries.iter().map(|&(num, _)| num).product()
}

fn main() -> Result<(), Box<dyn Error>> {
    // Iterator of numbers, ignoring any errors during read or parsing.
    let numbers = io::stdin()
        .lines()
        .filter_map(Result::ok)
        .filter_map(|line| line.trim().parse::<u64>().ok());

    // Let's count the occurrences into a frequency table.
    let mut occurrences: HashMap<u64, usize> = HashMap::new();
    for num in numbers {
        *occurrences.entry(num).or_default() += 1;
    }
    let mut occurrences: Vec<(u64, usize)> = occurrences.into_iter().collect();
    if occurrences.len() < 3 {
        return Err("Expected at least 3 distinct numbers".into());
    }

    // Use quickselect so that we can compute the 3 most/least frequent items.
    let key = |&(num, count): &(u64, usize)| Reverse((count, num));
    occurrences.select_nth_unstable_by_key(2, key);
    println!("Part 1: {}", key_product(&occurrences[..3]));

    let split = occurrences.len() - 3;
    occurrences.select_nth_unstable_by_key(split, key);
    println!("Part 2: {}", key_product(&occurrences[split..]));

    Ok(())
}
