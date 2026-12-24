//! `general.crosstabs.association`: contingency table, tests of independence and measures of
//! association.

use stat_contract::{
    Chart, ChartKind, EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, Reference, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, Monitor, RunCx, ValidateCx};
use stat_math::distribution::{
    ChiSquared, Continuous, Discrete, Hypergeometric, NoncentralChiSquared,
};
use stat_math::random::RandomBits;
use stat_math::root::find_root;
use stat_math::summation::sum;
use stat_report::{Cell, ChartBuilder, Column, Positions, TableBuilder, Trace, Words};
use stat_resample::{Streams, replicate};

use super::exact::fisher_test;
use super::{
    Categories, Counts, PROFILES, check_categories, check_different, slot, table, whole_numbers,
};
use crate::frame::{
    alpha, groups, level, level_option, result_of, split_cells, split_name, variable, w,
};

const ROW: &str = "row";
const COLUMN: &str = "column";
const ROWS: usize = 200;
const COLUMNS: usize = 50;

/// The largest table and the most split groups that are drawn.
const DRAWN: (usize, usize, usize) = (30, 12, 12);

pub(crate) struct Association;

/// The statistics of one table. Categories without cases are left out of them.
struct Statistics {
    expected: Vec<Vec<f64>>,
    /// Number of rows and columns with cases.
    rows: f64,
    columns: f64,
    n: f64,
    pearson: f64,
    likelihood_ratio: f64,
    yates: f64,
}

/// `a ln(a / e) - (a - e)`, which is never negative.
fn deviance(a: f64, e: f64) -> f64 {
    if a == 0.0 {
        e
    } else {
        a * libm::log(a / e) - (a - e)
    }
}

fn squared_distances(cells: &[Vec<f64>], expected: &[Vec<f64>], less: f64) -> f64 {
    let pairs = cells.iter().flatten().zip(expected.iter().flatten());
    let term = |(&o, &e): (&f64, &f64)| {
        let distance = ((o - e).abs() - less).max(0.0);
        if e > 0.0 {
            distance * (distance / e)
        } else {
            0.0
        }
    };
    sum(&pairs.map(term).collect::<Vec<_>>())
}

impl Statistics {
    fn new(counts: &Counts) -> Self {
        let n = counts.n;
        let used = |totals: &[f64]| totals.iter().filter(|&&total| total > 0.0).count() as f64;
        let share = |row: f64, column: f64| if n > 0.0 { row * (column / n) } else { 0.0 };
        let expected: Vec<Vec<f64>> = counts
            .row_totals
            .iter()
            .map(|&row| {
                counts
                    .column_totals
                    .iter()
                    .map(|&c| share(row, c))
                    .collect()
            })
            .collect();
        let pairs = counts.cells.iter().flatten().zip(expected.iter().flatten());
        let deviances: Vec<f64> = pairs.map(|(&o, &e)| deviance(o, e)).collect();
        Self {
            rows: used(&counts.row_totals),
            columns: used(&counts.column_totals),
            n,
            pearson: squared_distances(&counts.cells, &expected, 0.0),
            likelihood_ratio: 2.0 * sum(&deviances),
            yates: squared_distances(&counts.cells, &expected, 0.5),
            expected,
        }
    }

    fn defined(&self) -> bool {
        self.rows > 1.0 && self.columns > 1.0
    }

    fn df(&self) -> f64 {
        (self.rows - 1.0) * (self.columns - 1.0)
    }

    fn p(&self, statistic: f64) -> f64 {
        ChiSquared::new(self.df()).map_or(f64::NAN, |law| law.sf(statistic))
    }

    fn smaller(&self) -> f64 {
        self.rows.min(self.columns) - 1.0
    }

    fn v(&self) -> f64 {
        (self.pearson / self.n / self.smaller()).sqrt().min(1.0)
    }

    /// Bergsma (2013).
    fn corrected_v(&self) -> f64 {
        let less = self.n - 1.0;
        let phi2 = (self.pearson / self.n - self.df() / less).max(0.0);
        let shrunk = |levels: f64| levels - 1.0 - (levels - 1.0) * ((levels - 1.0) / less);
        (phi2 / shrunk(self.rows).min(shrunk(self.columns))).sqrt()
    }

