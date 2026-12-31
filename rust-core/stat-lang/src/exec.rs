//! Execution of parsed programs over an in-memory numeric table.
//!
//! Missing values are `NaN`. Statistics skip missing values and, for
//! regression and correlation, use complete cases. The semantics of each
//! dialect (missing-value comparisons, name normalisation, the constant
//! term, the EViews sample) are documented in
//! `docs/literature/script-run.md`.

use std::collections::HashMap;

use crate::expr::{AggKind, BinOp, Expr, FnKind};
use crate::parse::{AssignMode, Dialect, LangError, Program, Stmt};

/// An in-memory table of numeric columns.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    names: Vec<String>,
    cols: Vec<Vec<f64>>,
}

impl Table {
    /// Builds a table from named columns of equal length.
    ///
    /// # Errors
    /// Returns a [`LangError`] for a duplicate name or ragged columns.
    pub fn from_columns(columns: Vec<(String, Vec<f64>)>) -> Result<Table, LangError> {
        let n = columns.first().map_or(0, |(_, c)| c.len());
        let mut names: Vec<String> = Vec::new();
        let mut cols: Vec<Vec<f64>> = Vec::new();
        for (name, col) in columns {
            if names.contains(&name) {
                return Err(LangError::new(
                    1,
                    format!("Kolom `{name}` ganda."),
                    format!("Duplicate column `{name}`."),
                ));
            }
            if col.len() != n {
                return Err(LangError::new(
                    1,
                    "Panjang kolom tidak sama.".to_string(),
                    "Columns have different lengths.".to_string(),
                ));
            }
            names.push(name);
            cols.push(col);
        }
        Ok(Table { names, cols })
    }

    /// The variable names in order.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// The number of columns.
    #[must_use]
    pub fn n_columns(&self) -> usize {
        self.names.len()
    }

    /// The number of rows.
    #[must_use]
    pub fn n_rows(&self) -> usize {
        self.cols.first().map_or(0, Vec::len)
    }

    /// The values of a column by exact name.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<&[f64]> {
        self.col_index(name).map(|idx| self.cols[idx].as_slice())
    }

    fn col_index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }
}

/// One row of a `summarize`/`DESCRIPTIVES` output; `NaN` where undefined.
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryRow {
    /// The variable.
    pub variable: String,
    /// The number of non-missing values.
    pub n: usize,
    /// The mean of the non-missing values.
    pub mean: f64,
    /// The sample standard deviation.
    pub sd: f64,
    /// The smallest value.
    pub min: f64,
    /// The largest value.
    pub max: f64,
}

/// The output of a regression command; the constant, when present, is first.
#[derive(Debug, Clone, PartialEq)]
pub struct RegressionOut {
    /// The dependent variable.
    pub dependent: String,
    /// The regressors, without the constant.
    pub regressors: Vec<String>,
    /// Whether a constant is included.
    pub constant: bool,
    /// Estimates, constant first when present.
    pub estimate: Vec<f64>,
    /// Classical standard errors.
    pub se: Vec<f64>,
    /// Estimate divided by its standard error.
    pub t: Vec<f64>,
    /// Residual degrees of freedom.
    pub df: f64,
    /// Complete observations used.
    pub n: usize,
}

/// The output of a two-sample t-test; group 1 is the larger group value.
#[derive(Debug, Clone, PartialEq)]
pub struct TTestOut {
    /// The measured variable.
    pub variable: String,
    /// The grouping variable.
    pub by: String,
    /// The smaller group value.
    pub level0: f64,
    /// The larger group value.
    pub level1: f64,
    /// Observations in the smaller group.
    pub n0: usize,
    /// Observations in the larger group.
    pub n1: usize,
    /// Mean in the smaller group.
    pub mean0: f64,
    /// Mean in the larger group.
    pub mean1: f64,
    /// `mean1 - mean0`.
    pub difference: f64,
    /// Pooled standard error of the difference.
    pub se: f64,
    /// `difference / se`.
    pub t: f64,
    /// `n0 + n1 - 2`.
    pub df: f64,
}

/// The output of a `correlate` command.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrelationOut {
    /// The variables, in matrix order.
    pub vars: Vec<String>,
    /// Pairwise Pearson correlations; `NaN` where undefined.
    pub values: Vec<Vec<f64>>,
    /// Pairwise complete observation counts.
    pub counts: Vec<Vec<usize>>,
}

