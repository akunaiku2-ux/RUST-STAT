//! Linear models with one or two crossed factors, covariates and one or more responses.
//!
//! The cases are reduced to a triangle by QR in blocks, so the memory does not depend on their
//! number. Every sum of squares is the squared length of a projection of the responses, never the
//! difference of two larger sums. Factors use contrasts that sum to zero, which Type III needs.

use std::ops::Range;

use stat_linalg::{ColumnSpace, LinalgError, Matrix, Svd, triangle};
use stat_math::distribution::{Continuous, StudentT};
use stat_math::summation::{dot, sum};

use super::variation::{Test, mean, rounding};

/// Rows that are reduced at a time.
const BLOCK: usize = 4096;

/// A factor: the level of each case, and the number of levels. Every level occurs.
#[derive(Debug, Clone, PartialEq)]
pub struct Factor {
    pub codes: Vec<usize>,
    pub levels: usize,
}

/// Complete cases with positive weights.
#[derive(Debug, Clone, PartialEq)]
pub struct Cases {
    /// One or two.
    pub factors: Vec<Factor>,
    pub covariates: Vec<Vec<f64>>,
    /// One or more.
    pub responses: Vec<Vec<f64>>,
    /// Frequencies.
    pub weights: Option<Vec<f64>>,
}

/// What the model contains besides the factors and covariates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Design {
    pub interaction: bool,
    /// The covariate whose slope may differ between the groups.
    pub slopes: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Covariate(usize),
    Factor(usize),
    Interaction,
    /// The differences between the slopes of [`Design::slopes`].
    Slopes,
}

/// Which other effects an effect is adjusted for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Squares {
    /// Those before it: covariates, first factor, second factor, interaction.
    Sequential,
    /// All that do not contain it.
    Hierarchical,
    /// All others.
    Partial,
}

/// Why these cases do not determine the model.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// This factor has fewer than two levels.
    Levels(usize),
    /// A combination of the factors has no cases, so there is no interaction to test.
    EmptyCell,
    /// There are not more cases than parameters.
    TooFewCases,
    /// A covariate depends on the factors or on the other covariates, or the combinations of the
    /// factors are not connected.
    Dependent,
    Numerical(LinalgError),
}

impl From<LinalgError> for Refusal {
    fn from(error: LinalgError) -> Self {
        Self::Numerical(error)
    }
}

/// A fitted model.
#[derive(Debug, Clone)]
pub struct Model {
    levels: Vec<usize>,
    design: Design,
    terms: Vec<(Source, Range<usize>)>,
    /// The mean of each covariate and response; the model describes the differences from it.
    covariate_means: Vec<f64>,
    response_means: Vec<f64>,
    n: f64,
    df: f64,
    x: Matrix,
    y: Matrix,
    residuals: Matrix,
    space: ColumnSpace,
    coefficients: Matrix,
    /// Residual sum of squares; zero when only rounding is left.
    errors: Vec<f64>,
    /// Rounding of the residuals in units of their own size.
    noise: f64,
}

/// One entry of the columns of a factor, whose contrasts sum to zero.
fn code(level: usize, levels: usize, column: usize) -> f64 {
    if level + 1 == levels {
        -1.0
    } else {
        f64::from(u8::from(level == column))
    }
}

fn factor_columns(level: usize, levels: usize) -> Vec<f64> {
    (0..levels - 1).map(|j| code(level, levels, j)).collect()
}

/// The columns of all combinations: first factor, second factor and, if wanted, their products.
fn group_columns(cell: &[usize], levels: &[usize], interaction: bool) -> Vec<f64> {
    let parts: Vec<Vec<f64>> = cell
        .iter()
        .zip(levels)
        .map(|(&level, &levels)| factor_columns(level, levels))
        .collect();
    let mut row = parts.concat();
    if let ([a, b], true) = (parts.as_slice(), interaction) {
        row.extend(a.iter().flat_map(|x| b.iter().map(move |y| x * y)));
    }
    row
}

/// The centred values, and how much of their size the mean takes.
fn centred(values: &[f64], weights: Option<&[f64]>) -> (f64, Vec<f64>, f64) {
    let centre = mean(values, weights);
    let off: Vec<f64> = values.iter().map(|x| x - centre).collect();
    let largest = |values: &[f64]| values.iter().fold(0.0_f64, |most, x| most.max(x.abs()));
    let (size, spread) = (largest(values), largest(&off));
    if spread <= 16.0 * f64::EPSILON * size {
        return (centre, vec![0.0; values.len()], 1.0);
    }
    (centre, off, size / spread)
}

