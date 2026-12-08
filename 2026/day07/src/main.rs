use neerajsi::*;
use nalgebra::DMatrix;
use num_rational::BigRational;
use sscanf::sscanf;
use std::{collections::{HashMap, HashSet},  hash::Hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Rule {
    At(i64, i64),
    Between(usize, usize),
    Vector(usize, (i64, i64))
}

impl std::fmt::Display for Rule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Rule::At(x, y) => write!(f, "At({}, {})", x, y),
            Rule::Between(a, b) => write!(f, "Between({}, {})", a, b),
            Rule::Vector(from, (x, y)) => write!(f, "Vector({}, ({}, {}))", from, x, y),
        }
    }
}

struct InternState<'a> {
    names: Vec<&'a str>,
    name_to_id: HashMap<&'a str, usize>
}

impl<'a> InternState<'a> {
    fn new() -> Self {
        Self {
            names: Vec::new(),
            name_to_id: HashMap::new(),
        }
    }

    fn intern(&mut self, name: &'a str) -> usize {
        *self.name_to_id.entry(name)
            .or_insert_with(|| {
                let id = self.names.len();
                self.names.push(name);
                id
            })
    }

    fn get_id(&self, name: &str) -> Option<usize> {
        self.name_to_id.get(name).copied()
    }

    fn get_name(&self, id: usize) -> Option<&'a str> {
        self.names.get(id).copied()
    }

    fn len(&self) -> usize {
        self.names.len()
    }
}

fn rule_str(rule_id: usize, rule: &Rule, intern_state: &InternState) -> String {
    let target_str = intern_state.get_name(rule_id).unwrap();
    match rule {
        Rule::At(x, y) => format!("{target_str}({rule_id}) = At({x}, {y})"),
        Rule::Between(a, b) => {
            let a_str = intern_state.get_name(*a).unwrap();
            let b_str = intern_state.get_name(*b).unwrap();
            format!("{target_str}({rule_id} = Between({a_str}, {b_str})")
        },
        Rule::Vector(from, (x, y)) => {
            let from_str = intern_state.get_name(*from).unwrap();
            format!("{target_str}({rule_id}) = Vector({from_str}, ({x}, {y}))")
        }
    }
}

struct EvalState<'a> {
    values: HashMap<usize, (i64, i64)>,
    rule_stack: Vec<usize>,
    on_stack: HashSet<usize>,
    names: &'a InternState<'a>,
    rules: &'a HashMap<usize, Rule>
}

impl<'a> EvalState<'a> {
    pub fn new(names: &'a InternState<'a>, rules: &'a HashMap<usize, Rule>) -> Self {
        Self {
            values: HashMap::new(),
            rule_stack: Vec::new(),
            on_stack: HashSet::new(),
            names,
            rules,
        }
    }

    fn add_unevaluated(&mut self, id: usize) {
        assert!(!self.values.contains_key(&id));

        if !self.on_stack.insert(id) {
            panic!("Cycle detected: {}", rule_str(id, &self.rules[&id], self.names));
        }

        self.rule_stack.push(id);
    }

    pub fn get_value_or_add(&mut self, id: usize) -> Option<(i64, i64)> {
        if let Some(&value) = self.values.get(&id) {
            Some(value)
        } else {
            self.add_unevaluated(id);
            None
        }
    }

    pub fn peek_next(&mut self) -> Option<usize> {
        if let Some(&id) = self.rule_stack.last() {
            Some(id)
        } else {
            None
        }
    }

    pub fn assign_and_pop(&mut self, id: usize, value: (i64, i64)) {
        assert!(self.rule_stack.pop() == Some(id));
        self.on_stack.remove(&id);
        self.values.insert(id, value);
    }
}