/// The statistical output of one executed command.
#[derive(Debug, Clone, PartialEq)]
pub enum CommandOutput {
    /// A `summarize` command.
    Summary(Vec<SummaryRow>),
    /// A regression command.
    Regression(RegressionOut),
    /// A t-test command.
    TTest(TTestOut),
    /// A `correlate` command.
    Correlation(CorrelationOut),
}

/// The result of executing a program.
#[derive(Debug, Clone, PartialEq)]
pub struct ExecOutcome {
    /// One entry per executed statistical command, in order.
    pub outputs: Vec<CommandOutput>,
    /// The scalars defined by the program, in definition order.
    pub scalars: Vec<(String, f64)>,
}

/// Runs `program` over `table`, which is modified in place.
///
/// `should_cancel` is consulted before every statement.
///
/// # Errors
/// Returns a [`LangError`] at the offending statement.
pub fn execute(
    table: &mut Table,
    program: &Program,
    dialect: Dialect,
    should_cancel: &dyn Fn() -> bool,
) -> Result<ExecOutcome, LangError> {
    let mut ex = Executor {
        table,
        scalars: Vec::new(),
        sample: None,
        dialect,
    };
    let mut outputs = Vec::new();
    for ls in &program.stmts {
        if should_cancel() {
            return Err(LangError::new(
                ls.line,
                "Pelaksanaan dibatalkan.".to_string(),
                "Execution was cancelled.".to_string(),
            ));
        }
        if !ex.exec_stmt(&ls.stmt, ls.line, &mut outputs)? {
            break;
        }
    }
    Ok(ExecOutcome {
        outputs,
        scalars: ex.scalars,
    })
}

struct Executor<'a> {
    table: &'a mut Table,
    scalars: Vec<(String, f64)>,
    sample: Option<(usize, Option<usize>)>,
    dialect: Dialect,
}

fn truthy(v: f64) -> bool {
    !v.is_nan() && v != 0.0
}

fn sanitise(v: f64) -> f64 {
    if v.is_finite() || v.is_nan() {
        v
    } else {
        f64::NAN
    }
}

fn compare(op: BinOp, a: f64, b: f64, dialect: Dialect) -> bool {
    match dialect {
        Dialect::Stata => {
            // In Stata a missing value is greater than every number.
            let top = |v: f64| if v.is_nan() { f64::INFINITY } else { v };
            let (x, y) = (top(a), top(b));
            match op {
                BinOp::Eq => x == y,
                BinOp::Ne => x != y,
                BinOp::Lt => x < y,
                BinOp::Le => x <= y,
                BinOp::Gt => x > y,
                BinOp::Ge => x >= y,
                _ => false,
            }
        }
        _ => {
            if a.is_nan() || b.is_nan() {
                return false;
            }
            match op {
                BinOp::Eq => a == b,
                BinOp::Ne => a != b,
                BinOp::Lt => a < b,
                BinOp::Le => a <= b,
                BinOp::Gt => a > b,
                BinOp::Ge => a >= b,
                _ => false,
            }
        }
    }
}

fn apply_call(kind: FnKind, args: &[f64], dialect: Dialect) -> f64 {
    match kind {
        FnKind::Abs => args[0].abs(),
        FnKind::Sqrt => args[0].sqrt(),
        FnKind::Log => libm::log(args[0]),
        FnKind::Log10 => libm::log10(args[0]),
        FnKind::Exp => libm::exp(args[0]),
        FnKind::Min | FnKind::Max => {
            if dialect != Dialect::Spss && args.iter().any(|v| v.is_nan()) {
                return f64::NAN;
            }
            let present = args.iter().copied().filter(|v| !v.is_nan());
            let fold = if kind == FnKind::Min {
                f64::min
            } else {
                f64::max
            };
            present.reduce(fold).unwrap_or(f64::NAN)
        }
    }
}

fn apply_bin(op: BinOp, a: f64, b: f64, dialect: Dialect) -> f64 {
    match op {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div => {
            if b == 0.0 {
                f64::NAN
            } else {
                a / b
            }
        }
        BinOp::Pow => libm::pow(a, b),
        BinOp::And => {
            if truthy(a) && truthy(b) {
                1.0
            } else {
                0.0
            }
        }
        BinOp::Or => {
            if truthy(a) || truthy(b) {
                1.0
            } else {
                0.0
            }
        }
        BinOp::Eq
        | BinOp::Ne
        | BinOp::Lt
        | BinOp::Le
        | BinOp::Gt
        | BinOp::Ge => {
            if compare(op, a, b, dialect) {
                1.0
            } else {
                0.0
            }
        }
    }
}

