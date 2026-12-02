/*--- Day 1: Dusty Shed ---
Part 1:
To save Christmas, the Elves need you to return with the supplies they need by December 12th.

There are only six more types of things that the Elves need to find and load on the train
before it can depart. All of the crates, tanks, boxes, and bins are labeled with the ID number
of the type of thing they contain; the Elves have even found a list of each container's ID number
(your puzzle input) for you to reference.

Unfortunately, nobody remembers what each ID actually means.
You approach a group of Elves searching for the contraptions, gizmos, and apparatuses.
One of the Elves seems to recall that they used to have a lot of apparatuses and gizmos and contraptions.

Task 1: Maybe there's a faster way to find what they're looking for:
identify the three most common IDs in the list and multiply them.
---------

Part 2:
That worked perfectly!
Elves are looking for the remaining three types of things they need: thingamabobs,
thingamajigs, and screws. One of the Elves vaguely recalls her grandfather complaining about how
he had to walk all the way across the shed every time he needed a thingamajig, thingamabob, or a screw,
since there were always so few containers of each.

Task 2: This time, you'll need to identify the three least common IDs in the list and multiply them.
*/

use std::collections::HashMap;
use std::fs;

fn main() {
    let mut most_freq_values = 1;
    let mut least_freq_values = 1;

    // 1) Work with input file
    let source: String = fs::read_to_string("C:\\Users\\Dasha Mashkova\\Desktop\\!Programming\\Algos\\advent-of-code\\Advent of Code 2026\\input\\input_day_1.txt").unwrap();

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
