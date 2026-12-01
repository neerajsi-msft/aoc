use std::collections::HashMap;

use itertools::Itertools;
use neerajsi::*;

fn compute_product(frequencies: &HashMap<i64, i64>, top: bool) {

    let mapped = frequencies.iter().map(|(&num, &count)| (count, num)).sorted();
    let selected = if top { mapped.rev().take(3).collect_vec() } else { mapped.take(3).collect_vec() };
        
    println!("selected = {:?}", selected);
    let product = selected.iter().map(|&(_, num)| num).product::<i64>();
    println!("product = {}", product);
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();

    let numbers = input.lines().map(|line| line.parse::<i64>().unwrap()).collect::<Vec<_>>();

    let map =
        numbers.iter().fold(HashMap::new(), 
    |mut acc, &num| {
        *acc.entry(num).or_insert(0) += 1;
        acc
    });

    compute_product(&map, true);
    compute_product(&map, false);
}
