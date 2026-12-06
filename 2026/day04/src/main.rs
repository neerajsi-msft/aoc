use itertools::Itertools;
use neerajsi::*;
use std::str;
use std::vec::Vec;

fn part1_line(line: &[u8]) -> usize {

    let len = line.len();
    let mut match_buf = Vec::with_capacity(len);
    
    for try_len in 1..=len {
        match_buf.clear();
        match_buf.extend_from_slice(&line[0..try_len]);
        let repeats = line[try_len..].chunks(try_len);
        let mut all_match = true;
        for chunk in repeats {
            for i in 0..chunk.len() {
                match (match_buf[i], chunk[i]) {
                    (_, b'?') => (),
                    (b'?', _) => match_buf[i] = chunk[i],
                    (a, b) => {
                        if a != b {
                            all_match = false;
                            break;
                        }
                    }
                }
            }

            if !all_match {
                break;
            }
        }

        if all_match {
            break;
        }
    }

    println!("{:2}: {}", match_buf.len(), str::from_utf8(line).unwrap());
    println!("    {}", str::from_utf8(&match_buf).unwrap());
    println!();
    match_buf.len()
}

fn part1(lines: &[&[u8]]) {
    println!("---- Part 1 ----");
    let mut total_score = 0;
    for &line in lines {
        let score = part1_line(line);
        total_score += score;
    }
    println!("Total score (part1): {}", total_score);
}

fn part2(lines: &[&[u8]]) {
    println!("---- Part 2 ----");
    let mega_line = lines.concat().to_vec();
    let score = part1_line(&mega_line);
    println!("Total score (part2): {}", score);
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();

    let lines = input.lines().map(
        |line| 
        line
            .trim_ascii()
            .as_bytes()
    ).collect_vec();

    part1(&lines);
    part2(&lines);
}
