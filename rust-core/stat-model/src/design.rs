use std::collections::{HashMap, HashSet};
use std::ops::Range;

use stat_linalg::Matrix;

use crate::basis::{
    BSplines, OrthogonalPolynomials, Sorted, default_knots, increasing, restricted_cubic,
};
use crate::contrast::Contrast;
use crate::design_error::DesignError;
use crate::formula::{Factor, Formula};

/// Entries of the largest matrix that is built; 4 GB.
const MAX_ENTRIES: usize = 1 << 29;
/// Every categorical factor of a term doubles the number of its parts.
const MAX_FACTORS: usize = 16;

#[derive(Debug, Clone, Copy)]
enum Values<'a> {
    Numeric(&'a [f64]),
    Categories {
        codes: &'a [Option<usize>],
        levels: &'a [String],
    },
}

/// Variables that a formula may refer to.
#[derive(Debug, Clone, Default)]
pub struct Data<'a> {
    variables: HashMap<String, Values<'a>>,
    rows: Option<usize>,
}

impl<'a> Data<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Missing values are `NaN`.
    pub fn numeric(self, name: &str, values: &'a [f64]) -> Result<Self, DesignError> {
        self.insert(name, values.len(), Values::Numeric(values))
    }

    /// For every row the position in `levels`; `None` is missing.
    pub fn categories(
        self,
        name: &str,
        codes: &'a [Option<usize>],
        levels: &'a [String],
    ) -> Result<Self, DesignError> {
        if codes.iter().flatten().any(|&code| code >= levels.len()) {
            return Err(DesignError::Shape("a category code has no name"));
        }
        if levels.iter().collect::<HashSet<_>>().len() < levels.len() {
            return Err(DesignError::Shape("two categories have the same name"));
        }
        self.insert(name, codes.len(), Values::Categories { codes, levels })
    }

    fn insert(mut self, name: &str, rows: usize, values: Values<'a>) -> Result<Self, DesignError> {
        if *self.rows.get_or_insert(rows) != rows {
            return Err(DesignError::Shape("the variables have different lengths"));
        }
        self.variables.insert(name.to_string(), values);
        Ok(self)
    }

    fn get(&self, name: &str) -> Result<Values<'a>, DesignError> {
        let values = self.variables.get(name).copied();
        values.ok_or_else(|| DesignError::UnknownVariable(name.to_string()))
    }

    fn is_missing(&self, name: &str, row: usize) -> Result<bool, DesignError> {
        Ok(match self.get(name)? {
            Values::Numeric(values) => values[row].is_nan(),
            Values::Categories { codes, .. } => codes[row].is_none(),
        })
    }
}

/// How weights count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeightKind {
    /// Each row stands for this many equal rows, also for the knots of splines.
    Frequency,
    /// The weights matter only for the model.
    Importance,
}

/// Settings for a [`Design`].
#[derive(Debug, Clone)]
pub struct DesignBuilder<'a> {
    formula: &'a Formula,
    data: &'a Data<'a>,
    weights: Option<(&'a [f64], WeightKind)>,
    contrast: Contrast,
    contrasts: HashMap<String, Contrast>,
    knots: HashMap<String, Vec<f64>>,
}

impl<'a> DesignBuilder<'a> {
    pub fn new(formula: &'a Formula, data: &'a Data<'a>) -> Self {
        Self {
            formula,
            data,
            weights: None,
            contrast: Contrast::Treatment { reference: None },
            contrasts: HashMap::new(),
            knots: HashMap::new(),
        }
    }

    /// Rows with a missing weight or a weight of zero or less are left out.
    pub fn weights(mut self, weights: &'a [f64], kind: WeightKind) -> Self {
        self.weights = Some((weights, kind));
        self
    }

    /// Coding of all variables without their own one.
    pub fn default_contrast(mut self, contrast: Contrast) -> Self {
        self.contrast = contrast;
        self
    }

    pub fn contrast(mut self, variable: &str, contrast: Contrast) -> Self {
        self.contrasts.insert(variable.to_string(), contrast);
        self
    }

    /// Positions of the knots of the restricted cubic splines of a variable.
    pub fn knots(mut self, variable: &str, knots: Vec<f64>) -> Self {
        self.knots.insert(variable.to_string(), knots);
        self
    }