fn select(matrix: &Matrix, columns: &[usize]) -> Matrix {
    Matrix::from_fn(matrix.rows(), columns.len(), |i, j| matrix[(i, columns[j])])
}

/// Removes the part of each column that lies in the space of `basis`. The second pass removes what
/// rounding left.
fn remove(basis: &Matrix, columns: &Matrix) -> Matrix {
    let mut rest = columns.clone();
    for j in 0..rest.columns() {
        for _ in 0..2 {
            for i in 0..basis.columns() {
                let part = dot(basis.column(i), rest.column(j));
                for (value, direction) in rest.column_mut(j).iter_mut().zip(basis.column(i)) {
                    *value -= part * direction;
                }
            }
        }
    }
    rest
}

/// `a^T b`.
fn products(a: &Matrix, b: &Matrix) -> Matrix {
    Matrix::from_fn(a.columns(), b.columns(), |i, j| {
        dot(a.column(i), b.column(j))
    })
}

/// An allowance for rounding in the form that the rank decision takes.
fn allowance(n: usize, ratio: f64) -> usize {
    (16.0 * n as f64 * ratio).min(1e12) as usize
}

impl Model {
    /// Fits the model. `check` is called regularly and stops the calculation with its error.
    pub fn new<E>(
        cases: &Cases,
        design: Design,
        mut check: impl FnMut() -> Result<(), E>,
    ) -> Result<Result<Self, Refusal>, E> {
        let levels: Vec<usize> = cases.factors.iter().map(|factor| factor.levels).collect();
        if let Some(factor) = levels.iter().position(|&levels| levels < 2) {
            return Ok(Err(Refusal::Levels(factor)));
        }
        let interaction = design.interaction && levels.len() == 2;
        let design = Design {
            interaction,
            ..design
        };
        let rows = cases.responses.first().map_or(0, Vec::len);
        let cell = |row: usize| -> Vec<usize> {
            let factors = cases.factors.iter();
            factors.map(|factor| factor.codes[row]).collect()
        };
        if interaction {
            let mut found = vec![false; levels.iter().product()];
            for row in 0..rows {
                let cell = cell(row);
                found[cell[0] * levels[1] + cell[1]] = true;
            }
            if found.contains(&false) {
                return Ok(Err(Refusal::EmptyCell));
            }
        }

        let mut terms = Vec::new();
        let mut end = 1;
        let mut add = |source: Source, columns: usize| {
            terms.push((source, end..end + columns));
            end += columns;
        };
        (0..cases.covariates.len()).for_each(|index| add(Source::Covariate(index), 1));
        (0..levels.len()).for_each(|index| add(Source::Factor(index), levels[index] - 1));
        if interaction {
            add(Source::Interaction, (levels[0] - 1) * (levels[1] - 1));
        }
        let groups = end - 1 - cases.covariates.len();
        if design.slopes.is_some() {
            terms.push((Source::Slopes, end..end + groups));
            end += groups;
        }
        let parameters = end;
        let weights = cases.weights.as_deref();
        let n = weights.map_or(rows as f64, sum);
        let df = n - parameters as f64;
        if df <= 0.0 || rows < parameters {
            return Ok(Err(Refusal::TooFewCases));
        }

        let centre = |columns: &[Vec<f64>]| -> Vec<(f64, Vec<f64>, f64)> {
            let columns = columns.iter();
            columns.map(|values| centred(values, weights)).collect()
        };
        let (z, y) = (centre(&cases.covariates), centre(&cases.responses));
        let responses = y.len();
        let width = parameters + responses;
        let mut reduced = Matrix::zeros(0, width);
        let mut start = 0;
        while start < rows {
            check()?;
            let end = (start + BLOCK).min(rows);
            let above = reduced.rows();
            let mut block = Matrix::zeros(above + end - start, width);
            for j in 0..width {
                block.column_mut(j)[..above].copy_from_slice(reduced.column(j));
            }
            for row in start..end {
                let mut line = vec![1.0];
                line.extend(z.iter().map(|(_, values, _)| values[row]));
                let group = group_columns(&cell(row), &levels, interaction);
                line.extend(&group);
                if let Some(index) = design.slopes {
                    line.extend(group.iter().map(|x| x * z[index].1[row]));
                }
                line.extend(y.iter().map(|(_, values, _)| values[row]));
                let root = weights.map_or(1.0, |weights| weights[row].sqrt());
                for (j, value) in line.into_iter().enumerate() {
                    block[(above + row - start, j)] = root * value;
                }
            }
            let leading: Vec<usize> = (0..width - 1).collect();
            reduced = triangle(
                &select(&block, &leading),
                block.column(width - 1),
                &vec![1.0; width],
            );
            start = end;
        }
        check()?;
        let fitted = || -> Result<Self, Refusal> {
            let x = select(&reduced, &(0..parameters).collect::<Vec<_>>());
            let y_part = select(&reduced, &(parameters..width).collect::<Vec<_>>());
            let ratio = z.iter().fold(1.0_f64, |most, column| most.max(column.2));
            let space = ColumnSpace::with_tolerance(&x, allowance(rows, ratio))?;
            if space.basis.columns() < parameters {
                return Err(Refusal::Dependent);
            }
            let residuals = remove(&space.basis, &y_part);
            let coefficients = space.transform.multiply(&products(&space.basis, &y_part))?;
            let mut noise = 1.0_f64;
            let errors = (0..responses)
                .map(|j| {
                    let rest = residuals.column(j);
                    let error = dot(rest, rest);
                    let largest =
                        |values: &[f64]| values.iter().fold(0.0_f64, |most, x| most.max(x.abs()));
                    let size = largest(&cases.responses[j]);
                    if error <= rounding(n, size) {
                        return 0.0;
                    }
                    noise = noise.max(size / (error / n).sqrt());
                    error
                })
                .collect();
            Ok(Self {
                levels: levels.clone(),
                design,
                terms: terms.clone(),
                covariate_means: z.iter().map(|column| column.0).collect(),
                response_means: y.iter().map(|column| column.0).collect(),
                n,
                df,
                x,
                y: y_part,
                residuals,
                space,
                coefficients,
                errors,
                noise: noise * rows as f64,
            })
        };
        Ok(fitted())
    }

