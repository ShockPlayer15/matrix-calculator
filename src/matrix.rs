use std::error::Error;
use std::fmt;
use std::ops::{Add, Mul, Sub};
use std::str::FromStr;

/// Errors returned by matrix construction, parsing, indexing, and arithmetic operations.
#[derive(Debug, Clone, PartialEq)]
pub enum MatrixError {
    EmptyMatrix,
    InvalidDimensions {
        rows: usize,
        cols: usize,
        expected: usize,
        actual: usize,
    },
    JaggedRows {
        row: usize,
        expected: usize,
        actual: usize,
    },
    DimensionMismatch {
        op: &'static str,
        left: (usize, usize),
        right: (usize, usize),
    },
    ParseError {
        row: usize,
        col: usize,
        token: String,
    },
    NonFiniteValue {
        row: usize,
        col: usize,
    },
    IndexOutOfBounds {
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
    },
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatrixError::EmptyMatrix => {
                write!(f, "matrix must have at least 1 row and 1 column")
            }
            MatrixError::InvalidDimensions {
                rows,
                cols,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "invalid data length for {}x{} matrix: expected {} elements, got {}",
                    rows, cols, expected, actual
                )
            }
            MatrixError::JaggedRows {
                row,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "row {} has {} column(s), expected {}",
                    row + 1,
                    actual,
                    expected
                )
            }
            MatrixError::DimensionMismatch { op, left, right } => {
                write!(
                    f,
                    "incompatible dimensions for {}: left is {}x{}, right is {}x{}",
                    op, left.0, left.1, right.0, right.1
                )
            }
            MatrixError::ParseError { row, col, token } => {
                write!(
                    f,
                    "failed to parse number at row {}, column {}: {:?}",
                    row + 1,
                    col + 1,
                    token
                )
            }
            MatrixError::NonFiniteValue { row, col } => {
                write!(
                    f,
                    "non-finite value (NaN or infinity) at row {}, column {}",
                    row + 1,
                    col + 1
                )
            }
            MatrixError::IndexOutOfBounds {
                row,
                col,
                rows,
                cols,
            } => {
                write!(
                    f,
                    "index ({}, {}) out of bounds for {}x{} matrix",
                    row, col, rows, cols
                )
            }
        }
    }
}

impl Error for MatrixError {}