    pub fn build(&self) -> Result<Design, DesignError> {
        let n = self.data.rows.unwrap_or(0);
        if self.weights.is_some_and(|(weights, _)| weights.len() != n) {
            return Err(DesignError::Shape("there is not one weight per row"));
        }
        let mut names: Vec<&str> = self
            .formula
            .factors()
            .iter()
            .map(Factor::variable)
            .collect();
        names.extend(self.formula.response());
        let mut rows = Vec::with_capacity(n);
        let (mut missing, mut without_weight) = (0, 0);
        for row in 0..n {
            let mut complete = true;
            for name in &names {
                complete &= !self.data.is_missing(name, row)?;
            }
            let weight = self.weights.map_or(1.0, |(weights, _)| weights[row]);
            if !complete || weight.is_nan() {
                missing += 1;
            } else if weight <= 0.0 {
                without_weight += 1;
            } else if weight.is_infinite() {
                return Err(DesignError::NotFinite {
                    variable: "weight".to_string(),
                    row,
                });
            } else {
                rows.push(row);
            }
        }
        if rows.is_empty() {
            return Err(DesignError::NoRows);
        }
        let weights: Option<Vec<f64>> = self
            .weights
            .map(|(weights, _)| rows.iter().map(|&row| weights[row]).collect());

        let mut unused = Vec::new();
        let mut encoders = Vec::new();
        for factor in self.formula.factors() {
            encoders.push(self.encoder(factor, &rows, weights.as_deref(), &mut unused)?);
        }
        let parts = parts(self.formula, &encoders)?;
        let mut design = Design {
            matrix: Matrix::zeros(0, 0),
            response: None,
            weights,
            columns: Vec::new(),
            terms: Vec::new(),
            missing,
            without_weight,
            unused,
            formula: self.formula.clone(),
            encoders,
            parts,
            rows,
        };
        design.name_columns();
        let columns = design.columns.len();
        if columns.saturating_mul(design.rows.len()) > MAX_ENTRIES {
            return Err(DesignError::TooLarge { columns });
        }
        design.matrix = design.evaluate(self.data, &design.rows)?;
        design.count_cells(self.data)?;
        if let Some(name) = self.formula.response()
            && let Values::Numeric(values) = self.data.get(name)?
        {
            design.response = Some(finite(name, values, &design.rows)?);
        }
        Ok(design)
    }

    fn encoder(
        &self,
        factor: &Factor,
        rows: &[usize],
        weights: Option<&[f64]>,
        unused: &mut Vec<(String, String)>,
    ) -> Result<Encoder, DesignError> {
        let name = factor.variable();
        let values = self.data.get(name)?;
        let numbers = || match values {
            Values::Numeric(values) => finite(name, values, rows),
            Values::Categories { .. } => Err(DesignError::NotNumeric(name.to_string())),
        };
        let frequencies = weights.filter(|_| {
            self.weights
                .is_some_and(|(_, kind)| kind == WeightKind::Frequency)
        });
        let invalid = |message: &'static str| DesignError::InvalidBasis {
            variable: name.to_string(),
            message,
        };
        Ok(match factor {
            Factor::Variable(_) if matches!(values, Values::Numeric(_)) => {
                numbers()?;
                Encoder::Numeric
            }
            Factor::Variable(_) | Factor::Categories(_) => {
                let levels = match values {
                    Values::Numeric(_) => {
                        let mut numbers = numbers()?;
                        numbers.sort_by(f64::total_cmp);
                        let mut levels: Vec<String> = numbers.into_iter().map(level).collect();
                        levels.dedup();
                        levels
                    }
                    Values::Categories { codes, levels } => {
                        let used: HashSet<usize> =
                            rows.iter().filter_map(|&row| codes[row]).collect();
                        let is_new = !self.formula.factors().iter().any(|other| {
                            other.variable() == name
                                && other != factor
                                && matches!(other, Factor::Variable(_))
                        });
                        let mut kept = Vec::new();
                        for (code, level) in levels.iter().enumerate() {
                            if used.contains(&code) {
                                kept.push(level.clone());
                            } else if is_new {
                                unused.push((name.to_string(), level.clone()));
                            }
                        }
                        kept
                    }
                };
                if levels.len() < 2 {
                    return Err(DesignError::OneCategory(name.to_string()));
                }
                let contrast = self.contrasts.get(name).unwrap_or(&self.contrast);
                if let Contrast::Treatment {
                    reference: Some(reference),
                } = contrast
                    && !levels.contains(reference)
                {
                    return Err(DesignError::UnknownCategory {
                        variable: name.to_string(),
                        category: reference.clone(),
                    });
                }
                if levels.len() * levels.len() > MAX_ENTRIES {
                    return Err(DesignError::TooLarge {
                        columns: levels.len(),
                    });
                }
                let (contrast, labels) = (contrast.matrix(&levels))
                    .ok_or_else(|| DesignError::InvalidContrast(name.to_string()))?;
                Encoder::Categories {
                    levels,
                    contrast,
                    labels,
                }
            }
            Factor::Polynomial { degree, .. } => {
                if *degree == 0 {
                    return Err(invalid("the degree of a polynomial is at least 1"));
                }
                let basis = OrthogonalPolynomials::new(&numbers()?, weights, *degree);
                Encoder::Polynomial(basis.ok_or_else(|| {
                    invalid("a polynomial needs more different values than its degree")
                })?)
            }
            Factor::RestrictedCubic { knots, .. } => {
                let sorted = Sorted::new(&numbers()?, frequencies);
                Encoder::RestrictedCubic(match self.knots.get(name) {
                    Some(own) if own.len() == *knots && *knots >= 3 && increasing(own) => {
                        own.clone()
                    }
                    Some(_) => {
                        return Err(invalid(
                            "the knots have to increase, and there are at least 3 as in the formula",
                        ));
                    }
                    None => default_knots(&sorted, *knots).map_err(invalid)?,
                })
            }
            Factor::BSpline { columns, .. } => {
                let sorted = Sorted::new(&numbers()?, frequencies);
                Encoder::BSpline(BSplines::new(&sorted, *columns).map_err(invalid)?)
            }
        })
    }
}