    /// Number of cases, or the sum of the weights.
    pub fn n(&self) -> f64 {
        self.n
    }

    /// Degrees of freedom of the error.
    pub fn df(&self) -> f64 {
        self.df
    }

    pub fn sources(&self) -> impl Iterator<Item = Source> + '_ {
        self.terms.iter().map(|term| term.0)
    }

    pub fn covariate_means(&self) -> &[f64] {
        &self.covariate_means
    }

    /// Residual sum of squares of a response.
    pub fn error(&self, response: usize) -> f64 {
        self.errors[response]
    }

    fn effect(&self, given: &[usize], columns: &[usize]) -> Result<Effect, LinalgError> {
        let given = ColumnSpace::new(&select(&self.x, given))?;
        let rest = remove(&given.basis, &select(&self.x, columns));
        let own = ColumnSpace::new(&rest)?;
        // The responses keep the part that the other effects explain, which is orthogonal to `own`.
        let y = remove(&given.basis, &self.y);
        Ok(Effect {
            df: columns.len() as f64,
            projection: products(&own.basis, &y),
        })
    }

    /// All effects together, compared with one mean.
    pub fn whole(&self) -> Result<Effect, LinalgError> {
        self.effect(&[0], &(1..self.x.columns()).collect::<Vec<_>>())
    }

    /// One effect; `None` if the model does not contain it.
    pub fn term(&self, source: Source, squares: Squares) -> Option<Result<Effect, LinalgError>> {
        let (_, own) = self.terms.iter().find(|term| term.0 == source)?;
        let contains = |other: Source| match (other, source) {
            (Source::Interaction, Source::Factor(_)) => true,
            (Source::Slopes, Source::Covariate(index)) => self.design.slopes == Some(index),
            _ => false,
        };
        let mut given = vec![0];
        for (other, columns) in &self.terms {
            let wanted = *other != source
                && match squares {
                    Squares::Sequential => columns.start < own.start,
                    Squares::Hierarchical => !contains(*other),
                    Squares::Partial => true,
                };
            if wanted {
                given.extend(columns.clone());
            }
        }
        Some(self.effect(&given, &own.clone().collect::<Vec<_>>()))
    }

    /// The F test of an effect on one response; `NaN` when the model leaves no error.
    pub fn test(&self, effect: &Effect, response: usize) -> Test {
        let error = self.errors[response];
        let f = if error > 0.0 {
            (effect.sum_of_squares(response) / effect.df) / (error / self.df)
        } else {
            f64::NAN
        };
        Test::new(f, effect.df, self.df)
    }

    /// The four tests of an effect on all responses together. `None` when the responses, adjusted
    /// for the model, depend on each other or outnumber the degrees of freedom of the error.
    pub fn joint(&self, effect: &Effect) -> Result<Option<Joint>, LinalgError> {
        let responses = self.y.columns();
        if self.df < responses as f64 || self.errors.contains(&0.0) {
            return Ok(None);
        }
        let space = ColumnSpace::with_tolerance(&self.residuals, allowance(1, self.noise))?;
        if space.basis.columns() < responses {
            return Ok(None);
        }
        // With E = R^T R and H = W^T W, the singular values of W R^-1 are the roots of the
        // eigenvalues of E^-1 H, and neither product is ever formed.
        let scaled = effect.projection.multiply(&space.transform)?;
        let roots = if scaled.rows() < scaled.columns() {
            Svd::new(&scaled.transpose())?
        } else {
            Svd::new(&scaled)?
        };
        let values = roots.singular_values.iter().map(|x| x * x).collect();
        Ok(Some(Joint {
            eigenvalues: values,
            responses: responses as f64,
            df: effect.df,
            error_df: self.df,
        }))
    }

    fn combination(&self, row: &[f64], response: usize) -> Estimate {
        let coefficients = self.coefficients.column(response);
        let lengths: Vec<f64> = (0..self.space.transform.columns())
            .map(|j| dot(row, self.space.transform.column(j)))
            .collect();
        let variance = self.errors[response] / self.df * dot(&lengths, &lengths);
        Estimate {
            value: dot(row, coefficients),
            se: variance.sqrt(),
            df: self.df,
        }
    }

    fn adjusted_mean(&self, columns: &Range<usize>, values: &[f64], response: usize) -> Estimate {
        let mut row = vec![0.0; self.x.columns()];
        row[0] = 1.0;
        row[columns.clone()].copy_from_slice(values);
        let mut estimate = self.combination(&row, response);
        estimate.value += self.response_means[response];
        estimate
    }

    fn columns(&self, source: Source) -> Option<&Range<usize>> {
        let mut terms = self.terms.iter();
        terms.find(|term| term.0 == source).map(|term| &term.1)
    }

    /// The mean of one level at the means of the covariates, where every level of the other factor
    /// has the same weight.
    pub fn level_mean(&self, factor: usize, level: usize, response: usize) -> Option<Estimate> {
        // The contrasts of the other factor sum to zero, so their average vanishes.
        let columns = self.columns(Source::Factor(factor))?;
        let values = factor_columns(level, self.levels[factor]);
        Some(self.adjusted_mean(columns, &values, response))
    }

    /// The mean of one combination of both factors at the means of the covariates.
    pub fn cell_mean(&self, cell: [usize; 2], response: usize) -> Option<Estimate> {
        let start = self.columns(Source::Factor(0))?.start;
        self.columns(Source::Factor(1))?;
        let values = group_columns(&cell, &self.levels, self.design.interaction);
        Some(self.adjusted_mean(&(start..start + values.len()), &values, response))
    }

    /// The slope of a covariate.
    pub fn slope(&self, covariate: usize, response: usize) -> Option<Estimate> {
        let column = self.columns(Source::Covariate(covariate))?.start;
        let mut row = vec![0.0; self.x.columns()];
        row[column] = 1.0;
        Some(self.combination(&row, response))
    }
}