/// Mean and sample standard deviation; `NaN` where undefined.
fn mean_sd(values: &[f64]) -> (f64, f64) {
    let n = values.len();
    if n == 0 {
        return (f64::NAN, f64::NAN);
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    if n < 2 {
        return (mean, f64::NAN);
    }
    let var = values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1) as f64;
    (mean, var.sqrt())
}

fn pearson(pairs: &[(f64, f64)]) -> f64 {
    if pairs.len() < 2 {
        return f64::NAN;
    }
    let xs: Vec<f64> = pairs.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = pairs.iter().map(|p| p.1).collect();
    let (mx, sdx) = mean_sd(&xs);
    let (my, sdy) = mean_sd(&ys);
    if !(sdx > 0.0) || !(sdy > 0.0) {
        return f64::NAN;
    }
    let cov = pairs
        .iter()
        .map(|p| (p.0 - mx) * (p.1 - my))
        .sum::<f64>()
        / (pairs.len() - 1) as f64;
    let r = cov / (sdx * sdy);
    if r.is_nan() {
        r
    } else {
        r.clamp(-1.0, 1.0)
    }
}

/// Inverts a square matrix by Gauss-Jordan elimination with partial pivoting.
fn invert(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = matrix.len();
    let mut a: Vec<Vec<f64>> = matrix
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r = row.clone();
            r.extend((0..n).map(|j| if i == j { 1.0 } else { 0.0 }));
            r
        })
        .collect();
    for col in 0..n {
        let (pivot, best) = a
            .iter()
            .enumerate()
            .skip(col)
            .map(|(r, row)| (r, row[col].abs()))
            .fold((col, a[col][col].abs()), |(bi, bv), (r, v)| {
                if v > bv {
                    (r, v)
                } else {
                    (bi, bv)
                }
            });
        if best < 1e-12 {
            return None;
        }
        if pivot != col {
            a.swap(col, pivot);
        }
        let d = a[col][col];
        for v in &mut a[col] {
            *v /= d;
        }
        for r in 0..n {
            if r == col {
                continue;
            }
            let f = a[r][col];
            if f != 0.0 {
                let prow = a[col].clone();
                for (cell, p) in a[r].iter_mut().zip(&prow) {
                    *cell -= f * p;
                }
            }
        }
    }
    Some(a.iter().map(|row| row[n..].to_vec()).collect())
}