/// Name of a number as a category; both zeros are the same.
fn level(value: f64) -> String {
    (value + 0.0).to_string()
}

fn finite(name: &str, values: &[f64], rows: &[usize]) -> Result<Vec<f64>, DesignError> {
    match rows.iter().find(|&&row| values[row].is_infinite()) {
        Some(&row) => Err(DesignError::NotFinite {
            variable: name.to_string(),
            row,
        }),
        None => Ok(rows.iter().map(|&row| values[row]).collect()),
    }
}

/// Everything that is needed to code a factor, also for new data.
#[derive(Debug, Clone)]
enum Encoder {
    Numeric,
    Categories {
        levels: Vec<String>,
        contrast: Matrix,
        labels: Vec<String>,
    },
    Polynomial(OrthogonalPolynomials),
    RestrictedCubic(Vec<f64>),
    BSpline(BSplines),
}

/// Factors of a product of columns. The flag stands for one column per level instead of contrasts.
type Part = Vec<(usize, bool)>;

/// Codes every term so that it adds only what earlier terms do not contain.
fn parts(formula: &Formula, encoders: &[Encoder]) -> Result<Vec<Vec<Part>>, DesignError> {
    let is_category = |f: usize| matches!(encoders[f], Encoder::Categories { .. });
    // The pieces that earlier terms used, for every set of numeric factors.
    let mut used: HashMap<Vec<usize>, HashSet<Vec<usize>>> = HashMap::new();
    if formula.intercept() {
        used.entry(Vec::new()).or_default().insert(Vec::new());
    }
    let mut result = Vec::new();
    for term in formula.terms() {
        let (categories, numeric): (Vec<usize>, Vec<usize>) =
            term.iter().partition(|&&f| is_category(f));
        if categories.len() > MAX_FACTORS {
            return Err(DesignError::TooLarge {
                columns: 1 << categories.len().min(62),
            });
        }
        let mut key = numeric.clone();
        key.sort_unstable();
        let used = used.entry(key).or_default();
        let mut pieces: Vec<Part> = Vec::new();
        for subset in 0..1_usize << categories.len() {
            let piece: Vec<usize> = (categories.iter().enumerate())
                .filter(|(bit, _)| subset >> bit & 1 == 1)
                .map(|(_, &f)| f)
                .collect();
            let mut key = piece.clone();
            key.sort_unstable();
            if used.insert(key) {
                pieces.push(piece.into_iter().map(|f| (f, false)).collect());
            }
        }
        while let Some((short, long, factor)) = join(&pieces) {
            for entry in &mut pieces[long] {
                entry.1 |= entry.0 == factor;
            }
            pieces.remove(short);
        }
        for piece in &mut pieces {
            piece.extend(numeric.iter().map(|&f| (f, true)));
            piece.sort_by_key(|entry| term.iter().position(|f| *f == entry.0));
        }
        result.push(pieces);
    }
    Ok(result)
}

