//! The expression language shared by the three script dialects.
//!
//! Missing values are `NaN` everywhere. Arithmetic propagates `NaN`, a
//! division by zero yields a missing value, and a comparison with a missing
//! operand is false — except in the Stata dialect, where a missing value is
//! greater than every number (the Stata ordering), as documented in
//! `docs/literature/script-run.md`.

/// A binary operator of an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `a + b`
    Add,
    /// `a - b`
    Sub,
    /// `a * b`
    Mul,
    /// `a / b` (missing when `b` is zero)
    Div,
    /// `a ^ b`
    Pow,
    /// `a == b` (Stata), `a = b` (SPSS, EViews), `a EQ b` (SPSS)
    Eq,
    /// `a != b`, `a <> b`, `a NE b`
    Ne,
    /// `a < b`, `a LT b`
    Lt,
    /// `a <= b`, `a LE b`
    Le,
    /// `a > b`, `a GT b`
    Gt,
    /// `a >= b`, `a GE b`
    Ge,
    /// `a & b`, `a AND b`
    And,
    /// `a | b`, `a OR b`
    Or,
}

/// An elementwise function applied to expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FnKind {
    /// `abs(x)`
    Abs,
    /// `sqrt(x)`
    Sqrt,
    /// `log(x)` or `ln(x)`: the natural logarithm
    Log,
    /// `log10(x)` (Stata), `LG10(x)` (SPSS)
    Log10,
    /// `exp(x)`
    Exp,
    /// `min(a, b, ...)`: the smallest argument
    Min,
    /// `max(a, b, ...)`: the largest argument
    Max,
}

/// An aggregate over a whole variable (the EViews `@mean(x)` family),
/// evaluated over the current sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AggKind {
    /// `@mean(x)`
    Mean,
    /// `@sum(x)`
    Sum,
    /// `@sd(x)`: the sample standard deviation
    Sd,
    /// `@var(x)`: the sample variance
    Var,
    /// `@min(x)`
    Min,
    /// `@max(x)`
    Max,
}

/// One expression of a script.
#[derive(Debug, Clone)]
pub enum Expr {
    /// A numeric literal; the missing value is `NaN`.
    Num(f64),
    /// A variable of the table, or a scalar (in EViews scripts).
    Var(String),
    /// `-x`
    Neg(Box<Expr>),
    /// `!x` or `NOT x`
    Not(Box<Expr>),
    /// `a op b`
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// An elementwise function of one or more arguments.
    Call(FnKind, Vec<Expr>),
    /// An aggregate over the named variable.
    Agg(AggKind, String),
}

impl Expr {
    /// Collects the distinct variable names that occur in this expression.
    #[must_use]
    pub fn variables(&self) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        self.collect(&mut found);
        found
    }

    fn collect(&self, found: &mut Vec<String>) {
        match self {
            Self::Num(_) => {}
            Self::Var(name) | Self::Agg(_, name) => {
                if !found.contains(name) {
                    found.push(name.clone());
                }
            }
            Self::Neg(inner) | Self::Not(inner) => inner.collect(found),
            Self::Bin(_, left, right) => {
                left.collect(found);
                right.collect(found);
            }
            Self::Call(_, args) => {
                for arg in args {
                    arg.collect(found);
                }
            }
        }
    }
}
