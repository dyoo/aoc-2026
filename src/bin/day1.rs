use std::collections::HashMap;
use std::error::Error;
use std::io;

fn main() -> Result<(), Box<dyn Error>> {
    // Iterator of numbers
    let numbers = io::stdin()
        .lines()
        .flat_map(|line| Ok::<u64, Box<dyn Error>>(line?.trim().parse::<u64>()?));

    // Let's count the occurrences into a frequency table.
    let mut occurrences: HashMap<u64, usize> = HashMap::new();
    for num in numbers {
        let count = occurrences.entry(num).or_insert(0);
        *count += 1;
    }

    // Now sort them so we can find the most and least frequent.
    let mut sorted_occurrences: Vec<(u64, usize)> = occurrences.into_iter().collect();
    sorted_occurrences.sort_by(|a, b| a.1.cmp(&b.1));
    sorted_occurrences.reverse();

    let first_chunk = sorted_occurrences.first_chunk::<3>().ok_or("first chunk")?;
    println!(
        "Via chunks: {}",
        first_chunk.iter().map(|item| item.0).product::<u64>()
    );

    let last_chunk = sorted_occurrences.last_chunk::<3>().ok_or("last chunk")?;
    println!(
        "last: {}",
        last_chunk.iter().map(|item| item.0).product::<u64>()
    );

    Ok(())
}
