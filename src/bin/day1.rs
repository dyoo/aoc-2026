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

    // Now we sort them so we can easily find the most and least frequent.
    let mut sorted_occurrences: Vec<(u64, usize)> = occurrences.into_iter().collect();
    sorted_occurrences.sort_unstable_by_key(|&(num, count)| (count, num));

    let (Some(most_frequent), Some(least_frequent)) = (
        sorted_occurrences.last_chunk::<3>(),
        sorted_occurrences.first_chunk::<3>(),
    ) else {
        return Err("expected at least 3 numbers".into());
    };

    println!("Part 1: {}", key_product(most_frequent));
    println!("Part 2: {}", key_product(least_frequent));

    Ok(())
}
