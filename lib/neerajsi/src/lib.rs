use std::{array, fmt, io::Read, iter::{FusedIterator, Sum}, ops::Range, time::Duration};
use num_derive::FromPrimitive;
use nalgebra::Vector2;
use std::time::Instant;
use std::iter::IntoIterator;
use itertools::Itertools;

pub fn read_stdin_input() -> Vec<u8>
{
    let mut buf = Vec::new();
    std::io::stdin().read_to_end(&mut buf).unwrap();

    buf
}

pub fn time_it<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();

    let ret = f();
    
    let elapsed = start.elapsed();
    println!("{name} took: {elapsed:?}");
    
    ret
}

#[derive(Debug, Clone)]
pub struct TimingBuffer(Vec<(&'static str, Duration)>);

impl TimingBuffer {
    pub fn new() -> Self
    {
        TimingBuffer(Vec::new())
    }

    pub fn dump(&mut self) {
        for (name, elapsed) in self.0.iter() {
            println!("{name} took: {elapsed:?}");
        }
    
        self.0.clear();
    }
}

impl Drop for TimingBuffer {
    fn drop(&mut self) {
        self.dump();
    }
}

pub fn time_it_buffered<T>(buffer: &mut TimingBuffer, name: &'static str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();

    let ret = f();
    
    let elapsed = start.elapsed();

    buffer.0.push((name, elapsed));

    ret
}

pub fn to_vector2<T>(val: &[T;2]) -> Vector2<T> 
    where T: Clone + Copy
{
    Vector2::new(val[0], val[1])
}

pub fn to_vector2_cast(val: &[usize;2]) -> Vector2<i64> 
{
    Vector2::new(val[0] as i64, val[1] as i64)
}

pub fn vector2_from_tuple<T>(val: (T, T)) -> Vector2<T>
    where T: Clone + Copy
{
    Vector2::new(val.0, val.1)
}

#[macro_export]
macro_rules! index2d {
    ($m:expr, $v:expr) => { ($m)[$v.x as usize][$v.y as usize] };
}

#[macro_export]
macro_rules! index2d_array {
    ($m:expr, $v:expr) => { ($m)[$v[0] as usize].as_ref()[$v[1] as usize] };
}


#[macro_export]
macro_rules! vec2d {
    ($r:expr, $c:expr, $defval: expr) => { vec![vec![$defval; $c]; $r] }
}

pub struct PositionIterator<I, J, F>
{
    data: I,
    predicate: F,
    current_iter: Option<J>,
    row: usize,
    col: usize,
}

impl<I: fmt::Debug, J: fmt::Debug, F> fmt::Debug for PositionIterator<I, J, F>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PositionIterator")
         .field("data", &self.data)
         .field("current_iter", &self.current_iter)
         .field("row", &self.row)
         .field("col", &self.col)
         .finish()
    }
}

impl<I, J, F> Iterator for PositionIterator<I, J, F>
where
    I: Iterator,
    I::Item: IntoIterator<IntoIter = J>,
    J: Iterator,
    F: Fn(J::Item) -> bool,
{
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(ref mut iter) = self.current_iter {
                while let Some(item) = iter.next() {
                    self.col += 1;
                    if (self.predicate)(item) {
                        return Some((self.row, self.col - 1));
                    }
                }
                self.current_iter = None;
                self.row += 1;
                self.col = 0;
            }

            match self.data.next() {
                Some(next_iterable) => {
                    self.current_iter = Some(next_iterable.into_iter());
                }
                None => return None,
            }
        }
    }
}

pub trait Iterable2d : Iterator
    where Self: Sized,
          Self::Item: IntoIterator
{
    fn positions2d<P>(self, predicate: P) -> PositionIterator<Self, <Self::Item as IntoIterator>::IntoIter, P>
        where P: Fn(<<Self as Iterator>::Item as IntoIterator>::Item) -> bool
    {
        PositionIterator{
            data: self,
            predicate,
            current_iter: None,
            row: 0,
            col: 0
        }
    }
}

