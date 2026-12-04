use itertools::Itertools;
use std::{cmp::Reverse, time::Instant};

fn main() {
    let input = include_str!("input.txt");
    let start = Instant::now();

    let counts = input.lines().map(|v| v.parse::<i64>().unwrap()).counts();

    let result_pt1: i64 = counts
        .iter()
        .k_largest_by_key(3, |&(_, count)| *count)
        .map(|(id, _)| id)
        .product();
    
    let result_pt2: i64 = counts
        .iter()
        .k_smallest_by_key(3, |&(_, count)| *count)
        .map(|(id, _)| id)
        .product();

    println!(
        "Result part 1 {result_pt1} and part 2 {result_pt2} in {:?}",
        start.elapsed()
    );
}