    /// Interval of the V of the population: the noncentralities for which the statistic lies on the
    /// boundary of either tail.
    fn v_limits(&self, outside: f64) -> (f64, f64) {
        let (x, target) = (self.pearson, outside / 2.0);
        let tail = |noncentrality: f64, upper: bool| {
            NoncentralChiSquared::new(self.df(), noncentrality)
                .map_or(f64::NAN, |law| if upper { law.sf(x) } else { law.cdf(x) })
        };
        let limit = |upper: bool| {
            let f = |t: f64| tail(t, upper) - target;
            let start = f(0.0);
            if upper == (start >= 0.0) {
                return 0.0;
            }
            let mut end = x.max(1.0);
            while (f(end) > 0.0) == (start > 0.0) && end < 1e300 {
                end *= 2.0;
            }
            find_root(f, 0.0, end, 1e-14).unwrap_or(f64::NAN)
        };
        let v = |noncentrality: f64| (noncentrality / self.n / self.smaller()).sqrt().min(1.0);
        (v(limit(true)), v(limit(false)))
    }

    /// Number of cells, and how many of them expect fewer than 5 cases; the least expected count.
    fn small(&self) -> (usize, usize, f64) {
        let used = self.expected.iter().flatten().filter(|&&e| e > 0.0);
        let (mut cells, mut small, mut least) = (0, 0, f64::INFINITY);
        for &e in used {
            cells += 1;
            small += usize::from(e < 5.0);
            least = least.min(e);
        }
        (cells, small, least)
    }
}

/// `sum ln(n!)`. With fixed margins, a table is less probable the larger this is.
fn ln_factorials(cells: &[Vec<f64>]) -> f64 {
    let terms = cells.iter().flatten().map(|&cell| libm::lgamma(cell + 1.0));
    sum(&terms.collect::<Vec<_>>())
}

/// A random table with these margins, as if the two variables were independent.
fn random_table(
    row_totals: &[f64],
    column_totals: &[f64],
    random: &mut impl RandomBits,
) -> Vec<Vec<f64>> {
    let mut left: Vec<u64> = column_totals.iter().map(|&total| total as u64).collect();
    let mut draw_row = |&total: &f64| {
        let mut draws = total as u64;
        let mut population: u64 = left.iter().sum();
        let mut cells = Vec::with_capacity(left.len());
        for left in &mut left {
            let law = Hypergeometric::new(population, *left, draws);
            let cell = law.map_or(0, |law| law.sample(random));
            population -= *left;
            *left -= cell;
            draws -= cell;
            cells.push(cell as f64);
        }
        cells
    };
    row_totals.iter().map(&mut draw_row).collect()
}

/// Shares of random tables that are at least as extreme: by Pearson's statistic and by probability.
fn simulate(
    counts: &Counts,
    statistics: &Statistics,
    draws: usize,
    streams: &Streams,
    monitor: &Monitor,
) -> Result<[f64; 2], EngineError> {
    let bound = statistics.pearson * (1.0 - 1e-10);
    let observed = ln_factorials(&counts.cells);
    let least = observed - 1e-10_f64.max(1e-13 * observed);
    let observe = |finished: usize| {
        if finished.is_multiple_of(1000) {
            monitor.progress((100 * finished / draws) as u8, "monte_carlo");
        }
        !monitor.is_cancelled()
    };
    let hits = replicate(draws, streams, &observe, |_, random| {
        let cells = random_table(&counts.row_totals, &counts.column_totals, random);
        [
            squared_distances(&cells, &statistics.expected, 0.0) >= bound,
            ln_factorials(&cells) >= least,
        ]
    });
    // The replicates themselves cannot fail, so an error means that the user has stopped them.
    let hits = hits.map_err(|_| EngineError::cancelled())?;
    Ok([0, 1].map(|test| {
        let extreme = hits.iter().filter(|hit| hit[test]).count();
        (extreme + 1) as f64 / (draws + 1) as f64
    }))
}

fn percent(part: f64, whole: f64) -> f64 {
    100.0 * part / whole
}

/// The tables with one column for each category of the second variable.
struct Grid<'a> {
    rows: &'a Categories,
    columns: &'a Categories,
    row_name: Words,
    column_name: Words,
}