fn evaluate_rule(state: &mut EvalState, id: usize) -> Option<(i64, i64)> {
    match state.rules.get(&id) {
        Some(Rule::At(x, y)) => Some((*x, *y)),
        Some(Rule::Vector(from_id, (dx, dy))) => {
            if let Some((x, y)) = state.get_value_or_add(*from_id) {
                Some((x + dx, y + dy))
            } else {
                None
            }
        }
        Some(Rule::Between(a_id, b_id)) => {
            if let (Some((ax, ay)), Some((bx, by))) = (state.get_value_or_add(*a_id), state.get_value_or_add(*b_id)) {
                assert!((ax + bx) % 2 == 0 && (ay + by) % 2 == 0);
                Some(((ax + bx) / 2, (ay + by) / 2))
            } else {
                None
            }
        }
        None => None,
    }
}

fn evaluate_recursive(state: &mut EvalState, id: usize) -> (i64, i64) {

    assert!(state.rule_stack.is_empty());
    
    let value = state.get_value_or_add(id);
    if let Some(value) = value {
        return value;
    }

    while let Some(next_id) = state.peek_next() {
        println!("Evaluating rule {}: {}", next_id, rule_str(next_id, &state.rules[&next_id], state.names));
        if let Some(value) = evaluate_rule( state, next_id) {
            println!("\tRule {} evaluated to: {},{}", next_id, value.0, value.1);
            state.assign_and_pop(next_id, value);
        }
    }

    let value = state.get_value_or_add(id);
    if let Some(value) = value {
        return value;
    }
    panic!("Failed to evaluate rule recursively for id {}", id);
}

fn part1(names: &InternState, rules: &HashMap<usize, Rule>) {
    let mut eval_state = EvalState::new(names, rules);

    let shovel = names.get_id("SHOVEL").unwrap();
    let shovel_value = evaluate_recursive(&mut eval_state, shovel);

    println!("Shovel value: {},{}", shovel_value.0, shovel_value.1);
}

fn solve_positions(
    variable_count: usize,
    rules: &[(usize, Rule)],
) -> Vec<Option<(BigRational, BigRational)>> {
    let integer = |n: i64| BigRational::from_integer(n.into());
    let zero = integer(0);
    // One row per rule, one column per variable, then the x and y RHS columns.
    let mut matrix = DMatrix::from_element(rules.len(), variable_count + 2, zero.clone());
    for (row, &(target, rule)) in rules.iter().enumerate() {
        match rule {
            Rule::At(x, y) => {
                matrix[(row, target)] += integer(1);
                matrix[(row, variable_count)] = integer(x);
                matrix[(row, variable_count + 1)] = integer(y);
            }
            Rule::Vector(from, (dx, dy)) => {
                matrix[(row, target)] += integer(1);
                matrix[(row, from)] -= integer(1);
                matrix[(row, variable_count)] = integer(dx);
                matrix[(row, variable_count + 1)] = integer(dy);
            }
            Rule::Between(a, b) => {
                matrix[(row, target)] += integer(2);
                matrix[(row, a)] -= integer(1);
                matrix[(row, b)] -= integer(1);
            }
        }
    }

    let reduction = gaussian_elimination::gauss_jordan(&mut matrix, variable_count);
    assert!(reduction.inconsistent_rhs_columns.is_empty(), "Inconsistent position rules");

    let mut positions = vec![None; variable_count];
    for (row, &column) in reduction.pivot_columns.iter().enumerate() {
        // A pivot alone is not enough: its row must not depend on free variables.
        if (0..variable_count).all(|c| c == column || matrix[(row, c)] == zero) {
            positions[column] = Some((
                matrix[(row, variable_count)].clone(),
                matrix[(row, variable_count + 1)].clone(),
            ));
        }
    }
    positions
}

fn part2(names: &InternState, rules: &[(usize, Rule)]) {
    let positions = solve_positions(names.len(), rules);
    for (id, position) in positions.iter().enumerate() {
        if let Some((x, y)) = position {
            println!("{}: {x},{y}", names.get_name(id).unwrap());
        }
    }
}

