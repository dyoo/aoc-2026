use std::collections::HashMap;
use std::error::Error;
use std::io;

fn main() -> Result<(), Box<dyn Error>> {
    // Iterator of numbers
    let numbers = io::stdin()
        .lines()
        .flat_map(|line| Ok::<u64, Box<dyn Error>>(line?.trim().parse::<u64>()?));
    let mut occurrences: HashMap<u64, usize> = HashMap::new();
    for num in numbers {
        let count = occurrences.entry(num).or_insert(0);
        *count += 1;
    }
    let mut sorted_occurrences: Vec<(u64, usize)> = occurrences.into_iter().collect();
    sorted_occurrences.sort_by(|a, b| a.1.cmp(&b.1));
    sorted_occurrences.reverse();

    let (first, second, third) = (
        sorted_occurrences.get(0).ok_or("missing first")?,
        sorted_occurrences.get(1).ok_or("missing second")?,
        sorted_occurrences.get(2).ok_or("missing third")?,
    );

    println!("{}", first.0 * second.0 * third.0);
    Ok(())
}
