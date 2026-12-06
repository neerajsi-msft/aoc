use std::collections::HashMap;

use itertools::Itertools;
use neerajsi::*;

const fn letter_to_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character"),
    }
}

const fn index_to_letter(i: usize) -> char {
    match i {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => panic!("Invalid index"),
    }
}

const NUM_COLORS: usize = 6;

fn part1(lines: &[&str]) {
    for (i, line) in lines.iter().enumerate() {
        let mut pos = 0;
        let mut dist = 0;
        for c in line.chars() {
            let next_index = letter_to_index(c);
            let move_dist = if pos == next_index {
                NUM_COLORS
            } else {
                (NUM_COLORS + next_index - pos) % NUM_COLORS
            };

            dist += move_dist;
            pos = next_index;
        }

        println!("part1: Line {}: {}", i + 1, dist);
    }
}

fn part2(lines: &[&str]) {
    println!("---- part2 ----");
    for (i, line) in lines.iter().enumerate() {
        let mut counts = line.chars().fold([0; NUM_COLORS], |mut acc, c| {
            acc[letter_to_index(c)] += 1;
            acc
        });

        let mut old_pos = 0;
        let mut pos = 0;
        let mut dist = 0;
        let mut order: Vec<char> = Vec::new();
        while !counts.iter().all(|&x| x == 0) {
            let mut count = counts[pos];
            if count > 0 {
                order.extend(std::iter::repeat(index_to_letter(pos)).take(count));
                let mut dist_delta = (pos + NUM_COLORS - old_pos) % NUM_COLORS;
                // println!("DBG: pos={}, old_pos={}, dist_delta={}", pos, old_pos, dist_delta);
                if old_pos != pos {
                    count -= 1;
                }

                dist_delta += NUM_COLORS * count;
                // println!("DBG: count={}, dist_delta after adding NUM_COLORS * count={}", count, dist_delta);
                dist += dist_delta;
                counts[pos] = 0;
                old_pos = pos;
            }

            pos = (pos + NUM_COLORS - 1) % NUM_COLORS;
        }

        let order_str = order.iter().collect::<String>();
        println!("part2: Line {}: {} ({})", i + 1, dist, order_str);
    }
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();

    let lines = input.lines().map(|line| line.trim_ascii()).collect::<Vec<_>>();

    part1(&lines);
    part2(&lines);
}
