use std::hash::Hash;

use itertools::Itertools;
use std::collections::HashSet;
use neerajsi::*;

enum Op {
    Append(u64),
    Mult(u64),
    Div(u64),
    Subst(u64, u64),
    Oct,
    Bksp,
}

fn apply_op(num: u64, op: &Op) -> u64 {
    match op {
        Op::Append(x) => num * 10 + x,
        Op::Mult(x) => num * x,
        Op::Div(x) => num / x,
        Op::Subst(a, b) => {
            let num_str = num.to_string();
            let new_str = num_str.replace(&a.to_string(), &b.to_string());
            new_str.parse().unwrap()

        },
        Op::Oct =>  {
            let num_str = format!("{:o}", num);
            num_str.parse().unwrap()
        },
        Op::Bksp => num / 10,
    }
}

fn part1(ops: &[Op]) {
    let mut numbers = HashSet::new();
    numbers.insert(0);

    for _ in 0..3 {
        let mut new_numbers = HashSet::new();
        for op in ops {
            for &num in &numbers {
                new_numbers.insert(apply_op(num, op));
            }
        }

        numbers.extend(new_numbers);
    }

    let sum = numbers.iter().sum::<u64>();
    println!("part1: {}", sum);
}

fn part2(ops: &[Op]) {
    let mut numbers = HashSet::new();
    numbers.insert(0);

    loop {
        let mut new_numbers = HashSet::new();
        for op in ops {
            for &num in &numbers {
                let new_num = apply_op(num, op);
                if new_num < 10000 && !numbers.contains(&new_num) {
                    new_numbers.insert(new_num);
                }
            }
        }

        if new_numbers.is_empty() {
            break;
        }
        numbers.extend(new_numbers);
    }

    let sum = numbers.iter().sum::<u64>();
    println!("part2: {}", sum);
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();

    let mut ops = input.trim_ascii().split(' ')
        .map(|op| {
            let op = op.trim_prefix('[').trim_suffix(']');
            let first = op.chars().next().unwrap();
            let rest = &op[1..];
            if op == "bksp" {
                Op::Bksp
            } else if op == "oct" {
                Op::Oct
            } else if first == '*' {
                Op::Mult(rest.parse().unwrap())
            } else if first == '/' {
                Op::Div(rest.parse().unwrap())
            } else if rest.starts_with("->") {
                Op::Subst(first.to_digit(10).unwrap().into(), rest[2..].parse().unwrap())
            } else {
                assert!(rest.is_empty());
                Op::Append(op.parse().unwrap())
            }
        }).collect_vec();

    time_it("part1", || part1(&ops));
    time_it("part2", || part2(&ops));
}
