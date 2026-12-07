use std::cmp::min;
use std::cmp::max;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use arrayvec::ArrayVec;
use neerajsi::*;

fn part1(edge_map_in: &HashMap<usize, ArrayVec<usize, 4>>) -> Vec<usize> {
    let mut worklist = VecDeque::new();
    let mut visit_order = Vec::new();
    let mut edge_map = edge_map_in.clone();
    let mut visited = HashSet::new();

    worklist.extend(
        edge_map.iter()
            .filter_map(|(n, v)| {
                assert!(v.len() >= 2);
                if v.len() <= 2 {
                    Some(n)
                } else {
                    None
                }
            })
    );

    visited.extend(worklist.iter());

    assert_eq!(worklist.len(), 4);
    while let Some(n) = worklist.pop_front() {
        visit_order.push(n);
        let Some(neighbors) = edge_map.remove(&n) else { continue; };
        assert!(neighbors.len() <= 2);

        for o in neighbors {
            let other = edge_map.get_mut(&o).unwrap();
            let index = other.iter().position(|o| o == &n).unwrap();
            other.swap_remove(index);

            if other.len() <= 2 {
                if visited.insert(o) {
                    worklist.push_back(o);
                }
            }
        }
    }

    let center = visit_order.last().copied().unwrap();
    println!("Part1 Center: {center}");
    visit_order
}

/*
fn part2(edge_map: &HashMap<usize, ArrayVec<usize, 4>>, visit_order: &[usize]) {

    struct CoordMaps {
        node_to_coord: HashMap<usize, VectorType>,
        coord_to_node: BTreeMap<(i64, i64), usize>,
    };

    let mut coord_maps = CoordMaps {
        node_to_coord: HashMap::new(),
        coord_to_node: BTreeMap::new(),
    };
    let mut visit_rev = visit_order.to_vec();;
    let n = visit_rev.pop().unwrap();

    let assign_coord = |n, coord, coord_maps: &mut CoordMaps| {
        println!("\tAssigning node {} to coord {:?}", n, coord);
        assert!(coord_maps.node_to_coord.insert(n, coord).is_none());
        let coord = (coord.x, coord.y);
        assert!(coord_maps.coord_to_node.insert(coord, n).is_none());
    };

    println!("Assigning center node {}", n);
    assign_coord(n, VectorType::zeros(), &mut coord_maps);
    use DirectionName::*;
    for d in [N, E, S, W] {
        let new_pos = direction_vector(d);
        let n = visit_rev.pop().unwrap();
        println!("Assigning neighbor node {}", n);
        assign_coord(n, new_pos, &mut coord_maps);
    }

    while let Some(n) = visit_rev.pop() {
        let mapped_neighbors = edge_map.get(&n).unwrap().iter()
            .filter_map(|&e| coord_maps.node_to_coord.get(&e).copied().map(|c| (e, c)))
            .collect::<ArrayVec<_, 4>>();

        assert!(mapped_neighbors.len() <= 2);
        println!("Processing node {} with mapped neighbors {:?}", n, mapped_neighbors);
        if mapped_neighbors.len() == 1 {
            let (_neighbor, pos) = mapped_neighbors[0];

            let mut direction_set = DirectionSet::CARDINALS;
            for d in [N, E, S, W] {
                let new_pos = pos + direction_vector(d);
                if coord_maps.coord_to_node.contains_key(&(new_pos.x, new_pos.y)) {
                    direction_set.remove(d);
                }
            }
            
            assert!(direction_set.len() == 1);
            let direction = direction_set.iter().next().unwrap();
            let new_pos = pos + direction_vector(direction);
            println!("\texisting edge node {}: direction {}, pos: {:?}", _neighbor, direction, new_pos);
            assign_coord(n, new_pos, &mut coord_maps);

        } else {
            let (n1, p1) = mapped_neighbors[0];
            let (n2, p2) = mapped_neighbors[1];

            let mut on1 = edge_map.get(&n1).unwrap().clone();
            let on2 = edge_map.get(&n2).unwrap();

            on1.retain(|n| on2.iter().any(|x| x == n));
            
            assert!(on1.len() == 2);

            on1.retain(|on| *on != n);

            assert!(on1.len() == 1);

            let on = on1[0];
            let on_pos = coord_maps.node_to_coord.get(&on).copied().unwrap();
            let d1 = p1 - on_pos;
            let d2 = p2 - on_pos;

            let new_pos = on_pos + d1 + d2;

            println!("\texisting neighbors: {}, {}, other neighbor:{} new pos:{:?}", n1, n2, on, new_pos);

            assign_coord(n, new_pos, &mut coord_maps);
        }
    }

    for (coord, &n) in &coord_maps.coord_to_node {
        println!("Node {} is at {:?}", n, coord);
    }
}

*/