/// Two pieces that differ in one contrast-coded factor: `P + P:f- = P:f`.
fn join(pieces: &[Part]) -> Option<(usize, usize, usize)> {
    for (i, short) in pieces.iter().enumerate() {
        for (j, long) in pieces.iter().enumerate().skip(i + 1) {
            if long.len() == short.len() + 1 && short.iter().all(|entry| long.contains(entry)) {
                let extra = long.iter().find(|entry| !short.contains(entry));
                if let Some(&(factor, false)) = extra {
                    return Some((i, j, factor));
                }
            }
        }
    }
    None
}

/// A column of a design matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignColumn {
    /// Such as `group[T.b]:x`; `Intercept` for the constant.
    pub name: String,
    /// Position of the term in the formula; `None` for the constant.
    pub term: Option<usize>,
}

/// What a term contributes to a design matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignTerm {
    pub name: String,
    pub columns: Range<usize>,
    /// Combinations of its categories without any observation.
    pub empty_cells: usize,
}

/// Design matrix of a formula.
///
/// ```
/// use stat_model::{Data, DesignBuilder, Formula};
///
/// let formula = Formula::parse("y ~ group + x").unwrap();
/// let levels = ["a".to_string(), "b".to_string()];
/// let data = Data::new()
///     .numeric("y", &[1.0, 2.0, 3.0, 4.0]).unwrap()
///     .numeric("x", &[0.5, f64::NAN, 1.5, 2.5]).unwrap()
///     .categories("group", &[Some(0), Some(0), Some(1), Some(1)], &levels).unwrap();
/// let design = DesignBuilder::new(&formula, &data).build().unwrap();
/// let names: Vec<&str> = design.columns().iter().map(|c| c.name.as_str()).collect();
/// assert_eq!(names, ["Intercept", "group[T.b]", "x"]);
/// assert_eq!(design.rows(), [0, 2, 3]);
/// assert_eq!(design.matrix().column(1), [0.0, 1.0, 1.0]);
/// ```
#[derive(Debug, Clone)]
pub struct Design {
    matrix: Matrix,
    response: Option<Vec<f64>>,
    weights: Option<Vec<f64>>,
    columns: Vec<DesignColumn>,
    terms: Vec<DesignTerm>,
    rows: Vec<usize>,
    missing: usize,
    without_weight: usize,
    unused: Vec<(String, String)>,
    formula: Formula,
    encoders: Vec<Encoder>,
    parts: Vec<Vec<Part>>,
}

impl Design {
    pub fn matrix(&self) -> &Matrix {
        &self.matrix
    }

    /// The response in the used rows, if the formula has one and it is numeric.
    pub fn response(&self) -> Option<&[f64]> {
        self.response.as_deref()
    }

    /// The weights of the used rows.
    pub fn weights(&self) -> Option<&[f64]> {
        self.weights.as_deref()
    }

    pub fn columns(&self) -> &[DesignColumn] {
        &self.columns
    }

    /// The terms in the order of [`Formula::terms`], without the constant.
    pub fn terms(&self) -> &[DesignTerm] {
        &self.terms
    }

    /// Positions of the used rows in the data.
    pub fn rows(&self) -> &[usize] {
        &self.rows
    }

    /// Rows that were left out because a value or the weight is missing.
    pub fn missing(&self) -> usize {
        self.missing
    }

    /// Complete rows that were left out because their weight is not positive.
    pub fn without_weight(&self) -> usize {
        self.without_weight
    }

    /// Categories, with their variables, that do not occur in the used rows.
    pub fn unused_categories(&self) -> &[(String, String)] {
        &self.unused
    }

    /// Categories of a factor of the formula in the order of their coding.
    pub fn categories(&self, factor: usize) -> Option<&[String]> {
        match self.encoders.get(factor)? {
            Encoder::Categories { levels, .. } => Some(levels),
            _ => None,
        }
    }

    /// Knots of a restricted cubic spline.
    pub fn knots(&self, factor: usize) -> Option<&[f64]> {
        match self.encoders.get(factor)? {
            Encoder::RestrictedCubic(knots) => Some(knots),
            _ => None,
        }
    }