impl<T> Iterable2d for T where T: Iterator<Item: IntoIterator> {}

pub trait SumMultiple<T, const C: usize>: Iterator
{
    fn sum_multiple(self) -> [T; C];
}

impl<I, T, const C: usize> SumMultiple<T, C> for I
    where I: Iterator<Item = [T;C]> + Sized,
          T: Sum + Zero + Clone + Copy
{
    fn sum_multiple(self) -> [T; C] {
        self.fold([T::zero();C], |acc, v| {
            array::from_fn(|i| acc[i] + v[i])
        })
    }
}
/*
pub trait CollectArray: Iterator
    where Self: Sized
{
    fn collect_array<const COUNT: usize>(mut self) -> Option<[Self::Item; COUNT]> {
        let mut array: [Option<Self::Item>; COUNT] = [const{ None }; COUNT];

        for i in 0..COUNT {
            if let Some(v) = self.next() {
                array[i] = Some(v);
            } else {
                return None;
            }
        }

        Some(array.map(|v| v.unwrap()))
    }
}

impl<T> CollectArray for T where T: Iterator {}
*/

pub const DIRECTION_VECTORS: [[i64;2]; 8] = [
    [0, -1], 
    [0, 1],
    [-1, 0],
    [1, 0],
    [-1, -1],
    [-1, 1],
    [1, 1],
    [1,-1]
];

#[derive(Debug, PartialEq, Eq, Clone, Copy, FromPrimitive, Hash)]
pub enum DirectionName {
    W = 0,
    E = 1,
    N = 2,
    S = 3,
    NW = 4,
    NE = 5,
    SE = 6,
    SW = 7
}

impl DirectionName {
    pub fn as_str(&self) -> &str {
        match self {
            W => "W",
            E => "E",
            N => "N",
            S => "S",
            NW => "NW",
            NE => "NE",
            SE => "SE",
            SW => "SW",
        }
    }
}

impl std::fmt::Display for DirectionName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TryFrom<DirectionName> for CardinalDirectionName {
    type Error = ();

    fn try_from(value: DirectionName) -> Result<Self, Self::Error> {
        match value {
            W => Ok(CardinalDirectionName::W),
            E => Ok(CardinalDirectionName::E),
            N => Ok(CardinalDirectionName::N),
            S => Ok(CardinalDirectionName::S),
            _ => Err(()),
        }
    }
}

impl TryFrom<(i64, i64)> for DirectionName {
    type Error = ();

    fn try_from(value: (i64, i64)) -> Result<Self, Self::Error> {
        match value {
            (0, -1) => Ok(W),
            (0, 1) => Ok(E),
            (-1, 0) => Ok(N),
            (1, 0) => Ok(S),
            (-1, -1) => Ok(NW),
            (-1, 1) => Ok(NE),
            (1, 1) => Ok(SE),
            (1, -1) => Ok(SW),
            _ => Err(()),
        }
    }
}

impl TryFrom<[i64; 2]> for DirectionName {
    type Error = ();

    fn try_from(value: [i64; 2]) -> Result<Self, Self::Error> {
        Self::try_from((value[0], value[1]))
    }
}

impl TryFrom<VectorType> for DirectionName {
    type Error = ();

    fn try_from(value: VectorType) -> Result<Self, Self::Error> {
        Self::try_from((value.x, value.y))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, FromPrimitive, Hash)]
pub enum CardinalDirectionName {
    W = DirectionName::W as isize,
    E = DirectionName::E as isize,
    N = DirectionName::N as isize,
    S = DirectionName::S as isize,
}

impl From<CardinalDirectionName> for DirectionName {
    fn from(value: CardinalDirectionName) -> Self {
        DirectionName::from_isize(value as isize).unwrap()
    }
}

