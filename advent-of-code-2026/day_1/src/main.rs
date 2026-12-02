/*--- Day 1: Dusty Shed ---
Part 1:
To save Christmas, the Elves need you to return with the supplies they need by December 12th.

Task 1: Maybe there's a faster way to find what they're looking for:
identify the three most common IDs in the list and multiply them.

Task 2: This time, you'll need to identify the three least common IDs in the list and multiply them.
*/

use std::collections::HashMap;
use std::fs;

fn main() {
    let mut most_freq_values = 1;
    let mut least_freq_values = 1;

    // 1) Work with input file
    let source: String = fs::read_to_string("INSERT YOUR FILE PATH").unwrap();

    let data: Vec<i32> = source
        .split("\r\n")
        .map(|line| line.parse::<i32>().unwrap())
        .collect::<Vec<_>>();

    // 2) Count frequency of each element
    let mut store: HashMap<i32, usize> = HashMap::new();
    for line in data {
        *store.entry(line).or_default() += 1
    }

    // 3) Sort by value
    let mut mostfreq: Vec<_> = store.iter().collect();
    mostfreq.sort_by(|a, b| b.1.cmp(a.1));

    // 4) Task 1: Find three most frequent characters in the text, multiply them
    for i in 0..3 {
        most_freq_values *= mostfreq[i].0;
    }

    // 5) Task 2: Find three least frequent characters in the text, multiply them
    let size = mostfreq.len();
    for i in 1..4 {
        let index = size - i;
        least_freq_values *= mostfreq[index].0;
    }

    println!("Task 1: {:?}", most_freq_values);
    println!("Task 2: {:?}", least_freq_values);
}
