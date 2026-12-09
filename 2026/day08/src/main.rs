use neerajsi::*;
use sscanf::*;

struct PuzzleState {
    input: Vec<u8>,
    start: usize,
    length: usize
}

fn part1(state: &PuzzleState) {
    let mut password = state.input.clone();

    let start = state.start - 1;
    let end = start + state.length;
    let mut i = 1;
    while password.len() < end {
        for j in (i..2*i).rev() {
            password.push(password[j-1]);
        }

        i += 1;
    }

    let output = str::from_utf8(&password[start..end]).unwrap();
    dbg!(i);
    println!("part1: {}", output);
}

fn part2(state: &PuzzleState) {

    let debug = false;

    let start = (state.start as u64 - 1) + if !debug { 100_000_000_000_000 } else { 0 };
    let end = start +state.length as u64;
    let mut expansion_count = 0;
    let mut len = state.input.len() as u64;
    let mut start_idx = Vec::new();
    while len < end {
        start_idx.push((len, expansion_count));
        expansion_count += 1;
        len += expansion_count;
    }

    dbg!(expansion_count);

    if debug {
        dbg!(&start_idx);
    }

    let mut idx_list = Vec::from_iter(start..end);
    //assert!(idx_list.iter().all(|&idx| idx >= start_idx.last().unwrap().0));

    for &(start, expansion_count) in start_idx.iter().rev() {
        let end = start + expansion_count;
        if debug {
            dbg!(start, end, expansion_count);
            dbg!(&idx_list);
        }

        for idx in idx_list.iter_mut() {
            if *idx >= start {
                let new_idx = expansion_count + (end - *idx);
                if debug {
                    dbg!(*idx, new_idx);
                }

                *idx = new_idx;
                assert!(*idx < start);
            }
        }

    }

    let output: String = idx_list.iter().map(|&idx| {
        state.input[idx as usize] as char
    }).collect();
    println!("part2: {}", output);

}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();
    let mut input_lines = input.lines().map(|s| s.trim_ascii());

    let puzzle_state = PuzzleState {
        input: sscanf!(input_lines.next().unwrap(), "Seed: {}", String).unwrap().into_bytes(),
        start: sscanf!(input_lines.next().unwrap(), "Password start: {}", usize).unwrap(),
        length: sscanf!(input_lines.next().unwrap(), "Password length: {}", usize).unwrap()
    };

    time_it("part1", || part1(&puzzle_state));
    time_it("part2", || part2(&puzzle_state));
}