impl Executor<'_> {
    fn scalar_get(&self, name: &str) -> Option<f64> {
        self.scalars
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    fn scalar_set(&mut self, name: &str, value: f64) {
        if let Some(slot) = self.scalars.iter_mut().find(|(n, _)| n == name) {
            slot.1 = value;
        } else {
            self.scalars.push((name.to_string(), value));
        }
    }

    fn in_sample(&self, row: usize) -> bool {
        match self.sample {
            None => true,
            Some((start, end)) => row >= start && end.is_none_or(|e| row <= e),
        }
    }

    fn sample_mask(&self) -> Vec<bool> {
        (0..self.table.n_rows()).map(|r| self.in_sample(r)).collect()
    }

    fn unknown_var<T>(&self, line: usize, name: &str) -> Result<T, LangError> {
        Err(LangError::new(
            line,
            format!(
                "Variabel `{name}` tidak ada. Variabel yang tersedia: {}.",
                self.table.names.join(", ")
            ),
            format!(
                "The variable `{name}` does not exist. Available variables: {}.",
                self.table.names.join(", ")
            ),
        ))
    }

    fn resolve(&self, name: &str, line: usize) -> Result<usize, LangError> {
        match self.table.col_index(name) {
            Some(idx) => Ok(idx),
            None => self.unknown_var(line, name),
        }
    }

    fn resolve_pattern(&self, pattern: &str, line: usize) -> Result<Vec<usize>, LangError> {
        if let Some(stem) = pattern.strip_suffix('*') {
            let found: Vec<usize> = self
                .table
                .names
                .iter()
                .enumerate()
                .filter(|(_, n)| n.starts_with(stem))
                .map(|(i, _)| i)
                .collect();
            if found.is_empty() {
                return self.unknown_var(line, pattern);
            }
            Ok(found)
        } else {
            Ok(vec![self.resolve(pattern, line)?])
        }
    }

    fn resolve_varlist(
        &self,
        patterns: &[String],
        line: usize,
    ) -> Result<Vec<usize>, LangError> {
        let mut out: Vec<usize> = Vec::new();
        for pattern in patterns {
            for idx in self.resolve_pattern(pattern, line)? {
                if !out.contains(&idx) {
                    out.push(idx);
                }
            }
        }
        Ok(out)
    }

    /// Every variable of a row expression must be a column or a scalar.
    fn check_expr(&self, expr: &Expr, line: usize) -> Result<(), LangError> {
        match expr {
            Expr::Num(_) => Ok(()),
            Expr::Var(name) => {
                if self.table.col_index(name).is_some() || self.scalar_get(name).is_some() {
                    Ok(())
                } else {
                    self.unknown_var(line, name)
                }
            }
            Expr::Agg(_, name) => {
                self.resolve(name, line)?;
                Ok(())
            }
            Expr::Neg(inner) | Expr::Not(inner) => self.check_expr(inner, line),
            Expr::Bin(_, left, right) => {
                self.check_expr(left, line)?;
                self.check_expr(right, line)
            }
            Expr::Call(_, args) => {
                for arg in args {
                    self.check_expr(arg, line)?;
                }
                Ok(())
            }
        }
    }

    fn agg_value(&self, kind: AggKind, var: &str) -> f64 {
        let Some(idx) = self.table.col_index(var) else {
            return f64::NAN;
        };
        let values: Vec<f64> = self.table.cols[idx]
            .iter()
            .enumerate()
            .filter(|(r, _)| self.in_sample(*r))
            .map(|(_, v)| *v)
            .filter(|v| !v.is_nan())
            .collect();
        match kind {
            AggKind::Mean => {
                if values.is_empty() {
                    f64::NAN
                } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            }
            AggKind::Sum => values.iter().sum(),
            AggKind::Sd => mean_sd(&values).1,
            AggKind::Var => {
                let sd = mean_sd(&values).1;
                sd * sd
            }
            AggKind::Min => values.iter().copied().reduce(f64::min).unwrap_or(f64::NAN),
            AggKind::Max => values.iter().copied().reduce(f64::max).unwrap_or(f64::NAN),
        }
    }

    fn eval(
        &mut self,
        expr: &Expr,
        row: usize,
        memo: &mut HashMap<(AggKind, String), f64>,
    ) -> f64 {
        match expr {
            Expr::Num(v) => *v,
            Expr::Var(name) => match self.table.col_index(name) {
                Some(idx) => self.table.cols[idx][row],
                None => self.scalar_get(name).unwrap_or(f64::NAN),
            },
            Expr::Agg(kind, name) => *memo
                .entry((*kind, name.clone()))
                .or_insert_with(|| self.agg_value(*kind, name)),
            Expr::Neg(inner) => -self.eval(inner, row, memo),
            Expr::Not(inner) => {
                if truthy(self.eval(inner, row, memo)) {
                    0.0
                } else {
                    1.0
                }
            }
            Expr::Bin(op, left, right) => {
                let a = self.eval(left, row, memo);
                let b = self.eval(right, row, memo);
                apply_bin(*op, a, b, self.dialect)
            }
            Expr::Call(kind, args) => {
                let vals: Vec<f64> = args.iter().map(|a| self.eval(a, row, memo)).collect();
                apply_call(*kind, &vals, self.dialect)
            }
        }
    }

    fn eval_scalar(&mut self, expr: &Expr, line: usize) -> Result<f64, LangError> {
        match expr {
            Expr::Num(v) => Ok(*v),
            Expr::Var(name) => match self.scalar_get(name) {
                Some(v) => Ok(v),
                None => Err(LangError::new(
                    line,
                    format!("`{name}` bukan skalar."),
                    format!("`{name}` is not a scalar."),
                )),
            },
            Expr::Agg(kind, name) => match self.table.col_index(name) {
                Some(_) => Ok(self.agg_value(*kind, name)),
                None => self.unknown_var(line, name),
            },
            Expr::Neg(inner) => Ok(-self.eval_scalar(inner, line)?),
            Expr::Not(inner) => {
                if truthy(self.eval_scalar(inner, line)?) {
                    Ok(0.0)
                } else {
                    Ok(1.0)
                }
            }
            Expr::Bin(op, left, right) => {
                let a = self.eval_scalar(left, line)?;
                let b = self.eval_scalar(right, line)?;
                Ok(apply_bin(*op, a, b, self.dialect))
            }
            Expr::Call(kind, args) => {
                let mut vals = Vec::with_capacity(args.len());
                for arg in args {
                    vals.push(self.eval_scalar(arg, line)?);
                }
                Ok(apply_call(*kind, &vals, self.dialect))
            }
        }
    }

    /// Rows inside the sample whose condition (when given) holds.
    fn active_mask(
        &mut self,
        cond: Option<&Expr>,
        line: usize,
    ) -> Result<Vec<bool>, LangError> {
        let mut mask = self.sample_mask();
        if let Some(cond) = cond {
            self.check_expr(cond, line)?;
            let mut memo = HashMap::new();
            for r in 0..mask.len() {
                if mask[r] && !truthy(self.eval(cond, r, &mut memo)) {
                    mask[r] = false;
                }
            }
        }
        Ok(mask)
    }

    fn exec_stmt(
        &mut self,
        stmt: &Stmt,
        line: usize,
        outputs: &mut Vec<CommandOutput>,
    ) -> Result<bool, LangError> {
        match stmt {
            Stmt::Noop => Ok(true),
            Stmt::Stop => Ok(false),
            Stmt::Assign {
                var,
                expr,
                cond,
                mode,
            } => {
                self.exec_assign(var, expr, cond.as_ref(), *mode, line)?;
                Ok(true)
            }
            Stmt::ScalarAssign { name, expr } => {
                let value = sanitise(self.eval_scalar(expr, line)?);
                self.scalar_set(name, value);
                Ok(true)
            }
            Stmt::DropVars { vars } => {
                let mut idxs = self.resolve_varlist(vars, line)?;
                idxs.sort_unstable_by(|a, b| b.cmp(a));
                for idx in idxs {
                    self.table.names.remove(idx);
                    self.table.cols.remove(idx);
                }
                Ok(true)
            }
            Stmt::KeepVars { vars } => {
                let idxs = self.resolve_varlist(vars, line)?;
                self.table.names = idxs.iter().map(|i| self.table.names[*i].clone()).collect();
                self.table.cols = idxs.iter().map(|i| self.table.cols[*i].clone()).collect();
                Ok(true)
            }
            Stmt::KeepIf { cond } => {
                let mask = self.active_mask(Some(cond), line)?;
                self.retain_rows(&mask);
                Ok(true)
            }
            Stmt::DropIf { cond } => {
                let mask = self.active_mask(Some(cond), line)?;
                let keep: Vec<bool> = mask.iter().map(|m| !m).collect();
                self.retain_rows(&keep);
                Ok(true)
            }
            Stmt::Sort { vars } => {
                let idxs = self.resolve_varlist(vars, line)?;
                self.sort_rows(&idxs);
                Ok(true)
            }
            Stmt::Sample { start, end } => {
                let n = self.table.n_rows();
                let s = (*start - 1).min(n);
                let e = end.map(|e| (e - 1).min(n.saturating_sub(1)));
                self.sample = Some((s, e));
                Ok(true)
            }
            Stmt::Summarize { vars, cond } => {
                let rows = self.exec_summarize(vars, cond.as_ref(), line)?;
                outputs.push(CommandOutput::Summary(rows));
                Ok(true)
            }
            Stmt::Regress {
                y,
                xs,
                constant,
                cond,
            } => {
                let out = self.exec_regress(y, xs, *constant, cond.as_ref(), line)?;
                outputs.push(CommandOutput::Regression(out));
                Ok(true)
            }
            Stmt::TTest { y, by, cond } => {
                let out = self.exec_ttest(y, by, cond.as_ref(), line)?;
                outputs.push(CommandOutput::TTest(out));
                Ok(true)
            }
            Stmt::Correlate { vars, cond } => {
                let out = self.exec_correlate(vars, cond.as_ref(), line)?;
                outputs.push(CommandOutput::Correlation(out));
                Ok(true)
            }
        }
    }

    fn retain_rows(&mut self, keep: &[bool]) {
        for col in &mut self.table.cols {
            let mut new_col = Vec::with_capacity(col.len());
            for (value, keep_row) in col.iter().zip(keep) {
                if *keep_row {
                    new_col.push(*value);
                }
            }
            *col = new_col;
        }
    }

    fn sort_rows(&mut self, keys: &[usize]) {
        let n = self.table.n_rows();
        let mut order: Vec<usize> = (0..n).collect();
        let top = |v: f64| if v.is_nan() { f64::INFINITY } else { v };
        let cols = &self.table.cols;
        order.sort_by(|a, b| {
            for idx in keys {
                let ord = top(cols[*idx][*a]).partial_cmp(&top(cols[*idx][*b])).unwrap_or(std::cmp::Ordering::Equal);
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            std::cmp::Ordering::Equal
        });
        for col in &mut self.table.cols {
            let old = col.clone();
            for (slot, row) in col.iter_mut().zip(&order) {
                *slot = old[*row];
            }
        }
    }

    fn exec_assign(
        &mut self,
        var: &str,
        expr: &Expr,
        cond: Option<&Expr>,
        mode: AssignMode,
        line: usize,
    ) -> Result<(), LangError> {
        self.check_expr(expr, line)?;
        let existing = self.table.col_index(var);
        match (mode, existing) {
            (AssignMode::CreateOnly, Some(_)) => {
                return Err(LangError::new(
                    line,
                    format!("Variabel `{var}` sudah ada."),
                    format!("The variable `{var}` already exists."),
                ));
            }
            (AssignMode::MustExist, None) => {
                return self.unknown_var(line, var);
            }
            _ => {}
        }
        let mask = self.active_mask(cond, line)?;
        let in_sample = self.sample_mask();
        let mut memo = HashMap::new();
        let mut values = Vec::with_capacity(mask.len());
        for row in 0..mask.len() {
            let old = existing.map_or(f64::NAN, |idx| self.table.cols[idx][row]);
            let value = if mask[row] {
                sanitise(self.eval(expr, row, &mut memo))
            } else if self.dialect == Dialect::Eviews && self.sample.is_some() && !in_sample[row] {
                // A series assignment in EViews writes missing values
                // outside the sample.
                f64::NAN
            } else {
                old
            };
            values.push(value);
        }
        match existing {
            Some(idx) => self.table.cols[idx] = values,
            None => {
                self.table.names.push(var.to_string());
                self.table.cols.push(values);
            }
        }
        Ok(())
    }

    fn exec_summarize(
        &mut self,
        vars: &[String],
        cond: Option<&Expr>,
        line: usize,
    ) -> Result<Vec<SummaryRow>, LangError> {
        let idxs = if vars.is_empty() {
            (0..self.table.n_columns()).collect()
        } else {
            self.resolve_varlist(vars, line)?
        };
        let mask = self.active_mask(cond, line)?;
        let mut rows = Vec::new();
        for idx in idxs {
            let values: Vec<f64> = self.table.cols[idx]
                .iter()
                .zip(&mask)
                .filter(|(_, keep)| **keep)
                .map(|(v, _)| *v)
                .filter(|v| !v.is_nan())
                .collect();
            let (mean, sd) = mean_sd(&values);
            rows.push(SummaryRow {
                variable: self.table.names[idx].clone(),
                n: values.len(),
                mean,
                sd,
                min: values.iter().copied().reduce(f64::min).unwrap_or(f64::NAN),
                max: values.iter().copied().reduce(f64::max).unwrap_or(f64::NAN),
            });
        }
        Ok(rows)
    }

    fn exec_regress(
        &mut self,
        y: &str,
        xs: &[String],
        constant: bool,
        cond: Option<&Expr>,
        line: usize,
    ) -> Result<RegressionOut, LangError> {
        let y_idx = self.resolve(y, line)?;
        let mut x_idxs = Vec::with_capacity(xs.len());
        for x in xs {
            x_idxs.push(self.resolve(x, line)?);
        }
        let mask = self.active_mask(cond, line)?;
        let width = xs.len() + usize::from(constant);
        let mut design: Vec<Vec<f64>> = Vec::new();
        let mut yvals: Vec<f64> = Vec::new();
        for r in 0..mask.len() {
            if !mask[r] {
                continue;
            }
            let yv = self.table.cols[y_idx][r];
            if yv.is_nan() {
                continue;
            }
            let mut row = Vec::with_capacity(width);
            if constant {
                row.push(1.0);
            }
            let mut complete = true;
            for idx in &x_idxs {
                let v = self.table.cols[*idx][r];
                if v.is_nan() {
                    complete = false;
                    break;
                }
                row.push(v);
            }
            if complete {
                design.push(row);
                yvals.push(yv);
            }
        }
        let n = design.len();
        if n <= width {
            return Err(LangError::new(
                line,
                format!("Regresi membutuhkan lebih dari {width} observasi lengkap; ada {n}."),
                format!("The regression needs more than {width} complete observations; there are {n}."),
            ));
        }
        let mut xtx = vec![vec![0.0; width]; width];
        let mut xty = vec![0.0; width];
        for (row, yv) in design.iter().zip(&yvals) {
            for (i, xi) in row.iter().enumerate() {
                xty[i] += xi * yv;
                for (j, xj) in row.iter().enumerate() {
                    xtx[i][j] += xi * xj;
                }
            }
        }
        let Some(inv) = invert(&xtx) else {
            return Err(LangError::new(
                line,
                "Matriks desain singular; regresor mungkin kolinear.".to_string(),
                "The design matrix is singular; the regressors may be collinear.".to_string(),
            ));
        };
        let beta: Vec<f64> = inv
            .iter()
            .map(|row| row.iter().zip(&xty).map(|(a, b)| a * b).sum())
            .collect();
        let rss: f64 = design
            .iter()
            .zip(&yvals)
            .map(|(row, yv)| {
                let fitted: f64 = row.iter().zip(&beta).map(|(a, b)| a * b).sum();
                (yv - fitted) * (yv - fitted)
            })
            .sum();
        let df = (n - width) as f64;
        let sigma2 = rss / df;
        let mut se = Vec::with_capacity(width);
        let mut t = Vec::with_capacity(width);
        for i in 0..width {
            let var_i = sigma2 * inv[i][i];
            let sei = if var_i >= 0.0 && var_i.is_finite() {
                var_i.sqrt()
            } else {
                f64::NAN
            };
            se.push(sei);
            t.push(if sei > 0.0 {
                beta[i] / sei
            } else if sei == 0.0 {
                if beta[i] == 0.0 {
                    f64::NAN
                } else {
                    f64::INFINITY.copysign(beta[i])
                }
            } else {
                f64::NAN
            });
        }
        Ok(RegressionOut {
            dependent: y.to_string(),
            regressors: xs.to_vec(),
            constant,
            estimate: beta,
            se,
            t,
            df,
            n,
        })
    }

    fn exec_ttest(
        &mut self,
        y: &str,
        by: &str,
        cond: Option<&Expr>,
        line: usize,
    ) -> Result<TTestOut, LangError> {
        let y_idx = self.resolve(y, line)?;
        let by_idx = self.resolve(by, line)?;
        let mask = self.active_mask(cond, line)?;
        let mut pairs: Vec<(f64, f64)> = Vec::new();
        for r in 0..mask.len() {
            if !mask[r] {
                continue;
            }
            let (yv, gv) = (self.table.cols[y_idx][r], self.table.cols[by_idx][r]);
            if !yv.is_nan() && !gv.is_nan() {
                pairs.push((gv, yv));
            }
        }
        let mut levels: Vec<f64> = Vec::new();
        for (gv, _) in &pairs {
            if !levels.contains(gv) {
                levels.push(*gv);
            }
        }
        levels.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if levels.len() != 2 {
            return Err(LangError::new(
                line,
                format!(
                    "Uji-t membutuhkan tepat dua kelompok pada `{by}`; ada {}.",
                    levels.len()
                ),
                format!(
                    "The t-test needs exactly two groups in `{by}`; there are {}.",
                    levels.len()
                ),
            ));
        }
        let group = |level: f64| -> Vec<f64> {
            pairs
                .iter()
                .filter(|(gv, _)| *gv == level)
                .map(|(_, yv)| *yv)
                .collect()
        };
        let g0 = group(levels[0]);
        let g1 = group(levels[1]);
        let (mean0, sd0) = mean_sd(&g0);
        let (mean1, sd1) = mean_sd(&g1);
        let n0 = g0.len();
        let n1 = g1.len();
        let df = (n0 + n1 - 2) as f64;
        let difference = mean1 - mean0;
        let (se, t) = if n0 >= 2 && n1 >= 2 && sd0.is_finite() && sd1.is_finite() {
            let sp2 = ((n0 - 1) as f64 * sd0 * sd0 + (n1 - 1) as f64 * sd1 * sd1) / df;
            let se = (sp2 * (1.0 / n0 as f64 + 1.0 / n1 as f64)).sqrt();
            let t = if se > 0.0 {
                difference / se
            } else if se == 0.0 {
                if difference == 0.0 {
                    f64::NAN
                } else {
                    f64::INFINITY.copysign(difference)
                }
            } else {
                f64::NAN
            };
            (se, t)
        } else {
            (f64::NAN, f64::NAN)
        };
        Ok(TTestOut {
            variable: y.to_string(),
            by: by.to_string(),
            level0: levels[0],
            level1: levels[1],
            n0,
            n1,
            mean0,
            mean1,
            difference,
            se,
            t,
            df,
        })
    }

    fn exec_correlate(
        &mut self,
        vars: &[String],
        cond: Option<&Expr>,
        line: usize,
    ) -> Result<CorrelationOut, LangError> {
        let idxs = self.resolve_varlist(vars, line)?;
        let mask = self.active_mask(cond, line)?;
        let k = idxs.len();
        let mut values = vec![vec![f64::NAN; k]; k];
        let mut counts = vec![vec![0usize; k]; k];
        for i in 0..k {
            for j in 0..k {
                let mut pairs: Vec<(f64, f64)> = Vec::new();
                for r in 0..mask.len() {
                    if !mask[r] {
                        continue;
                    }
                    let (a, b) = (self.table.cols[idxs[i]][r], self.table.cols[idxs[j]][r]);
                    if !a.is_nan() && !b.is_nan() {
                        pairs.push((a, b));
                    }
                }
                counts[i][j] = pairs.len();
                values[i][j] = pearson(&pairs);
            }
        }
        Ok(CorrelationOut {
            vars: idxs.iter().map(|i| self.table.names[*i].clone()).collect(),
            values,
            counts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_program;

    fn run(source: &str, dialect: Dialect, cols: Vec<(String, Vec<f64>)>) -> (Table, ExecOutcome) {
        let mut table = Table::from_columns(cols).expect("table");
        let program = parse_program(source, dialect).expect("parses");
        let out = execute(&mut table, &program, dialect, &|| false).expect("runs");
        (table, out)
    }

    #[test]
    fn stata_missing_is_greater_than_any_number() {
        let (table, _) = run(
            "generate g = (x > 5)\n",
            Dialect::Stata,
            vec![("x".into(), vec![f64::NAN, 9.0, 1.0])],
        );
        assert_eq!(table.column("g"), Some([1.0, 1.0, 0.0].as_slice()));
    }

    #[test]
    fn spss_missing_comparison_is_false() {
        let (table, _) = run(
            "COMPUTE G = (X GT 5).",
            Dialect::Spss,
            vec![("x".into(), vec![f64::NAN, 9.0, 1.0])],
        );
        assert_eq!(table.column("g"), Some([0.0, 1.0, 0.0].as_slice()));
    }

    #[test]
    fn division_by_zero_is_missing() {
        let (table, _) = run(
            "generate d = x/0\n",
            Dialect::Stata,
            vec![("x".into(), vec![1.0, 2.0])],
        );
        assert!(table.column("d").expect("column").iter().all(|v| v.is_nan()));
    }

    #[test]
    fn generate_existing_variable_fails_in_stata() {
        let mut table = Table::from_columns(vec![("x".into(), vec![1.0])]).expect("table");
        let program = parse_program("generate x = 2\n", Dialect::Stata).expect("parses");
        assert!(execute(&mut table, &program, Dialect::Stata, &|| false).is_err());
    }

    #[test]
    fn regression_recovers_the_line() {
        let (_, out) = run(
            "regress y x\n",
            Dialect::Stata,
            vec![
                ("y".into(), vec![3.0, 5.0, 7.0, 9.0, 11.0]),
                ("x".into(), vec![1.0, 2.0, 3.0, 4.0, 5.0]),
            ],
        );
        let CommandOutput::Regression(reg) = &out.outputs[0] else {
            panic!("expected a regression output");
        };
        assert!((reg.estimate[0] - 1.0).abs() < 1e-9);
        assert!((reg.estimate[1] - 2.0).abs() < 1e-9);
    }

    #[test]
    fn eviews_sample_writes_missing_outside() {
        let (table, out) = run(
            "smpl 2 3\nseries q = x + 1\nscalar mq = @mean(q)\n",
            Dialect::Eviews,
            vec![("x".into(), vec![10.0, 20.0, 30.0, 40.0])],
        );
        let q = table.column("q").expect("column q");
        assert!(q[0].is_nan() && q[3].is_nan());
        assert_eq!(out.scalars, [("mq".to_string(), 26.0)]);
    }
}