use num_traits::{FromPrimitive, Num, Zero};
use DirectionName::*;

pub const DIRECTIONS4: [DirectionName; 4] = [W, E, N, S];
pub const DIRECTIONS8: [DirectionName; 8] = [W, E, N, S, NW, NE, SE, SW];

#[test]
fn check_directions() {

    const GRID: [[DirectionName; 3];3] = [
        [NW, N, NE],
        [W, SW, E,],
        [SW, S, SE],
    ];

    let pos = to_vector2(&[1, 1]);
    for d in DIRECTIONS8 {
        let dir = next_pos(pos, d);
        assert_eq!(index2d!(GRID, dir), d);
    }
}

const fn direction_bit(direction: DirectionName) -> u8 {
    1 << (direction as u8)
}

/// A compact set of the eight directions.
///
/// Iteration follows enum order (`W, E, N, S, NW, NE, SE, SW`), not clockwise order.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Hash)]
pub struct DirectionSet {
    bitset: u8,
}

impl DirectionSet {
    pub const EMPTY: Self = Self { bitset: 0 };
    pub const ALL: Self = Self { bitset: u8::MAX };
    pub const CARDINALS: Self = Self {
        bitset: direction_bit(W) | direction_bit(E) | direction_bit(N) | direction_bit(S),
    };
    pub const DIAGONALS: Self = Self {
        bitset: direction_bit(NW) | direction_bit(NE) | direction_bit(SE) | direction_bit(SW),
    };

    pub const fn new() -> Self {
        Self::EMPTY
    }

    /// Convenience constructor; directions can also be collected into a set.
    pub fn new_from(directions: impl IntoIterator<Item = DirectionName>) -> Self {
        directions.into_iter().collect()
    }

    pub const fn cardinals_from(direction: DirectionName) -> Self {
        let mut set = Self::EMPTY;
        match direction {
            W | E | N | S => {set.insert(direction);},
            NW => {
                set.insert(N);
                set.insert(W);
            },
            NE => {
                set.insert(N);
                set.insert(E);
            }
            SE => {
                set.insert(S);
                set.insert(E);
            },
            SW => {
                set.insert(S);
                set.insert(W);
            },
        }
        set
    }

    pub const fn len(&self) -> usize {
        self.bitset.count_ones() as usize
    }

    pub const fn is_empty(&self) -> bool {
        self.bitset == 0
    }

    pub const fn clear(&mut self) {
        self.bitset = 0;
    }

    /// Inserts a direction, returning whether it was newly added.
    pub const fn insert(&mut self, direction: DirectionName) -> bool {
        let was_present = self.contains(direction);
        self.bitset |= direction_bit(direction);
        !was_present
    }

    /// Compatibility alias for insertion, without a return value.
    pub const fn add(&mut self, direction: DirectionName) {
        self.insert(direction);
    }

    /// Removes a direction, returning whether it was present.
    pub const fn remove(&mut self, direction: DirectionName) -> bool {
        let was_present = self.contains(direction);
        self.bitset &= !direction_bit(direction);
        was_present
    }

    pub const fn contains(&self, direction: DirectionName) -> bool {
        (self.bitset & direction_bit(direction)) != 0
    }

    pub const fn is_subset(&self, other: &Self) -> bool {
        (self.bitset & !other.bitset) == 0
    }

    pub const fn is_superset(&self, other: &Self) -> bool {
        other.is_subset(self)
    }

    pub const fn is_disjoint(&self, other: &Self) -> bool {
        (self.bitset & other.bitset) == 0
    }

    pub const fn union(&self, other: &Self) -> Self {
        Self { bitset: self.bitset | other.bitset }
    }

    pub const fn intersection(&self, other: &Self) -> Self {
        Self { bitset: self.bitset & other.bitset }
    }
    
    pub const fn difference(&self, other: &Self) -> Self {
        Self { bitset: self.bitset & !other.bitset }
    }