fn part2(edge_map: &HashMap<usize, ArrayVec<usize, 4>>, visit_order: &[usize]) {
    let unplaced_neighbors: HashMap<usize, usize> = edge_map.iter().map(|(&k, v)| (k, v.len())).collect();

    let keys = {
        let mut k = edge_map.keys().collect::<Vec<_>>();
        k.sort();
        k
    };
    for &e in &keys {
        println!("{:4} -> {:?}", e, edge_map[e]);
    }

    struct PlacementState<'a>{
        unplaced_neighbors: HashMap<usize, usize>,
        edge_map: &'a HashMap<usize, ArrayVec<usize, 4>>,
        grid: Vec<Vec<Option<usize>>>,
        grid_indexes: Grid,
    };

    let side_length = edge_map.len().isqrt();

    assert_eq!(side_length * side_length, edge_map.len());

    dbg!(side_length);

    let mut state = PlacementState {
        unplaced_neighbors,
        edge_map,
        grid: vec![vec![None; side_length]; side_length],
        grid_indexes: Grid::new(side_length, side_length),
    };

    impl<'a> PlacementState<'a> {
        fn place(&mut self, node: usize, r: usize, c: usize) {
            print!("Placing node {} at ({}, {}): edges: [", node, r, c);
            let mut first = true;
            for &neighbor in &self.edge_map[&node] {
                if !first {
                    print!(", ");
                }
                first = false;
                print!("{}", neighbor);
                print!("({:?})", self.unplaced_neighbors.get(&neighbor));
            }
            println!("]");

            self.unplaced_neighbors.remove(&node);
            assert!(self.grid[r][c].is_none(), "Position ({}, {}) is already occupied", r, c);
            self.grid[r][c] = Some(node);
            let neighbors = &self.edge_map[&node];
            for &neighbor in neighbors {
                if let Some(count) = self.unplaced_neighbors.get_mut(&neighbor) {
                    assert!(*count > 0);
                    *count -= 1;
                }
            }

            for pos in self.grid_indexes.neighbors_cardinal([r, c]){ 
                if let Some(neighbor) = self.grid[pos[0]][pos[1]] {
                    assert!(self.edge_map[&node].contains(&neighbor), "Neighbor {} at position {:?} is not connected to node {} at ({}, {})", neighbor, pos, node, r, c);
                    assert!(self.edge_map[&neighbor].contains(&node), "Node {} at position {:?} is not connected to neighbor {} at ({}, {})", node, pos, neighbor, r, c);
                }
            }
        }
    }

    let corner = visit_order[0];
    state.place(corner, 0, 0);
    let next = edge_map[&corner][0];
    state.place(next, 0, 1);
    
    for c in 2..side_length {
        let prev = state.grid[0][c - 1].unwrap();
        for &neighbor in &edge_map[&prev] {
            if edge_map[&neighbor].len() > 3 {
                continue;
            }

            if state.unplaced_neighbors.get(&neighbor).is_some_and(|up| *up <= 2) {
                state.place(neighbor, 0, c);
                break;
            }
        }
    }

    let last_row = side_length - 1;
    for r in 1..last_row {
        let up = state.grid[r - 1][0].unwrap();
        for &neighbor in &edge_map[&up] {
            if !state.unplaced_neighbors.contains_key(&neighbor) {
                continue;
            }

            assert!(edge_map[&neighbor].len() <= 3, "Neighbor {} has more than 3 edges", neighbor);

            assert!(state.unplaced_neighbors[&neighbor] <= 2);
            state.place(neighbor, r, 0);
        }

        for c in 1..side_length {
            let left_c = c - 1;
            let left = state.grid[r][left_c].expect(&format!("Expected a node at position ({}, {})", r, left_c));
            let up = state.grid[r - 1][c].unwrap();
            let mut edges = edge_map[&left].clone();
            let up_edges = &edge_map[&up];
            edges.retain(|e| up_edges.contains(e));
            let mut placed = false;
            for &neighbor in &edges {
                if state.unplaced_neighbors.get(&neighbor).is_some_and(|up| *up <= 2) {

                    state.place(neighbor, r, c);
                    placed = true;
                    break;
                }
            }

            if !placed {
                eprintln!("Failed to place a node at position ({}, {})", r, c);
                for &neighbor in &edge_map[&left] {
                    let unplaced_count = state.unplaced_neighbors.get(&neighbor);
                    eprintln!("  Neighbor: {} (unplaced count: {:?})", neighbor, unplaced_count);
                }

                panic!("Failed to place a node at position ({}, {})", r, c);
            }
        }
    }

    let up = state.grid[last_row - 1][0].unwrap();
    for &neighbor in &edge_map[&up] {
        if !state.unplaced_neighbors.contains_key(&neighbor) {
            continue;
        }

        assert!(state.unplaced_neighbors[&neighbor] == 1);
        state.place(neighbor, last_row, 0);
        break;
    }

    for c in 1..side_length {
        let left = state.grid[last_row][c - 1].unwrap();
        for &neighbor in &edge_map[&left] {
            if !state.unplaced_neighbors.contains_key(&neighbor) {
                continue;
            }

            assert!(state.unplaced_neighbors[&neighbor] <= 1);
            state.place(neighbor, last_row, c);
            break;
        }
    }

    println!("Grid:");
    for r in 0..side_length {
        for c in 0..side_length {
            let id = state.grid[r][c].unwrap();
            print!("{:4} ", id);
        }
        println!();
    }

    let target_pos = 
        if side_length <= 3 {
            [(11, 20), (10, 22), (12, 20)]
        } else {
            [(47, 30), (29, 59), (56, 35)]
        };

    let find = |node| {
        state.grid.iter().enumerate().find_map(|(r, row)| {
            row.iter().enumerate().find_map(|(c, &id)| {
                if id == Some(node) {
                    Some((r, c))
                } else {
                    None
                }
            })
        }).unwrap()
    };

    let cur_pos = [find(1), find(2), find(3)];

    let pos2026 = find(2026);

    // compute the affine transform from cur_pos to target_pos 
    let affine_transform = |(x, y)| {
        let (x0, y0) = cur_pos[0];
        let (x1, y1) = cur_pos[1];
        let (x2, y2) = cur_pos[2];
        let (u0, v0) = target_pos[0];
        let (u1, v1) = target_pos[1];
        let (u2, v2) = target_pos[2];

        let det = (x0 - x1) * (y0 - y2) - (x0 - x2) * (y0 - y1);
        let a = ((u0 - u1) * (y0 - y2) - (u0 - u2) * (y0 - y1)) as f64 / det as f64;
        let b = ((u0 - u2) * (x0 - x1) - (u0 - u1) * (x0 - x2)) as f64 / det as f64;
        let c = u0 as f64 - a * x0 as f64 - b * y0 as f64;

        let d = ((v0 - v1) * (y0 - y2) - (v0 - v2) * (y0 - y1)) as f64 / det as f64;
        let e = ((v0 - v2) * (x0 - x1) - (v0 - v1) * (x0 - x2)) as f64 / det as f64;
        let f = v0 as f64 - d * x0 as f64 - e * y0 as f64;

        let (x, y) = (x as f64, y as f64);
        ((a * x + b * y + c) as usize, (d * x + e * y + f) as usize)
    };

    let transformed_pos2026 = affine_transform(pos2026);
    println!("Transformed position of 2026: {:?}", transformed_pos2026);
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();

    let edges = input.lines()
        .flat_map(|line| {
            let (f, r) = line.split_once('-').unwrap();
            let f = f.parse::<usize>().unwrap();
            let rs = r.split(',').map(|x| x.parse::<usize>().unwrap());
            rs.map(move |r| (min(f, r), max(f, r)))
        });

    let mut edge_map: HashMap<usize, ArrayVec<usize, 4>> = HashMap::new();
    for (f, r) in edges {
        assert_ne!(r, 0);
        assert_ne!(f, 0);
        assert_ne!(f, r);

        let mut insert_edge = |f, r| {
            let entry = edge_map.entry(f).or_insert_with(ArrayVec::new);
            assert!(!entry.contains(&r));
            entry.push(r);
        };

        insert_edge(f, r);
        insert_edge(r, f);
    }

    let visit_order = time_it("part1", || part1(&edge_map));
    time_it("part2", || part2(&edge_map, &visit_order));
}
