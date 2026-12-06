use itertools::Itertools;
use neerajsi::*;

fn part1(lines: &[Vec<usize>]) {
    let mut squares = 0;
    for (r1, l) in lines.iter().enumerate() {
        // get pairs of indices on a line where # occurs
        for (c1, c2) in l.iter().tuple_combinations() {
            let dist = c2 - c1;

            println!("\tDBG: ({}, {}, {})", r1, c1, c2);

            let r2 = r1 + dist;
            if r2 > lines.len() - 1 {
                continue;
            }

            let l2 = &lines[r2];

            if l2.binary_search(&c1).is_ok() && 
               l2.binary_search(&c2).is_ok() {
                squares += 1;
            }
        }
    }

    println!("part1: {}", squares);
}

fn part2(lines: &[Vec<usize>]) {
    let all_points = lines.iter().enumerate().flat_map(|(r, l)| {
        l.iter().map(move |&c| [r, c])
    }).sorted().collect::<Vec<_>>();

    let mut squares = 0;
    for pair in all_points.iter().array_combinations::<2>(  ) {
        type SPoint = [isize; 2];

        let [p1, p2] = pair.map(|e| e.map(|x| x as isize));

        let v = [p2[0] - p1[0], p2[1] - p1[1]];
        let perp = [-v[1], v[0]];

        let add = |p: [isize; 2], v: [isize; 2]| [p[0] + v[0], p[1] + v[1]];
        let p3 = add(p1, perp);
        let p4 = add(p2, perp);

        // cast to usize and return Some if in bounds, None otherwise
        let cast_inbounds = |p: SPoint| {
            if p[0] < 0 || p[1] < 0 || p[0] as usize >= lines.len() {
                None
            } else {
                Some([p[0] as usize, p[1] as usize])
            }
        };

        let (Some(p3), Some(p4)) = (cast_inbounds(p3), cast_inbounds(p4)) else { continue };
        if lines[p3[0]].binary_search(&p3[1]).is_ok() &&
           lines[p4[0]].binary_search(&p4[1]).is_ok() {
            squares += 1;
        }
    }
    println!("part2: {}", squares / 2);
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();

    let lines = input.lines().map(
        |line| line.trim_ascii()
            .chars()
            .enumerate()
            .filter_map(|(i, c)| if c == '#' { Some(i) } else { None })
            .collect::<Vec<_>>()
    ).collect::<Vec<_>>();

    println!("lines: {:?}", lines);

    part1(&lines);
    part2(&lines);
}