    pub const fn symmetric_difference(&self, other: &Self) -> Self {
        Self { bitset: self.bitset ^ other.bitset }
    }

    /// Returns an independent iterator over a copy of this set.
    pub const fn iter(&self) -> DirectionSetIterator {
        DirectionSetIterator(*self)
    }
}

impl From<DirectionName> for DirectionSet {
    fn from(direction: DirectionName) -> Self {
        Self { bitset: direction_bit(direction) }
    }
}

impl FromIterator<DirectionName> for DirectionSet {
    fn from_iter<I: IntoIterator<Item = DirectionName>>(directions: I) -> Self {
        let mut set = Self::new();
        set.extend(directions);
        set
    }
}

impl Extend<DirectionName> for DirectionSet {
    fn extend<I: IntoIterator<Item = DirectionName>>(&mut self, directions: I) {
        for direction in directions {
            self.insert(direction);
        }
    }
}

impl<'a> FromIterator<&'a DirectionName> for DirectionSet {
    fn from_iter<I: IntoIterator<Item = &'a DirectionName>>(directions: I) -> Self {
        directions.into_iter().copied().collect()
    }
}

impl<'a> Extend<&'a DirectionName> for DirectionSet {
    fn extend<I: IntoIterator<Item = &'a DirectionName>>(&mut self, directions: I) {
        self.extend(directions.into_iter().copied());
    }
}

impl std::ops::BitAnd for DirectionSet {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(&rhs)
    }
}

impl std::ops::BitOr for DirectionSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(&rhs)
    }
}

impl std::ops::BitXor for DirectionSet {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        self.symmetric_difference(&rhs)
    }
}

impl std::ops::Sub for DirectionSet {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.difference(&rhs)
    }
}

impl std::ops::Not for DirectionSet {
    type Output = Self;

    fn not(self) -> Self::Output {
        // All eight bits represent valid directions, so no mask is needed.
        Self { bitset: !self.bitset }
    }
}

impl std::ops::BitAndAssign for DirectionSet {
    fn bitand_assign(&mut self, rhs: Self) {
        self.bitset &= rhs.bitset;
    }
}

impl std::ops::BitOrAssign for DirectionSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.bitset |= rhs.bitset;
    }
}

impl std::ops::BitXorAssign for DirectionSet {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.bitset ^= rhs.bitset;
    }
}

impl std::ops::SubAssign for DirectionSet {
    fn sub_assign(&mut self, rhs: Self) {
        self.bitset &= !rhs.bitset;
    }
}

#[derive(Debug, Clone)]
pub struct DirectionSetIterator (DirectionSet);

impl Iterator for DirectionSetIterator {
    type Item = DirectionName;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0.is_empty() {
            return None;
        }

        let direction = DIRECTIONS8[self.0.bitset.trailing_zeros() as usize];
        self.0.bitset &= self.0.bitset - 1;
        Some(direction)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.len();
        (len, Some(len))
    }
}

impl DoubleEndedIterator for DirectionSetIterator {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.0.is_empty() {
            return None;
        }

        let index = (u8::BITS - 1 - self.0.bitset.leading_zeros()) as usize;
        let direction = DIRECTIONS8[index];
        self.0.remove(direction);
        Some(direction)
    }
}

impl ExactSizeIterator for DirectionSetIterator {}
impl FusedIterator for DirectionSetIterator {}