impl Grid<'_> {
    fn table(&self, cx: &RunCx<'_>, id: &str, title: Words, make: ColumnMaker) -> TableBuilder {
        let lead = vec![Column::text("category", self.row_name.clone())];
        let columns = self.columns.names.iter().enumerate();
        let mut built = columns
            .map(|(j, name)| make(&format!("column_{}", j + 1), name.clone()))
            .fold(table(cx, id, title, lead), TableBuilder::column);
        built.note(Words::new(
            format!("Kolom: {}.", self.column_name.id),
            format!("Columns: {}.", self.column_name.en),
        ));
        built
    }

    /// One line for each row category, and one with the totals if there are any.
    fn fill(
        &self,
        table: &mut TableBuilder,
        split: &[Words],
        cell: impl Fn(usize, usize) -> Cell,
        margin: Option<&dyn Fn(usize) -> Cell>,
        totals: Option<Vec<Cell>>,
    ) {
        for (i, name) in self.rows.names.iter().enumerate() {
            let mut line = split_cells(split);
            line.push(name.clone().into());
            line.extend((0..self.columns.names.len()).map(|j| cell(i, j)));
            line.extend(margin.map(|margin| margin(i)));
            table.row(line);
        }
        if let Some(totals) = totals {
            let mut line = split_cells(split);
            line.push(total().into());
            line.extend(totals);
            table.row(line);
        }
    }
}

type ColumnMaker = fn(&str, Words) -> Column;

fn total() -> Words {
    w("Jumlah", "Total")
}

fn share_column(key: &str, label: Words) -> Column {
    Column::num(key, label, 1)
}

fn residual_column(key: &str, label: Words) -> Column {
    Column::num(key, label, 2)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Share {
    Row,
    Column,
    Total,
}

impl Share {
    const ALL: [Self; 3] = [Self::Row, Self::Column, Self::Total];

    fn key(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
            Self::Total => "total",
        }
    }

    fn title(self) -> Words {
        match self {
            Self::Row => w("Persen baris", "Row percentages"),
            Self::Column => w("Persen kolom", "Column percentages"),
            Self::Total => w("Persen dari semua kasus", "Percentages of all cases"),
        }
    }

    fn add(self, grid: &Grid<'_>, table: &mut TableBuilder, split: &[Words], counts: &Counts) {
        let reason = w(
            "kategori ini tidak memiliki kasus",
            "this category has no cases",
        );
        let base = |i: Option<usize>, j: Option<usize>| match (self, i, j) {
            (Self::Row, Some(i), _) => counts.row_totals[i],
            (Self::Column, _, Some(j)) => counts.column_totals[j],
            _ => counts.n,
        };
        let cell = |count: f64, i, j| Cell::or(percent(count, base(i, j)), &reason);
        let margin = |i: usize| cell(counts.row_totals[i], Some(i), None);
        let columns = counts.column_totals.iter().enumerate();
        let mut totals: Vec<Cell> = columns.map(|(j, &c)| cell(c, None, Some(j))).collect();
        totals.push(cell(counts.n, None, None));
        grid.fill(
            table,
            split,
            |i, j| cell(counts.cells[i][j], Some(i), Some(j)),
            Some(&margin),
            Some(totals),
        );
    }
}

/// Bars of the row percentages.
fn chart(id: usize, grid: &Grid<'_>, split: &[Words], counts: &Counts) -> Option<Chart> {
    let shown: Vec<usize> = (0..grid.rows.names.len())
        .filter(|&i| counts.row_totals[i] > 0.0)
        .collect();
    if shown.is_empty() {
        return None;
    }
    let mut title = Words::new(
        format!("{} menurut {}", grid.column_name.id, grid.row_name.id),
        format!("{} by {}", grid.column_name.en, grid.row_name.en),
    );
    if let Some(split) = split_name(split) {
        title = Words::new(
            format!("{} ({})", title.id, split.id),
            format!("{} ({})", title.en, split.en),
        );
    }
    let mut chart = ChartBuilder::new(
        &format!("bars_{id}"),
        ChartKind::Generic,
        title,
        grid.row_name.clone(),
        w("Persen dalam baris", "Percent within row"),
    );
    let names: Vec<Words> = shown.iter().map(|&i| grid.rows.names[i].clone()).collect();
    for (j, name) in grid.columns.names.iter().enumerate() {
        let heights = shown.iter();
        let heights = heights.map(|&i| percent(counts.cells[i][j], counts.row_totals[i]));
        let heights: Vec<f64> = heights.collect();
        let bars = Trace::bars(name.clone(), Positions::Names(&names), &heights);
        chart.series(bars);
    }
    Some(chart.build())
}