#[inline]
fn normalize_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// A dense row-major matrix of `f64` values with at least 1 row and 1 column.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    /// Creates a new `Matrix` from dimensions and row-major flat data.
    pub fn new(rows: usize, cols: usize, mut data: Vec<f64>) -> Result<Self, MatrixError> {
        if rows == 0 || cols == 0 {
            return Err(MatrixError::EmptyMatrix);
        }
        let expected = rows
            .checked_mul(cols)
            .ok_or(MatrixError::InvalidDimensions {
                rows,
                cols,
                expected: usize::MAX,
                actual: data.len(),
            })?;
        if data.len() != expected {
            return Err(MatrixError::InvalidDimensions {
                rows,
                cols,
                expected,
                actual: data.len(),
            });
        }
        for (idx, val) in data.iter_mut().enumerate() {
            if !val.is_finite() {
                return Err(MatrixError::NonFiniteValue {
                    row: idx / cols,
                    col: idx % cols,
                });
            }
            *val = normalize_zero(*val);
        }
        Ok(Self { rows, cols, data })
    }

    /// Creates a `Matrix` from a list of rows, checking that all rows have equal non-zero length.
    pub fn from_rows(rows_vec: Vec<Vec<f64>>) -> Result<Self, MatrixError> {
        if rows_vec.is_empty() || rows_vec[0].is_empty() {
            return Err(MatrixError::EmptyMatrix);
        }
        let rows = rows_vec.len();
        let cols = rows_vec[0].len();
        let mut data = Vec::with_capacity(rows * cols);
        for (r, row) in rows_vec.into_iter().enumerate() {
            if row.len() != cols {
                return Err(MatrixError::JaggedRows {
                    row: r,
                    expected: cols,
                    actual: row.len(),
                });
            }
            for (c, val) in row.into_iter().enumerate() {
                if !val.is_finite() {
                    return Err(MatrixError::NonFiniteValue { row: r, col: c });
                }
                data.push(normalize_zero(val));
            }
        }
        Ok(Self { rows, cols, data })
    }

    /// Creates a `rows x cols` zero matrix.
    pub fn zeros(rows: usize, cols: usize) -> Result<Self, MatrixError> {
        if rows == 0 || cols == 0 {
            return Err(MatrixError::EmptyMatrix);
        }
        let len = rows
            .checked_mul(cols)
            .ok_or(MatrixError::InvalidDimensions {
                rows,
                cols,
                expected: usize::MAX,
                actual: 0,
            })?;
        Ok(Self {
            rows,
            cols,
            data: vec![0.0; len],
        })
    }

    /// Creates a `size x size` identity matrix.
    pub fn identity(size: usize) -> Result<Self, MatrixError> {
        let mut mat = Self::zeros(size, size)?;
        for i in 0..size {
            mat.data[i * size + i] = 1.0;
        }
        Ok(mat)
    }

    /// Returns the number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the number of columns.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Returns `(rows, cols)`.
    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    /// Returns a slice of the underlying row-major data.
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    /// Gets the element at `(row, col)`.
    pub fn get(&self, row: usize, col: usize) -> Result<f64, MatrixError> {
        if row >= self.rows || col >= self.cols {
            return Err(MatrixError::IndexOutOfBounds {
                row,
                col,
                rows: self.rows,
                cols: self.cols,
            });
        }
        Ok(self.data[row * self.cols + col])
    }

    /// Sets the element at `(row, col)`.
    pub fn set(&mut self, row: usize, col: usize, value: f64) -> Result<(), MatrixError> {
        if row >= self.rows || col >= self.cols {
            return Err(MatrixError::IndexOutOfBounds {
                row,
                col,
                rows: self.rows,
                cols: self.cols,
            });
        }
        if !value.is_finite() {
            return Err(MatrixError::NonFiniteValue { row, col });
        }
        self.data[row * self.cols + col] = normalize_zero(value);
        Ok(())
    }

    /// Compares two matrices element-wise within `epsilon`.
    pub fn approx_eq(&self, other: &Self, epsilon: f64) -> bool {
        if self.shape() != other.shape() {
            return false;
        }
        self.data
            .iter()
            .zip(other.data.iter())
            .all(|(a, b)| (a - b).abs() <= epsilon)
    }

    /// Parses a single row string (space- or comma-separated numbers, optionally wrapped in `[...]`).
    pub fn parse_row(line: &str, row_index: usize) -> Result<Vec<f64>, MatrixError> {
        let cleaned = line.replace(['[', ']', ','], " ");
        let mut values = Vec::new();
        for (col_index, token) in cleaned.split_whitespace().enumerate() {
            let parsed: f64 = token.parse().map_err(|_| MatrixError::ParseError {
                row: row_index,
                col: col_index,
                token: token.to_string(),
            })?;
            if !parsed.is_finite() {
                return Err(MatrixError::NonFiniteValue {
                    row: row_index,
                    col: col_index,
                });
            }
            values.push(normalize_zero(parsed));
        }
        if values.is_empty() {
            return Err(MatrixError::EmptyMatrix);
        }
        Ok(values)
    }

    /// Parses a matrix from text with rows separated by `;` or newlines.
    pub fn parse(input: &str) -> Result<Self, MatrixError> {
        let mut rows = Vec::new();
        for raw_line in input.split([';', '\n']) {
            if raw_line.replace(['[', ']', ','], " ").trim().is_empty() {
                continue;
            }
            let row_index = rows.len();
            rows.push(Self::parse_row(raw_line, row_index)?);
        }
        Self::from_rows(rows)
    }

    /// Adds two matrices of identical dimensions.
    pub fn add(&self, rhs: &Self) -> Result<Self, MatrixError> {
        if self.shape() != rhs.shape() {
            return Err(MatrixError::DimensionMismatch {
                op: "addition",
                left: self.shape(),
                right: rhs.shape(),
            });
        }
        let data = self
            .data
            .iter()
            .zip(rhs.data.iter())
            .map(|(a, b)| normalize_zero(a + b))
            .collect();
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }

    /// Subtracts `rhs` from `self` for matrices of identical dimensions.
    pub fn sub(&self, rhs: &Self) -> Result<Self, MatrixError> {
        if self.shape() != rhs.shape() {
            return Err(MatrixError::DimensionMismatch {
                op: "subtraction",
                left: self.shape(),
                right: rhs.shape(),
            });
        }
        let data = self
            .data
            .iter()
            .zip(rhs.data.iter())
            .map(|(a, b)| normalize_zero(a - b))
            .collect();
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }

    /// Multiplies `self` (`m x k`) by `rhs` (`k x n`), producing an `m x n` matrix.
    pub fn mul(&self, rhs: &Self) -> Result<Self, MatrixError> {
        if self.cols != rhs.rows {
            return Err(MatrixError::DimensionMismatch {
                op: "multiplication",
                left: self.shape(),
                right: rhs.shape(),
            });
        }
        let m = self.rows;
        let k_len = self.cols;
        let n = rhs.cols;
        let mut data = vec![0.0; m * n];

        for i in 0..m {
            let a_row = &self.data[i * k_len..(i + 1) * k_len];
            let out_row = &mut data[i * n..(i + 1) * n];
            for (k, &a_ik) in a_row.iter().enumerate() {
                if a_ik == 0.0 {
                    continue;
                }
                let b_row = &rhs.data[k * n..(k + 1) * n];
                for j in 0..n {
                    out_row[j] += a_ik * b_row[j];
                }
            }
        }

        for val in &mut data {
            *val = normalize_zero(*val);
        }

        Ok(Self {
            rows: m,
            cols: n,
            data,
        })
    }

    /// Multiplies every element of the matrix by `scalar`.
    pub fn scale(&self, scalar: f64) -> Result<Self, MatrixError> {
        if !scalar.is_finite() {
            return Err(MatrixError::NonFiniteValue { row: 0, col: 0 });
        }
        let data = self
            .data
            .iter()
            .map(|&v| normalize_zero(v * scalar))
            .collect();
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }

    /// Returns the transpose of this matrix (`cols x rows`).
    pub fn transpose(&self) -> Self {
        let mut data = vec![0.0; self.rows * self.cols];
        for r in 0..self.rows {
            for c in 0..self.cols {
                data[c * self.rows + r] = self.data[r * self.cols + c];
            }
        }
        Self {
            rows: self.cols,
            cols: self.rows,
            data,
        }
    }
}