impl IntoIterator for DirectionSet {
    type Item = DirectionName;
    type IntoIter = DirectionSetIterator;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl IntoIterator for &DirectionSet {
    type Item = DirectionName;
    type IntoIter = DirectionSetIterator;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod direction_set_tests {
    use super::*;

    #[test]
    fn constants_and_collection_traits() {
        for (index, direction) in DIRECTIONS8.into_iter().enumerate() {
            assert_eq!(direction as usize, index);
            assert_eq!(direction_bit(direction), 1 << index);
        }

        assert_eq!(DirectionSet::default(), DirectionSet::EMPTY);
        assert_eq!(DirectionSet::new(), DirectionSet::EMPTY);
        assert_eq!(DIRECTIONS8.into_iter().collect::<DirectionSet>(), DirectionSet::ALL);
        assert_eq!(DIRECTIONS4.iter().collect::<DirectionSet>(), DirectionSet::CARDINALS);
        assert_eq!(!DirectionSet::CARDINALS, DirectionSet::DIAGONALS);
        assert_eq!(DirectionSet::CARDINALS | DirectionSet::DIAGONALS, DirectionSet::ALL);
        assert!(DirectionSet::CARDINALS.is_disjoint(&DirectionSet::DIAGONALS));
        assert_eq!(DirectionSet::new_from([N, N, E]).len(), 2);

        let mut set = DirectionSet::from(N);
        set.extend([E, E]);
        set.extend([S, S].iter());
        set.add(W);
        assert_eq!(set, DirectionSet::CARDINALS);
        set.clear();
        assert_eq!(set, DirectionSet::EMPTY);
    }

    #[test]
    fn exhaustive_membership_and_mutation() {
        for bits in 0..=u8::MAX {
            let set = DirectionSet { bitset: bits };
            assert_eq!(set.len(), bits.count_ones() as usize);
            assert_eq!(set.is_empty(), bits == 0);

            for direction in DIRECTIONS8 {
                let present = bits & direction_bit(direction) != 0;
                assert_eq!(set.contains(direction), present);

                let mut inserted = set;
                assert_eq!(inserted.insert(direction), !present);
                assert!(inserted.contains(direction));
                assert!(!inserted.insert(direction));
                assert_eq!(inserted.len(), set.len() + usize::from(!present));

                let mut removed = set;
                assert_eq!(removed.remove(direction), present);
                assert!(!removed.contains(direction));
                assert!(!removed.remove(direction));
                assert_eq!(removed.len(), set.len() - usize::from(present));
            }

            let mut cleared = set;
            cleared.clear();
            assert!(cleared.is_empty());
        }
    }

    #[test]
    fn exhaustive_iteration() {
        for bits in 0..=u8::MAX {
            let set = DirectionSet { bitset: bits };
            let expected: Vec<_> = DIRECTIONS8.into_iter()
                .filter(|&direction| set.contains(direction))
                .collect();
            assert_eq!(set.into_iter().collect::<Vec<_>>(), expected);
            assert_eq!((&set).into_iter().collect::<Vec<_>>(), expected);
            assert_eq!(set.iter().rev().collect::<Vec<_>>(), expected.iter().rev().copied().collect::<Vec<_>>());
            assert_eq!(set.iter().collect::<DirectionSet>(), set);

            // Alternate ends to check that front/back never yield the same bit twice.
            let mut iter = set.iter();
            let mut remaining = expected.as_slice();
            let mut take_front = true;
            while !remaining.is_empty() {
                assert_eq!(iter.len(), remaining.len());
                assert_eq!(iter.size_hint(), (remaining.len(), Some(remaining.len())));
                assert_eq!(iter.clone().collect::<Vec<_>>(), remaining);
                if take_front {
                    assert_eq!(iter.next(), Some(remaining[0]));
                    remaining = &remaining[1..];
                } else {
                    assert_eq!(iter.next_back(), remaining.last().copied());
                    remaining = &remaining[..remaining.len() - 1];
                }
                take_front = !take_front;
            }
            assert_eq!(iter.len(), 0);
            assert_eq!(iter.size_hint(), (0, Some(0)));
            assert_eq!(iter.next(), None);
            assert_eq!(iter.next_back(), None);
            assert_eq!(iter.next(), None);
        }
    }

    #[test]
    fn exhaustive_set_algebra() {
        for left_bits in 0..=u8::MAX {
            let left = DirectionSet { bitset: left_bits };
            assert_eq!((!left).bitset, !left_bits);
            assert_eq!(left | !left, DirectionSet::ALL);
            assert_eq!(left & !left, DirectionSet::EMPTY);

            for right_bits in 0..=u8::MAX {
                let right = DirectionSet { bitset: right_bits };
                let union = left.union(&right);
                let intersection = left.intersection(&right);
                let difference = left.difference(&right);
                let symmetric_difference = left.symmetric_difference(&right);

                for direction in DIRECTIONS8 {
                    let a = left.contains(direction);
                    let b = right.contains(direction);
                    assert_eq!(union.contains(direction), a || b);
                    assert_eq!(intersection.contains(direction), a && b);
                    assert_eq!(difference.contains(direction), a && !b);
                    assert_eq!(symmetric_difference.contains(direction), a != b);
                }

                assert_eq!(left.is_subset(&right), DIRECTIONS8.into_iter().all(|d| !left.contains(d) || right.contains(d)));
                assert_eq!(left.is_superset(&right), right.is_subset(&left));
                assert_eq!(left.is_disjoint(&right), intersection.is_empty());
                assert_eq!(left | right, union);
                assert_eq!(left & right, intersection);
                assert_eq!(left - right, difference);
                assert_eq!(left ^ right, symmetric_difference);

                let mut assigned = left;
                assigned |= right;
                assert_eq!(assigned, union);
                assigned = left;
                assigned &= right;
                assert_eq!(assigned, intersection);
                assigned = left;
                assigned -= right;
                assert_eq!(assigned, difference);
                assigned = left;
                assigned ^= right;
                assert_eq!(assigned, symmetric_difference);
            }
        }
    }
}

pub type VectorType = Vector2<i64>;

pub fn direction_vector(direction: DirectionName) -> VectorType {
    to_vector2(&DIRECTION_VECTORS[direction as usize])
}

pub fn next_pos_cardinal(pos: VectorType, direction: CardinalDirectionName) -> VectorType {
    next_pos(pos, direction.into())
}

pub fn next_pos(pos: VectorType, direction: DirectionName) -> VectorType {
    pos + direction_vector(direction)
}

pub fn opposite_dir_cardinal(direction: CardinalDirectionName) -> CardinalDirectionName {
    use CardinalDirectionName::*;
    match direction {
        N => S,
        S => N,
        E => W,
        W => E,
    }
}

pub fn opposite_dir(direction: DirectionName) -> DirectionName {
    use DirectionName::*;
    match direction {
        N => S,
        S => N,
        E => W,
        W => E,
        NW => SE,
        NE => SW,
        SE => NW,
        SW => NE,
    }
}

pub type Location = [usize;2];

#[derive(Debug, Clone, Copy)]
pub struct Grid {
    rows: usize,
    cols: usize
}

impl Grid {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self { rows, cols }
    }

    pub fn from_map<'a, T>(map: &'a [impl AsRef<[T]>]) -> Self 
    where T: 'a
    {
        let rows = map.len();
        let cols = map[0].as_ref().len();
        assert!(map.iter().all(|r| r.as_ref().len() == cols));
        Self::new(rows, cols)
    }