fn add_tests(table: &mut TableBuilder, split: &[Words], counts: &Counts, statistics: &Statistics) {
    let one_level = w(
        "salah satu variabel hanya memiliki satu kategori yang terisi",
        "one of the variables has a single category with cases",
    );
    let mut add = |name: Words, cells: [Cell; 3]| {
        let mut line = split_cells(split);
        line.push(name.into());
        line.extend(cells);
        table.row(line);
    };
    let mut asymptotic = |name: Words, statistic: f64| {
        let cells = if statistics.defined() {
            [statistic, statistics.df(), statistics.p(statistic)].map(Cell::Number)
        } else {
            [(); 3].map(|()| Cell::Undefined(one_level.clone()))
        };
        add(name, cells);
    };
    asymptotic(
        w("Khi-kuadrat Pearson", "Pearson chi-squared"),
        statistics.pearson,
    );
    asymptotic(
        w("Rasio kemungkinan", "Likelihood ratio"),
        statistics.likelihood_ratio,
    );
    if (statistics.rows, statistics.columns) != (2.0, 2.0) {
        return;
    }
    asymptotic(
        w("Koreksi kontinuitas Yates", "Yates continuity correction"),
        statistics.yates,
    );
    let [[a, b], [c, d]] = four(counts);
    let fisher = fisher_test(a, b, c, d);
    let mut exact = |name: Words, p: Option<f64>| {
        let p = p.map_or_else(|| Cell::Undefined(whole_numbers()), Cell::Number);
        add(name, [Cell::Blank, Cell::Blank, p]);
    };
    exact(
        w("Eksak Fisher, dua sisi", "Fisher's exact, two-sided"),
        fisher.map(|test| test.two_sided),
    );
    exact(
        w("Eksak Fisher, satu sisi", "Fisher's exact, one-sided"),
        fisher.map(|test| test.one_sided),
    );
    exact(
        w("Mid-p Fisher, dua sisi", "Fisher's mid-p, two-sided"),
        fisher.map(|test| test.mid_p),
    );
}

/// The cells of the two rows and the two columns that have cases.
fn four(counts: &Counts) -> [[f64; 2]; 2] {
    let used = |totals: &[f64]| {
        let mut places = (0..totals.len()).filter(|&i| totals[i] > 0.0);
        [places.next().unwrap_or(0), places.next().unwrap_or(0)]
    };
    let (rows, columns) = (used(&counts.row_totals), used(&counts.column_totals));
    rows.map(|i| columns.map(|j| counts.cells[i][j]))
}

fn add_measures(
    table: &mut TableBuilder,
    split: &[Words],
    counts: &Counts,
    statistics: &Statistics,
    outside: f64,
) {
    let reason = w(
        "diperlukan sedikitnya dua kategori yang terisi pada kedua variabel",
        "both variables need at least two categories with cases",
    );
    let few = w("jumlah kasus terlalu sedikit", "there are too few cases");
    let mut add = |name: Words, value: f64, limits: Option<(f64, f64)>| {
        let mut line = split_cells(split);
        let cell = |x: f64| {
            let reason = if statistics.defined() { &few } else { &reason };
            let x = if statistics.defined() { x } else { f64::NAN };
            Cell::or(x, reason)
        };
        let limit = |x: Option<f64>| x.map_or(Cell::Blank, cell);
        line.extend([name.into(), cell(value)]);
        line.extend([limit(limits.map(|l| l.0)), limit(limits.map(|l| l.1))]);
        table.row(line);
    };
    if (statistics.rows, statistics.columns) == (2.0, 2.0) {
        let [[a, b], [c, d]] = four(counts);
        let size = (statistics.pearson / statistics.n).sqrt().min(1.0);
        let phi = if a * d < b * c { -size } else { size };
        add(w("Phi", "Phi"), phi, None);
    }
    let coefficient = (statistics.pearson / (statistics.pearson + statistics.n)).sqrt();
    let limits = if statistics.defined() {
        statistics.v_limits(outside)
    } else {
        (f64::NAN, f64::NAN)
    };
    add(w("V Cramér", "Cramér's V"), statistics.v(), Some(limits));
    add(
        w(
            "V Cramér, koreksi bias (Bergsma)",
            "Cramér's V, bias-corrected (Bergsma)",
        ),
        statistics.corrected_v(),
        None,
    );
    add(
        w("Koefisien kontingensi", "Contingency coefficient"),
        coefficient,
        None,
    );
}