impl FromStr for Matrix {
    type Err = MatrixError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Add for &Matrix {
    type Output = Result<Matrix, MatrixError>;

    fn add(self, rhs: Self) -> Self::Output {
        Matrix::add(self, rhs)
    }
}

impl Sub for &Matrix {
    type Output = Result<Matrix, MatrixError>;

    fn sub(self, rhs: Self) -> Self::Output {
        Matrix::sub(self, rhs)
    }
}

impl Mul for &Matrix {
    type Output = Result<Matrix, MatrixError>;

    fn mul(self, rhs: Self) -> Self::Output {
        Matrix::mul(self, rhs)
    }
}

fn format_number(val: f64) -> String {
    if val == 0.0 {
        return "0".to_string();
    }
    let abs = val.abs();
    if val.fract() == 0.0 && abs < 1e15 {
        return format!("{:.0}", val);
    }
    if (1e-4..1e12).contains(&abs) {
        let mut s = format!("{:.6}", val);
        if s.contains('.') {
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        if s == "-0" {
            return "0".to_string();
        }
        s
    } else {
        format!("{:.4e}", val)
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut formatted: Vec<Vec<String>> = Vec::with_capacity(self.rows);
        let mut col_widths = vec![0usize; self.cols];

        for r in 0..self.rows {
            let mut row_strs = Vec::with_capacity(self.cols);
            for c in 0..self.cols {
                let s = format_number(self.data[r * self.cols + c]);
                if s.len() > col_widths[c] {
                    col_widths[c] = s.len();
                }
                row_strs.push(s);
            }
            formatted.push(row_strs);
        }

        for (r, row_strs) in formatted.iter().enumerate() {
            let (left, right) = if self.rows == 1 {
                ("[ ", " ]")
            } else if r == 0 {
                ("┌ ", " ┐")
            } else if r + 1 == self.rows {
                ("└ ", " ┘")
            } else {
                ("│ ", " │")
            };

            f.write_str(left)?;
            for (c, cell) in row_strs.iter().enumerate() {
                if c > 0 {
                    f.write_str("  ")?;
                }
                write!(f, "{:>width$}", cell, width = col_widths[c])?;
            }
            f.write_str(right)?;
            if r + 1 < self.rows {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructors_and_validation() {
        assert_eq!(Matrix::new(0, 2, vec![]), Err(MatrixError::EmptyMatrix));
        assert_eq!(Matrix::new(2, 0, vec![]), Err(MatrixError::EmptyMatrix));
        assert_eq!(
            Matrix::new(2, 2, vec![1.0, 2.0, 3.0]),
            Err(MatrixError::InvalidDimensions {
                rows: 2,
                cols: 2,
                expected: 4,
                actual: 3,
            })
        );
        assert_eq!(
            Matrix::new(1, 2, vec![1.0, f64::NAN]),
            Err(MatrixError::NonFiniteValue { row: 0, col: 1 })
        );
        assert_eq!(
            Matrix::new(1, 2, vec![f64::INFINITY, 2.0]),
            Err(MatrixError::NonFiniteValue { row: 0, col: 0 })
        );

        assert_eq!(Matrix::from_rows(vec![]), Err(MatrixError::EmptyMatrix));
        assert_eq!(
            Matrix::from_rows(vec![vec![]]),
            Err(MatrixError::EmptyMatrix)
        );
        assert_eq!(
            Matrix::from_rows(vec![vec![1.0, 2.0], vec![3.0]]),
            Err(MatrixError::JaggedRows {
                row: 1,
                expected: 2,
                actual: 1,
            })
        );

        let id = Matrix::identity(3).unwrap();
        assert_eq!(id.shape(), (3, 3));
        assert_eq!(id.get(0, 0), Ok(1.0));
        assert_eq!(id.get(0, 1), Ok(0.0));
        assert_eq!(id.get(2, 2), Ok(1.0));
        assert_eq!(
            id.get(3, 0),
            Err(MatrixError::IndexOutOfBounds {
                row: 3,
                col: 0,
                rows: 3,
                cols: 3,
            })
        );
    }

    #[test]
    fn get_set_and_negative_zero_normalization() {
        let mut m = Matrix::zeros(2, 2).unwrap();
        m.set(0, 1, -0.0).unwrap();
        assert!(m.get(0, 1).unwrap().is_sign_positive());
        assert_eq!(
            m.set(0, 0, f64::NEG_INFINITY),
            Err(MatrixError::NonFiniteValue { row: 0, col: 0 })
        );
        assert_eq!(
            m.set(2, 0, 1.0),
            Err(MatrixError::IndexOutOfBounds {
                row: 2,
                col: 0,
                rows: 2,
                cols: 2,
            })
        );
    }

    #[test]
    fn add_sub_and_mismatch() {
        let a = Matrix::from_rows(vec![vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
        let b = Matrix::from_rows(vec![vec![5.0, 6.0], vec![7.0, 8.0]]).unwrap();

        let sum = (&a + &b).unwrap();
        assert_eq!(
            sum,
            Matrix::from_rows(vec![vec![6.0, 8.0], vec![10.0, 12.0]]).unwrap()
        );

        let diff = (&a - &a).unwrap();
        assert_eq!(diff, Matrix::zeros(2, 2).unwrap());
        assert!(diff.as_slice().iter().all(|v| v.is_sign_positive()));

        let c = Matrix::from_rows(vec![vec![1.0, 2.0, 3.0]]).unwrap();
        assert_eq!(
            a.add(&c),
            Err(MatrixError::DimensionMismatch {
                op: "addition",
                left: (2, 2),
                right: (1, 3),
            })
        );
        assert_eq!(
            a.sub(&c),
            Err(MatrixError::DimensionMismatch {
                op: "subtraction",
                left: (2, 2),
                right: (1, 3),
            })
        );
    }

    #[test]
    fn multiplication_identity_and_non_commutativity() {
        let a = Matrix::from_rows(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
        let b = Matrix::from_rows(vec![vec![7.0, 8.0], vec![9.0, 10.0], vec![11.0, 12.0]]).unwrap();

        let prod = (&a * &b).unwrap();
        assert_eq!(
            prod,
            Matrix::from_rows(vec![vec![58.0, 64.0], vec![139.0, 154.0]]).unwrap()
        );

        let id3 = Matrix::identity(3).unwrap();
        assert_eq!((&a * &id3).unwrap(), a);

        let s1 = Matrix::from_rows(vec![vec![1.0, 2.0], vec![0.0, 1.0]]).unwrap();
        let s2 = Matrix::from_rows(vec![vec![2.0, 0.0], vec![3.0, 1.0]]).unwrap();
        assert_ne!((&s1 * &s2).unwrap(), (&s2 * &s1).unwrap());

        assert_eq!(
            b.mul(&b),
            Err(MatrixError::DimensionMismatch {
                op: "multiplication",
                left: (3, 2),
                right: (3, 2),
            })
        );
    }

    #[test]
    fn scale_transpose_and_approx_eq() {
        let a = Matrix::from_rows(vec![vec![1.0, -2.0, 3.0], vec![0.0, 5.0, -6.0]]).unwrap();
        let scaled = a.scale(-1.0).unwrap();
        assert_eq!(
            scaled,
            Matrix::from_rows(vec![vec![-1.0, 2.0, -3.0], vec![0.0, -5.0, 6.0]]).unwrap()
        );
        assert!(scaled.get(1, 0).unwrap().is_sign_positive());
        assert_eq!(
            a.scale(f64::NAN),
            Err(MatrixError::NonFiniteValue { row: 0, col: 0 })
        );

        let t = a.transpose();
        assert_eq!(
            t,
            Matrix::from_rows(vec![vec![1.0, 0.0], vec![-2.0, 5.0], vec![3.0, -6.0]]).unwrap()
        );
        assert_eq!(t.transpose(), a);

        let f1 = Matrix::from_rows(vec![vec![0.1 + 0.2]]).unwrap();
        let f2 = Matrix::from_rows(vec![vec![0.3]]).unwrap();
        assert!(f1.approx_eq(&f2, 1e-12));
    }

    #[test]
    fn parsing_formats_and_errors() {
        let m1: Matrix = "1 2; 3 4".parse().unwrap();
        let m2 = Matrix::parse("[1, 2; 3, 4]").unwrap();
        let m3 = Matrix::parse("1 2\n3 4\n").unwrap();
        assert_eq!(m1, m2);
        assert_eq!(m2, m3);

        let neg_zero = Matrix::parse("-0 1").unwrap();
        assert!(neg_zero.get(0, 0).unwrap().is_sign_positive());

        assert_eq!(Matrix::parse("   ; \n [] "), Err(MatrixError::EmptyMatrix));
        assert_eq!(
            Matrix::parse("1 2; 3 x"),
            Err(MatrixError::ParseError {
                row: 1,
                col: 1,
                token: "x".to_string(),
            })
        );
        assert_eq!(
            Matrix::parse("1 NaN"),
            Err(MatrixError::NonFiniteValue { row: 0, col: 1 })
        );
    }

    #[test]
    fn display_formatting_and_alignment() {
        let single = Matrix::from_rows(vec![vec![1.0, -2.5, 0.1 + 0.2]]).unwrap();
        assert_eq!(single.to_string(), "[ 1  -2.5  0.3 ]");

        let multi = Matrix::from_rows(vec![
            vec![1.0, 200.0, 3.0],
            vec![40.0, 5.0, -0.0],
            vec![7.0, 8.25, 90.0],
        ])
        .unwrap();
        let expected = "\
┌  1   200   3 ┐
│ 40     5   0 │
└  7  8.25  90 ┘";
        assert_eq!(multi.to_string(), expected);

        let tiny = Matrix::from_rows(vec![vec![-1e-12]]).unwrap();
        assert_eq!(tiny.to_string(), "[ -1.0000e-12 ]");
    }
}