    pub fn add_direction(&self, location: Location, direction: [i64;2]) -> Option<Location> {        
        let new_loc: [Option<usize>;2] = std::array::from_fn(|a| location[a].checked_add_signed(direction[a] as isize));
                    
        if let [Some(r), Some(c)] = new_loc {
            if (r < self.rows) && (c < self.cols) {
                return Some([r, c]);
            }
        }

        None
    }

    pub fn add_cardinal(&self, location: Location, direction: CardinalDirectionName) -> Option<Location>
    {
        self.add_direction(location, DIRECTION_VECTORS[direction as usize])
    }

    pub fn neighbors(&self, location: Location) -> DirectionIterator {
        DirectionIterator::new_all_dirs(location, self.rows, self.cols)
    }

    pub fn neighbors_cardinal(&self, location: Location) -> DirectionIterator {
        DirectionIterator::new_cardinal(location, self.rows, self.cols)
    }

    pub fn neighbors_iter<'a, I> (&'a self, location: Location, dirs: I) -> impl Iterator<Item = Location> + use<'a, I>
        where I: IntoIterator<Item = &'a DirectionName> + 'a
    {
        dirs.into_iter().filter_map( move |d| {
            self.add_direction(location, DIRECTION_VECTORS[*d as usize])
        })
    }

    pub fn neighbors_iter_cardinal<'a, I> (&'a self, location: Location, dirs: I) -> impl Iterator<Item = Location> + use<'a, I>
        where I: IntoIterator<Item = &'a CardinalDirectionName> + 'a
    {
        dirs.into_iter().filter_map( move |d| {
            self.add_direction(location, DIRECTION_VECTORS[*d as usize])
        })
    }

    pub fn new_map<T>(&self, val: T) -> Vec<Vec<T>> 
    where T: Clone {

        vec![vec![val; self.cols()]; self.rows()]
    }

    pub fn dimension(&self, d: usize) -> usize {
        match d {
            0 => self.rows,
            1 => self.cols,
            _ => panic!("invalid dimension {d}"),
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn cell_count(&self) -> usize {
        self.rows * self.cols
    }

    pub fn row_range(&self) -> Range<usize> {
        0..self.rows
    }

    pub fn col_range(&self) -> Range<usize> {
        0..self.cols
    }

    pub fn cell_range(&self) -> impl Iterator<Item = Location> {
        self.row_range().cartesian_product(self.col_range()).map(|a| a.into())
    }

    pub fn in_bounds(&self, loc: &Location) -> bool {
        (loc[0] < self.rows) && (loc[1] < self.cols())
    }
}

pub fn taxicab_distance<T>(a: [T;2], b: [T;2]) -> T
    where T: Copy + Clone + Num + Ord + Sum
{
    a.iter().zip(b.iter()).map(|(&a, &b)| if a >= b { a - b } else { b - a } ).sum()
}

#[derive(Debug)]
pub struct DirectionIterator {
    location: Location,
    grid: Grid,
    current_dir: usize,
    dir_count: usize
}

impl DirectionIterator {
    pub fn new_cardinal(location: Location, rows: usize, cols: usize) -> Self
    {
        Self{location, grid: Grid{rows, cols}, current_dir:0, dir_count:4}
    }

    pub fn new_all_dirs(location: Location, rows: usize, cols: usize) -> Self
    {
        Self{location, grid: Grid{rows, cols}, current_dir:0, dir_count:8}
    }
}

impl Iterator for DirectionIterator {
    type Item = Location;

    fn next(&mut self) -> Option<Self::Item> {
        while self.current_dir < self.dir_count {
            let d = DIRECTION_VECTORS[self.current_dir];
            self.current_dir += 1;

            if let Some(new_loc) = self.grid.add_direction(self.location, d) {
                return Some(new_loc);
            }
        }

        None
    }
}

impl std::iter::FusedIterator for DirectionIterator {}

pub fn neighbors<'a, S, T>(map: &'a [S], location: Location) -> impl Iterator<Item = (Location, &'a T)>
where
    S: AsRef<[T]>,
    T: 'a
{
    DirectionIterator::new_all_dirs(location, map.len(), map[0].as_ref().len())
        .map(|d| {
            (d, &index2d_array!(map, d))
        })
}

pub fn neighbors_cardinal<'a, S, T>(map: &'a [S], location: Location) -> impl Iterator<Item = (Location, &'a T)>
where
    S: AsRef<[T]>,
    T: 'a
{
    DirectionIterator::new_cardinal(location, map.len(), map[0].as_ref().len())
        .map(|d| {
            (d, &index2d_array!(map, d))
        })
}