fn main() {
    let input = String::from_utf8(read_stdin_input()).unwrap();
    let mut intern_state = InternState::new();
    let mut rules = HashMap::new();
    let mut all_rules = Vec::new();

    for line in input.lines() {
        let line = line.trim_ascii();

        if let Some((target, a, b)) = sscanf!(line, "{} is between {} and {}", str, str, str) {
            let target_id = intern_state.intern(target);
            let a_id = intern_state.intern(a);
            let b_id = intern_state.intern(b);
            rules.insert(target_id, Rule::Between(a_id, b_id));
            all_rules.push((target_id, Rule::Between(a_id, b_id)));

        } else if let Some((target, x, y)) = sscanf!(line, "{} is at {},{}", str, i64, i64) {
            let target_id = intern_state.intern(target);
            rules.insert(target_id, Rule::At(x, y));
            all_rules.push((target_id, Rule::At(x, y)));
        } else if let Some((target, x, y, from)) = sscanf!(line, "{} is {},{} from {}", str, i64, i64, str) {
            let target_id = intern_state.intern(target);
            let from_id = intern_state.intern(from);
            rules.insert(target_id, Rule::Vector(from_id, (x, y)));
            all_rules.push((target_id, Rule::Vector(from_id, (x, y))));

        } else {
            panic!("Unrecognized line format: {}", line);
        }
    }

    time_it("part1", || part1(&intern_state, &rules));
    time_it("part2", || part2(&intern_state, &all_rules));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: i64, y: i64) -> Option<(BigRational, BigRational)> {
        Some((BigRational::from_integer(x.into()), BigRational::from_integer(y.into())))
    }

    #[test]
    fn sample_positions() {
        // A, B, C, D, E, F, G, H, SHOVEL.
        let positions = solve_positions(9, &[
            (0, Rule::At(10606, 13707)),
            (1, Rule::Vector(0, (17, -161))),
            (2, Rule::Vector(3, (-91, 60))),
            (4, Rule::At(10379, 13888)),
            (6, Rule::Vector(7, (0, 0))),
            (8, Rule::Between(5, 2)),
            (5, Rule::At(9960, 13817)),
            (3, Rule::Between(4, 1)),
        ]);
        assert_eq!(positions[8], point(10185, 13797));
        assert_eq!(positions[6], None);
        assert_eq!(positions[7], None);
        assert_eq!(positions.iter().flatten().count(), 7);
    }

    #[test]
    fn combines_multiple_rules_for_same_target() {
        // Neither rule for M can initially be propagated, but together they fix B.
        let positions = solve_positions(3, &[
            (0, Rule::At(2, 4)),
            (1, Rule::Between(0, 2)),
            (1, Rule::Vector(2, (-3, -1))),
        ]);
        assert_eq!(positions, vec![point(2, 4), point(5, 5), point(8, 6)]);
    }

    #[test]
    fn accumulates_repeated_ids_and_keeps_fractions() {
        let positions = solve_positions(3, &[
            (0, Rule::At(1, 3)),
            (0, Rule::Between(0, 1)),
            (2, Rule::Between(1, 2)),
        ]);
        assert_eq!(positions, vec![point(1, 3); 3]);

        let positions = solve_positions(3, &[
            (0, Rule::At(0, 0)),
            (1, Rule::At(1, 3)),
            (2, Rule::Between(0, 1)),
        ]);
        assert_eq!(positions[2], Some((BigRational::new(1.into(), 2.into()), BigRational::new(3.into(), 2.into()))));
    }

    #[test]
    fn pivot_depending_on_free_variable_is_not_determined() {
        assert_eq!(solve_positions(3, &[(0, Rule::Between(1, 2))]), vec![None; 3]);
    }

    #[test]
    #[should_panic(expected = "Inconsistent position rules")]
    fn rejects_contradictions() {
        solve_positions(1, &[(0, Rule::At(0, 0)), (0, Rule::At(0, 1))]);
    }
}