    /// Whether `other` has all factors of `term` and more, as `a:b` contains `a`.
    pub fn is_contained(&self, term: usize, other: usize) -> bool {
        let terms = self.formula.terms();
        term != other && terms[term].iter().all(|f| terms[other].contains(f))
    }

    /// The same columns for other data, such as new observations. Rows with missing values become
    /// `NaN`. The response is not needed.
    pub fn matrix_for(&self, data: &Data) -> Result<Matrix, DesignError> {
        let rows: Vec<usize> = (0..data.rows.unwrap_or(0)).collect();
        if rows.len().saturating_mul(self.columns.len()) > MAX_ENTRIES {
            return Err(DesignError::TooLarge {
                columns: self.columns.len(),
            });
        }
        self.evaluate(data, &rows)
    }

    /// Names of the columns of one factor.
    fn labels(&self, factor: usize, full: bool) -> Vec<String> {
        let name = self.formula.factors()[factor].to_string();
        let numbered = |count: usize| (1..=count).map(|j| format!("{name}[{j}]")).collect();
        match &self.encoders[factor] {
            Encoder::Numeric => vec![name],
            Encoder::Categories { levels, labels, .. } => {
                let labels = if full { levels } else { labels };
                labels
                    .iter()
                    .map(|label| format!("{name}[{label}]"))
                    .collect()
            }
            Encoder::Polynomial(basis) => numbered(basis.degree()),
            Encoder::RestrictedCubic(knots) => numbered(knots.len() - 1),
            Encoder::BSpline(basis) => numbered(basis.columns()),
        }
    }

    fn name_columns(&mut self) {
        if self.formula.intercept() {
            self.columns.push(DesignColumn {
                name: "Intercept".to_string(),
                term: None,
            });
        }
        for term in 0..self.parts.len() {
            let start = self.columns.len();
            for part in &self.parts[term] {
                let labels: Vec<Vec<String>> = part
                    .iter()
                    .map(|&(factor, full)| self.labels(factor, full))
                    .collect();
                let count = labels
                    .iter()
                    .fold(1, |n: usize, l| n.saturating_mul(l.len()));
                if count > MAX_ENTRIES {
                    // Refused by the caller.
                    self.columns.resize(
                        MAX_ENTRIES + 1,
                        DesignColumn {
                            name: String::new(),
                            term: None,
                        },
                    );
                    return;
                }
                for column in 0..count {
                    let sizes = labels.iter().map(Vec::len);
                    let names: Vec<&str> = (labels.iter().zip(digits(column, sizes)))
                        .map(|(labels, digit)| labels[digit].as_str())
                        .collect();
                    self.columns.push(DesignColumn {
                        name: names.join(":"),
                        term: Some(term),
                    });
                }
            }
            self.terms.push(DesignTerm {
                name: self.formula.term_name(term),
                columns: start..self.columns.len(),
                empty_cells: 0,
            });
        }
    }

    fn evaluate(&self, data: &Data, rows: &[usize]) -> Result<Matrix, DesignError> {
        let mut blocks: HashMap<(usize, bool), Matrix> = HashMap::new();
        for &(factor, full) in self.parts.iter().flatten().flatten() {
            if let std::collections::hash_map::Entry::Vacant(e) = blocks.entry((factor, full)) {
                e.insert(self.block(factor, full, data, rows)?);
            }
        }
        let mut matrix = Matrix::zeros(rows.len(), self.columns.len());
        let mut next = 0;
        if self.formula.intercept() {
            matrix.column_mut(0).fill(1.0);
            next = 1;
        }
        for part in self.parts.iter().flatten() {
            let blocks: Vec<&Matrix> = part.iter().map(|key| &blocks[key]).collect();
            let count: usize = blocks.iter().map(|b| b.columns()).product();
            for column in 0..count {
                let target = matrix.column_mut(next);
                target.fill(1.0);
                let sizes = blocks.iter().map(|b| b.columns());
                for (block, digit) in blocks.iter().zip(digits(column, sizes)) {
                    for (value, factor) in target.iter_mut().zip(block.column(digit)) {
                        *value *= factor;
                    }
                }
                next += 1;
            }
        }
        // A missing value makes the whole row unusable, also where another factor is zero.
        for (i, &row) in rows.iter().enumerate() {
            for factor in self.formula.factors() {
                if data.is_missing(factor.variable(), row)? {
                    for j in 0..self.columns.len() {
                        matrix[(i, j)] = f64::NAN;
                    }
                }
            }
        }
        Ok(matrix)
    }