/// The projection of the responses on the directions that only one effect explains.
#[derive(Debug, Clone)]
pub struct Effect {
    df: f64,
    projection: Matrix,
}

impl Effect {
    pub fn df(&self) -> f64 {
        self.df
    }

    pub fn sum_of_squares(&self, response: usize) -> f64 {
        let part = self.projection.column(response);
        dot(part, part)
    }
}

/// A combination of coefficients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub value: f64,
    /// Zero when the model leaves no error.
    pub se: f64,
    pub df: f64,
}

impl Estimate {
    /// `NaN` without a standard error.
    pub fn limits(&self, alpha: f64) -> (f64, f64) {
        let reach = match StudentT::new(self.df) {
            Ok(law) if self.se > 0.0 => law.upper_quantile(alpha / 2.0) * self.se,
            _ => f64::NAN,
        };
        (self.value - reach, self.value + reach)
    }

    /// Student's t and its two-sided p-value for the hypothesis that the combination is zero.
    pub fn t(&self) -> (f64, f64) {
        match StudentT::new(self.df) {
            Ok(law) if self.se > 0.0 => {
                let t = self.value / self.se;
                (t, law.two_sided(t))
            }
            _ => (f64::NAN, f64::NAN),
        }
    }
}

/// The eigenvalues of `E^-1 H`, on which every multivariate test of an effect rests.
#[derive(Debug, Clone, PartialEq)]
pub struct Joint {
    /// In descending order, `min(responses, df)` of them.
    pub eigenvalues: Vec<f64>,
    pub responses: f64,
    pub df: f64,
    pub error_df: f64,
}