fn warn_small(result: &mut MethodResult, split: &[Words], statistics: &Statistics) {
    let (cells, small, least) = statistics.small();
    // Cochran (1954).
    if !statistics.defined() || !(5 * small > cells || least < 1.0) {
        return;
    }
    let place = |language: fn(&Words) -> &str| {
        split_name(split).map_or_else(String::new, |name| format!(" ({})", language(&name)))
    };
    let (id, en) = (place(|w| &w.id), place(|w| &w.en));
    result.warn(
        "W_SMALL_EXPECTED",
        &format!(
            "{small} dari {cells} sel memiliki frekuensi harapan di bawah 5; yang terkecil \
             {least:.2}{id}. Nilai p khi-kuadrat dapat meleset; gunakan uji eksak atau simulasi \
             Monte Carlo."
        ),
        &format!(
            "{small} of {cells} cells have an expected count below 5; the least is {least:.2}{en}. \
             The chi-squared p-values may be inaccurate; use an exact test or the Monte Carlo \
             simulation."
        ),
    );
}

impl Method for Association {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.crosstabs.association",
            "Tabulasi silang dan uji asosiasi",
            "Crosstabulation and tests of association",
        )
        .with_description(
            "Tabel frekuensi dua variabel kategori, uji khi-kuadrat, uji eksak Fisher, dan ukuran \
             kekuatan hubungan.",
            "A table of two categorical variables with chi-squared tests, Fisher's exact test and \
             measures of the strength of association.",
        )
        .with_profiles(&PROFILES)
        .with_slot(slot(ROW, "Baris", "Rows"))
        .with_slot(slot(COLUMN, "Kolom", "Columns"))
        .with_option(
            OptionSpec::choice(
                "percentages",
                "Persentase",
                "Percentages",
                &["row", "column", "total", "all", "none"],
                "row",
            )
            .with_default_for(Profile::Spss, "none")
            .with_default_for(Profile::Stata, "none"),
        )
        .with_option(OptionSpec::boolean(
            "expected",
            "Frekuensi harapan",
            "Expected counts",
            false,
        ))
        .with_option(OptionSpec::boolean(
            "residuals",
            "Residual baku disesuaikan",
            "Adjusted standardized residuals",
            false,
        ))
        .with_option(level_option())
        .with_option(
            OptionSpec::integer(
                "simulations",
                "Simulasi Monte Carlo (0 = tidak)",
                "Monte Carlo simulations (0 = none)",
                0,
            )
            .with_range(Some(0.0), Some(1e6))
            .advanced(),
        )
        .with_option(OptionSpec::boolean("charts", "Grafik", "Charts", true))
        .with_reference(
            Reference::new(
                "cochran_1954",
                "Cochran, W. G. (1954). Some methods for strengthening the common χ² tests. \
                 Biometrics, 10(4), 417-451.",
                "Batas frekuensi harapan untuk uji khi-kuadrat.",
                "The limits of expected counts for the chi-squared test.",
            )
            .with_doi("10.2307/3001616")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "lydersen_2009",
                "Lydersen, S., Fagerland, M. W., & Laake, P. (2009). Recommended tests for \
                 association in 2 × 2 tables. Statistics in Medicine, 28(7), 1159-1175.",
                "Pemilihan uji untuk tabel 2 x 2, termasuk mid-p.",
                "The choice of a test for 2 x 2 tables, including mid-p.",
            )
            .with_doi("10.1002/sim.3531")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "bergsma_2013",
                "Bergsma, W. (2013). A bias-correction for Cramér's V and Tschuprow's T. Journal of \
                 the Korean Statistical Society, 42(3), 323-328.",
                "V Cramér dengan koreksi bias.",
                "The bias-corrected Cramér's V.",
            )
            .with_doi("10.1016/j.jkss.2012.10.002")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "hope_1968",
                "Hope, A. C. A. (1968). A simplified Monte Carlo significance test procedure. \
                 Journal of the Royal Statistical Society, Series B, 30(3), 582-598.",
                "Nilai p simulasi Monte Carlo.",
                "The p-value of a Monte Carlo test.",
            )
            .with_doi("10.1111/j.2517-6161.1968.tb00759.x")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "smithson_2003",
                "Smithson, M. (2003). Confidence intervals. Sage.",
                "Interval V Cramér dari distribusi khi-kuadrat nonsentral.",
                "The interval of Cramér's V from the noncentral chi-squared distribution.",
            )
            .with_doi("10.4135/9781412983761")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "NIST e-Handbook 7.4.5: chi-squared test of a 3 x 4 table",
                "Stata manual, tabulate twoway: chi-squared, likelihood ratio, V and exact test",
                "SAS FREQ example, high-cholesterol diet: chi-squared and Fisher's exact test",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for (key, most) in [(ROW, ROWS), (COLUMN, COLUMNS)] {
            for name in request.role(key) {
                check_categories(&cx.data, key, name, most, &mut report);
            }
        }
        check_different(COLUMN, request.role(ROW), request.role(COLUMN), &mut report);
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let (row, column) = (&request.role(ROW)[0], &request.role(COLUMN)[0]);
        let rows = Categories::new(&cx.data, row)?;
        let columns = Categories::new(&cx.data, column)?;
        let grid = Grid {
            rows: &rows,
            columns: &columns,
            row_name: variable(&cx.data, row),
            column_name: variable(&cx.data, column),
        };
        let level = level(request);
        let draws = request.option_i64("simulations").unwrap_or(0);
        let draws = usize::try_from(draws).unwrap_or(0).min(1_000_000);
        let wanted = request.option_str("percentages").unwrap_or("row");
        let shares = Share::ALL
            .into_iter()
            .filter(|share| wanted == "all" || wanted == share.key());

        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let mut cases = table(cx, "cases", w("Kasus", "Cases"), Vec::new())
            .column(Column::int("valid", w("Valid", "Valid")))
            .column(Column::int("missing", w("Hilang", "Missing")))
            .column(Column::int("total", total()));
        let margin = |make: ColumnMaker| make("total", total());
        let mut frequencies = grid
            .table(cx, "counts", w("Frekuensi", "Counts"), Column::int)
            .column(margin(Column::int));
        let mut percentages: Vec<(Share, TableBuilder)> = shares
            .map(|share| {
                let id = format!("{}_percentages", share.key());
                let table = grid.table(cx, &id, share.title(), share_column);
                (share, table.column(margin(share_column)))
            })
            .collect();
        let mut expected = grid.table(
            cx,
            "expected",
            w("Frekuensi harapan", "Expected counts"),
            share_column,
        );
        let mut residuals = grid.table(
            cx,
            "residuals",
            w(
                "Residual baku disesuaikan",
                "Adjusted standardized residuals",
            ),
            residual_column,
        );
        residuals.note(w(
            "Tanpa asosiasi, setiap residual kira-kira normal baku; nilai di luar ±2 menandai sel yang \
             menyimpang.",
            "Without association each residual is roughly standard normal; values beyond ±2 mark the \
             cells that deviate.",
        ));
        let lead = vec![Column::text("test", w("Uji", "Test"))];
        let mut tests = table(
            cx,
            "tests",
            w("Uji independensi", "Tests of independence"),
            lead,
        )
        .column(Column::num("statistic", w("Statistik", "Statistic"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        let lead = vec![Column::text("measure", w("Ukuran", "Measure"))];
        let limit = |key: &str, id: &str, en: &str| {
            let label = Words::new(format!("{id} {level}%"), format!("{en} {level}%"));
            Column::num(key, label, 3).bounded()
        };
        let mut measures = table(
            cx,
            "measures",
            w("Kekuatan asosiasi", "Strength of association"),
            lead,
        )
        .column(Column::num("value", w("Nilai", "Value"), 3).bounded())
        .column(limit("ci_lower", "Batas bawah", "Lower limit"))
        .column(limit("ci_upper", "Batas atas", "Upper limit"));
        measures.note(w(
            "Interval berlaku untuk V populasi, dari distribusi khi-kuadrat nonsentral. V sampel bias ke \
             atas, sehingga pada tabel besar dengan sedikit kasus nilainya dapat melebihi batas atas.",
            "The interval is for V in the population, from the noncentral chi-squared distribution. V in \
             the sample is biased upwards, so in large tables with few cases it can exceed the upper \
             limit.",
        ));
        let lead = vec![Column::text("test", w("Uji", "Test"))];
        let mut simulated = table(
            cx,
            "monte_carlo",
            w("Simulasi Monte Carlo", "Monte Carlo simulation"),
            lead,
        )
        .column(Column::int("simulations", w("Simulasi", "Simulations")))
        .column(Column::p("p", w("p", "p")))
        .column(Column::num(
            "standard_error",
            w("Galat baku p", "Standard error of p"),
            4,
        ));
        let mut charts = Vec::new();
        let drawn = request.option_bool("charts") != Some(false)
            && rows.names.len() <= DRAWN.0
            && columns.names.len() <= DRAWN.1
            && groups.len() <= DRAWN.2;

        for (index, group) in groups.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((100 * index / groups.len()) as u8, "groups");
            let split = &group.split;
            let counts = Counts::new(group, (row, &rows), (column, &columns))?;
            let statistics = Statistics::new(&counts);
            let mut line = split_cells(split);
            let sizes = [counts.n, counts.missing, counts.n + counts.missing];
            line.extend(sizes.map(Cell::Number));
            cases.row(line);
            let mut totals: Vec<Cell> = counts.column_totals.iter().map(|&c| c.into()).collect();
            totals.push(counts.n.into());
            grid.fill(
                &mut frequencies,
                split,
                |i, j| counts.cells[i][j].into(),
                Some(&|i| counts.row_totals[i].into()),
                Some(totals),
            );
            for (share, table) in &mut percentages {
                share.add(&grid, table, split, &counts);
            }
            let cell = |i: usize, j: usize| statistics.expected[i][j].into();
            grid.fill(&mut expected, split, cell, None, None);
            let reason = w(
                "baris atau kolom ini kosong atau memuat semua kasus",
                "this row or column is empty or holds all cases",
            );
            let residual = |i: usize, j: usize| {
                let e = statistics.expected[i][j];
                let (row, column) = (counts.row_totals[i], counts.column_totals[j]);
                let variance = e * ((counts.n - row) / counts.n) * ((counts.n - column) / counts.n);
                Cell::or((counts.cells[i][j] - e) / variance.sqrt(), &reason)
            };
            grid.fill(&mut residuals, split, residual, None, None);
            add_tests(&mut tests, split, &counts, &statistics);
            add_measures(&mut measures, split, &counts, &statistics, alpha(level));
            warn_small(&mut result, split, &statistics);
            if draws > 0 {
                let names = [
                    w("Khi-kuadrat Pearson", "Pearson chi-squared"),
                    w("Fisher-Freeman-Halton", "Fisher-Freeman-Halton"),
                ];
                let found = if counts.whole() && statistics.defined() {
                    let streams = Streams::new(cx.rng_seed).for_step(index as u64);
                    simulate(&counts, &statistics, draws, &streams, cx.monitor())?
                } else {
                    [f64::NAN; 2]
                };
                let reason = if counts.whole() {
                    w(
                        "salah satu variabel hanya memiliki satu kategori yang terisi",
                        "one of the variables has a single category with cases",
                    )
                } else {
                    whole_numbers()
                };
                for (name, p) in names.into_iter().zip(found) {
                    let error = (p * (1.0 - p) / draws as f64).sqrt();
                    let mut line = split_cells(split);
                    line.extend([name.into(), draws.into()]);
                    line.extend([Cell::or(p, &reason), Cell::or(error, &reason)]);
                    simulated.row(line);
                }
            }
            if drawn {
                charts.extend(chart(index + 1, &grid, split, &counts));
            }
        }
        if groups.iter().any(|group| group.weighted()) {
            tests.note(w(
                "Bobot dipakai sebagai frekuensi. Untuk bobot survei, uji ini tidak berlaku.",
                "The weights are used as frequencies. For survey weights, these tests are not valid.",
            ));
        }
        result.push(cases.build());
        result.push(frequencies.build());
        for (_, table) in percentages {
            result.push(table.build());
        }
        if request.option_bool("expected") == Some(true) {
            result.push(expected.build());
        }
        if request.option_bool("residuals") == Some(true) {
            result.push(residuals.build());
        }
        result.push(tests.build());
        if draws > 0 {
            result.push(simulated.build());
        }
        result.push(measures.build());
        for chart in charts {
            result.push(chart);
        }
        Ok(result)
    }
}