    /// The columns of one factor.
    fn block(
        &self,
        factor: usize,
        full: bool,
        data: &Data,
        rows: &[usize],
    ) -> Result<Matrix, DesignError> {
        let expression = &self.formula.factors()[factor];
        let name = expression.variable();
        if let Encoder::Categories {
            levels, contrast, ..
        } = &self.encoders[factor]
        {
            let codes = codes(name, data, rows, levels)?;
            let columns = levels.len() - usize::from(!full);
            return Ok(Matrix::from_fn(rows.len(), columns, |i, j| {
                match codes[i] {
                    Some(code) if full => f64::from(u8::from(code == j)),
                    Some(code) => contrast[(code, j)],
                    None => f64::NAN,
                }
            }));
        }
        let Values::Numeric(values) = data.get(name)? else {
            return Err(DesignError::NotNumeric(name.to_string()));
        };
        let values = finite(name, values, rows)?;
        let columns = self.labels(factor, full).len();
        let mut result = Matrix::from_fn(rows.len(), columns, |_, _| f64::NAN);
        for (i, &x) in values.iter().enumerate() {
            if x.is_nan() {
                continue;
            }
            let row = match &self.encoders[factor] {
                Encoder::Polynomial(basis) => basis.evaluate(x),
                Encoder::RestrictedCubic(knots) => restricted_cubic(x, knots),
                Encoder::BSpline(basis) => {
                    basis.evaluate(x).ok_or_else(|| DesignError::OutsideRange {
                        variable: name.to_string(),
                        row: rows[i],
                    })?
                }
                Encoder::Numeric | Encoder::Categories { .. } => vec![x],
            };
            for (j, value) in row.into_iter().enumerate() {
                result[(i, j)] = value;
            }
        }
        Ok(result)
    }

    fn count_cells(&mut self, data: &Data) -> Result<(), DesignError> {
        let mut all = Vec::new();
        for (factor, encoder) in self.formula.factors().iter().zip(&self.encoders) {
            all.push(match encoder {
                Encoder::Categories { levels, .. } => {
                    let codes = codes(factor.variable(), data, &self.rows, levels)?;
                    Some((codes, levels.len()))
                }
                _ => None,
            });
        }
        for (term, factors) in self.terms.iter_mut().zip(self.formula.terms()) {
            let factors: Vec<_> = factors.iter().filter_map(|&f| all[f].as_ref()).collect();
            let cells: usize = factors.iter().map(|(_, levels)| levels).product();
            let seen: HashSet<usize> = (0..self.rows.len())
                .map(|i| {
                    (factors.iter()).fold(0, |cell, (codes, levels)| {
                        cell * levels + codes[i].unwrap_or(0)
                    })
                })
                .collect();
            term.empty_cells = cells - seen.len();
        }
        Ok(())
    }
}

/// Positions of the categories among the levels of the design.
fn codes(
    name: &str,
    data: &Data,
    rows: &[usize],
    levels: &[String],
) -> Result<Vec<Option<usize>>, DesignError> {
    let positions: HashMap<&str, usize> = levels
        .iter()
        .enumerate()
        .map(|(i, level)| (level.as_str(), i))
        .collect();
    let find = |category: &str| {
        positions
            .get(category)
            .copied()
            .ok_or_else(|| DesignError::UnknownCategory {
                variable: name.to_string(),
                category: category.to_string(),
            })
    };
    let values = data.get(name)?;
    rows.iter()
        .map(|&row| match values {
            Values::Numeric(values) if values[row].is_nan() => Ok(None),
            Values::Numeric(values) => find(&level(values[row])).map(Some),
            Values::Categories { codes, levels } => {
                codes[row].map(|code| find(&levels[code])).transpose()
            }
        })
        .collect()
}

/// Position in each of several lists for the `index`-th combination; the first one runs fastest.
fn digits(index: usize, sizes: impl Iterator<Item = usize>) -> impl Iterator<Item = usize> {
    sizes.scan(index, |rest, size| {
        let digit = *rest % size;
        *rest /= size;
        Some(digit)
    })
}