/// How the distribution of a multivariate statistic relates to that of its F.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accuracy {
    Exact,
    Approximate,
    /// F is an upper bound, and so p is a lower bound.
    Bound,
}

/// One multivariate statistic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statistic {
    pub value: f64,
    pub test: Test,
    /// Multivariate partial eta squared.
    pub eta: f64,
    pub accuracy: Accuracy,
}

impl Joint {
    /// `min(responses, df)`.
    fn dimensions(&self) -> f64 {
        self.responses.min(self.df)
    }

    fn accuracy(&self, exact: f64) -> Accuracy {
        if self.dimensions() <= exact {
            Accuracy::Exact
        } else {
            Accuracy::Approximate
        }
    }

    fn sum(&self, part: impl Fn(f64) -> f64) -> f64 {
        sum(&self
            .eigenvalues
            .iter()
            .map(|&x| part(x))
            .collect::<Vec<_>>())
    }

    pub fn pillai(&self) -> Statistic {
        let s = self.dimensions();
        let value = self.sum(|x| x / (1.0 + x));
        // s - V without cancellation.
        let rest = self.sum(|x| 1.0 / (1.0 + x));
        let df1 = self.responses.max(self.df);
        let df2 = self.error_df - self.responses + s;
        Statistic {
            value,
            test: Test::new(df2 / df1 * value / rest, s * df1, s * df2),
            eta: value / s,
            accuracy: self.accuracy(1.0),
        }
    }

    pub fn wilks(&self) -> Statistic {
        let (p, h) = (self.responses, self.df);
        let log = -self.sum(libm::log1p);
        let size = p * p + h * h - 5.0;
        let t = if size > 0.0 {
            ((p * p * h * h - 4.0) / size).sqrt()
        } else {
            1.0
        };
        let df1 = p * h;
        let df2 = (self.error_df - (p - h + 1.0) / 2.0) * t - (p * h - 2.0) / 2.0;
        Statistic {
            value: libm::exp(log),
            test: Test::new(libm::expm1(-log / t) * df2 / df1, df1, df2),
            eta: -libm::expm1(log / self.dimensions()),
            accuracy: self.accuracy(2.0),
        }
    }

    /// The test is `NaN` when the approximation has no degrees of freedom left.
    pub fn hotelling_lawley(&self) -> Statistic {
        let s = self.dimensions();
        let value = self.sum(|x| x);
        let df1 = self.responses.max(self.df);
        let df2 = s * (self.error_df - self.responses - 1.0) + 2.0;
        Statistic {
            value,
            test: Test::new(df2 * value / (s * s * df1), s * df1, df2),
            eta: value / (s + value),
            accuracy: self.accuracy(1.0),
        }
    }

    pub fn roy(&self) -> Statistic {
        let value = self
            .eigenvalues
            .iter()
            .fold(0.0_f64, |most, &x| most.max(x));
        let df1 = self.responses.max(self.df);
        let df2 = self.error_df - df1 + self.df;
        Statistic {
            value,
            test: Test::new(value * df2 / df1, df1, df2),
            eta: value / (1.0 + value),
            accuracy: if self.dimensions() <= 1.0 {
                Accuracy::Exact
            } else {
                Accuracy::Bound
            },
        }
    }
}
