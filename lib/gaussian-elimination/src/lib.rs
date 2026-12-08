//! Gauss–Jordan elimination for augmented matrices with one or more right-hand sides.
//!
//! The scalar type is generic: exact rationals are recommended. Integer types
//! compile, but are unsuitable because pivot normalization requires exact division.
//! Floating-point types use exact zero comparisons and first-nonzero pivoting;
//! use a numerical solver with magnitude-based pivoting for approximate data.

use std::ops::{Div, Mul, Sub};

use nalgebra::{DMatrix, Scalar};
use num_traits::{One, Zero};

/// Metadata for a matrix reduced by [`gauss_jordan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reduction {
    /// Variable column of each pivot, in row order. Its length is the rank.
    pub pivot_columns: Vec<usize>,
    /// Absolute matrix column indices of inconsistent right-hand sides.
    ///
    /// Each such column has a nonzero entry in a row whose variable
    /// coefficients are all zero. Other right-hand sides may still be consistent.
    pub inconsistent_rhs_columns: Vec<usize>,
}

/// Reduce an augmented matrix to reduced row-echelon form in place.
///
/// The first `variable_columns` columns contain coefficients; all remaining
/// columns are right-hand sides. Only coefficient columns are used as pivots,
/// but every row operation is applied to every right-hand side. Rectangular
/// and rank-deficient systems are supported, without adding or removing rows.
///
/// A pivot variable is uniquely determined (for a consistent right-hand side)
/// if its reduced row has no nonzero coefficient in any other variable column.
/// The corresponding right-hand-side entry is then its value.
///
/// Scalars must obey field arithmetic, including exact division by nonzero
/// elements. No `Copy` bound is required, so `BigRational` is supported.
///
/// # Panics
///
/// Panics if `variable_columns` exceeds the matrix's column count.
pub fn gauss_jordan<T>(matrix: &mut DMatrix<T>, variable_columns: usize) -> Reduction
where
    T: Scalar + Zero + One + Div<Output = T> + Mul<Output = T> + Sub<Output = T>,
{
    assert!(variable_columns <= matrix.ncols());

    let mut pivot_columns = Vec::new();
    for column in 0..variable_columns {
        let pivot_row = pivot_columns.len();
        let Some(source_row) =
            (pivot_row..matrix.nrows()).find(|&row| !matrix[(row, column)].is_zero())
        else {
            continue;
        };

        matrix.swap_rows(source_row, pivot_row);
        let pivot = matrix[(pivot_row, column)].clone();
        for c in column + 1..matrix.ncols() {
            matrix[(pivot_row, c)] = matrix[(pivot_row, c)].clone() / pivot.clone();
        }
        matrix[(pivot_row, column)] = T::one();

        for row in 0..matrix.nrows() {
            if row == pivot_row || matrix[(row, column)].is_zero() {
                continue;
            }
            let factor = matrix[(row, column)].clone();
            for c in column + 1..matrix.ncols() {
                matrix[(row, c)] =
                    matrix[(row, c)].clone() - factor.clone() * matrix[(pivot_row, c)].clone();
            }
            matrix[(row, column)] = T::zero();
        }
        pivot_columns.push(column);
    }

    let inconsistent_rhs_columns = (variable_columns..matrix.ncols())
        .filter(|&c| (pivot_columns.len()..matrix.nrows()).any(|r| !matrix[(r, c)].is_zero()))
        .collect();

    Reduction {
        pivot_columns,
        inconsistent_rhs_columns,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_rational::{BigRational, Rational64};

    fn matrix(rows: usize, columns: usize, entries: &[i64]) -> DMatrix<Rational64> {
        DMatrix::from_row_slice(
            rows,
            columns,
            &entries
                .iter()
                .copied()
                .map(Rational64::from_integer)
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn solves_both_coordinates() {
        let mut a = matrix(3, 5, &[1, 0, 0, 2, 4, -1, 2, -1, 0, 0, -1, 0, 1, 6, 2]);
        let reduction = gauss_jordan(&mut a, 3);
        assert_eq!(reduction.pivot_columns, vec![0, 1, 2]);
        assert!(reduction.inconsistent_rhs_columns.is_empty());
        assert_eq!(
            a,
            matrix(3, 5, &[1, 0, 0, 2, 4, 0, 1, 0, 5, 5, 0, 0, 1, 8, 6])
        );
    }

    #[test]
    fn skips_free_columns_and_swaps_rows() {
        let mut a = matrix(2, 5, &[0, 0, 2, 4, 6, 0, 3, 3, 9, 12]);
        let reduction = gauss_jordan(&mut a, 3);
        assert_eq!(reduction.pivot_columns, vec![1, 2]);
        assert_eq!(a, matrix(2, 5, &[0, 1, 0, 1, 1, 0, 0, 1, 2, 3]));
    }

    #[test]
    fn reports_inconsistency_per_rhs() {
        let mut a = matrix(3, 3, &[1, 2, 3, 2, 4, 7, 0, 0, 0]);
        let reduction = gauss_jordan(&mut a, 1);
        assert_eq!(reduction.pivot_columns, vec![0]);
        assert_eq!(reduction.inconsistent_rhs_columns, vec![2]);
    }

    #[test]
    fn retains_fractional_answers() {
        let mut a = matrix(1, 2, &[2, 1]);
        gauss_jordan(&mut a, 1);
        assert_eq!(a[(0, 1)], Rational64::new(1, 2));
    }

    #[test]
    fn supports_non_copy_scalars() {
        let mut a = DMatrix::from_row_slice(
            1,
            2,
            &[
                BigRational::from_integer(2.into()),
                BigRational::from_integer(1.into()),
            ],
        );
        gauss_jordan(&mut a, 1);
        assert_eq!(a[(0, 1)], BigRational::new(1.into(), 2.into()));
    }

    #[test]
    fn supports_empty_and_coefficient_only_matrices() {
        let mut empty = DMatrix::<Rational64>::zeros(0, 4);
        assert!(gauss_jordan(&mut empty, 2).pivot_columns.is_empty());
        let mut coefficients = matrix(2, 2, &[0, 1, 1, 0]);
        assert_eq!(gauss_jordan(&mut coefficients, 2).pivot_columns, vec![0, 1]);
        assert_eq!(coefficients, DMatrix::identity(2, 2));
        let mut constants = matrix(1, 2, &[0, 1]);
        assert_eq!(
            gauss_jordan(&mut constants, 0).inconsistent_rhs_columns,
            vec![1]
        );
    }

    #[test]
    #[should_panic]
    fn rejects_invalid_variable_count() {
        gauss_jordan(&mut matrix(1, 1, &[1]), 2);
    }
}
