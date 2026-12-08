/*
--- Day 2: Fulminating Farmland ---
You ride the train to its first stop: a large farm surrounded by fields.
You come across some Elves tinkering with an interesting-looking robot.
You learn that the robot's job is to follow a long series of colorful waypoints,
automatically watering, fertilizing, and weeding as it travels.

The Elves are trying to figure out how far the robot's current program will take it.
The waypoints appear in a repeating pattern of six colors:
red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).

The robot has a program (your puzzle input) which tells it which color of waypoint to go to next.
The robot always goes to the very next waypoint of the indicated color.

Task 1: Starting at a red waypoint, what distance would the program cause the robot to travel?

Task 2: Elves cannot type a longer program, but they can rearrange the colors in the existing program.
New instruction for a robot should be: move the furthest each time.
Starting at a red waypoint, what distance would the rearranged program cause the robot to travel?
*/

use std::fs;
fn main() {
    let source: String = fs::read_to_string("C:\\Users\\Dasha Mashkova\\Desktop\\!Programming\\Algos\\advent-of-code\\Advent of Code 2026\\input\\input_day_2.txt").unwrap();
    let data: Vec<_> = source.trim().chars().collect();

    let mut current_index = 0;
    let mut distance = 0;

    for ch in data {
        let target_value = get_pattern(ch);
        distance += find_distance(current_index, target_value);
        current_index = target_value;
    }

    println!("Task 1: {:?}", distance);
}

fn get_pattern(color: char) -> usize {
    match color {
        'r' => 0, // or 6
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Wrong input"),
    }
}

fn find_distance(a: usize, b: usize) -> usize {
    if b < a {
        return 6 + b - a;
    }
    if b > a {
        b - a
    } else {
        6
    }
}
