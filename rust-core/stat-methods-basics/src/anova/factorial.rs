//! `general.anova.twoway`, `general.anova.ancova` and `general.anova.manova`: one linear model with
//! one or two factors, covariates and one or more responses.

use stat_contract::{
    ChartKind, EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult,
    OptionSpec, Reference, ValidationReport, VerificationLevel,
};
use stat_data::DatasetView;
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{
    Cell, ChartBuilder, Column, Positions, TableBuilder, Trace, Words, decimals_for,
};

use super::crossed::{
    Accuracy, Cases, Design, Effect, Estimate, Factor, Joint, Model, Refusal, Source, Squares,
};
use super::variation::Proportion;
use super::{
    CHARTS, PROFILES, no_error, olejnik_algina, steiger, variance_cells, variance_columns,
};
use crate::comparison::charts_option;
use crate::crosstabs::{Categories, check_categories, check_different, slot};
use crate::descriptives::{limit_columns, table};
use crate::frame::{
    Group, alpha, check_numeric, groups, level, level_option, listwise, missing_option,
    numeric_slot, result_of, split_cells, split_columns, split_name, variable, w,
};
use crate::sample::Sample;

/// The most levels of a factor, and the most combinations of two.
const LEVELS: usize = 100;
const CELLS: usize = 400;

const VARIABLES: &str = "variables";
const GROUP: &str = "group";
const SECOND: &str = "second_group";
const COVARIATES: &str = "covariates";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    TwoWay,
    Ancova,
    Manova,
}

pub(crate) struct Factorial(pub Kind);

fn squares_option() -> OptionSpec {
    OptionSpec::choice(
        "sum_of_squares",
        "Jenis jumlah kuadrat",
        "Type of sums of squares",
        &["type_1", "type_2", "type_3"],
        "type_3",
    )
}

fn squares(request: &MethodRequest) -> (Squares, &'static str) {
    match request.option_str("sum_of_squares") {
        Some("type_1") => (Squares::Sequential, "I"),
        Some("type_2") => (Squares::Hierarchical, "II"),
        _ => (Squares::Partial, "III"),
    }
}

fn interaction_option() -> OptionSpec {
    OptionSpec::boolean(
        "interaction",
        "Interaksi kedua faktor",
        "Interaction of the two factors",
        true,
    )
}

fn langsrud() -> Reference {
    Reference::new(
        "langsrud_2003",
        "Langsrud, O. (2003). ANOVA for unbalanced data: Use Type II instead of Type III sums of \
         squares. Statistics and Computing, 13(2), 163-167.",
        "Perbandingan jenis jumlah kuadrat.",
        "Comparison of the types of sums of squares.",
    )
    .with_doi("10.1023/A:1023260610025")
    .verified()
}

fn searle() -> Reference {
    Reference::new(
        "searle_1980",
        "Searle, S. R., Speed, F. M., & Milliken, G. A. (1980). Population marginal means in the \
         linear model: An alternative to least squares means. The American Statistician, 34(4), \
         216-221.",
        "Arti rata-rata yang disesuaikan.",
        "The meaning of adjusted means.",
    )
    .with_doi("10.1080/00031305.1980.10483031")
    .verified()
}

/// The names of the levels of a factor that occur, and its own name.
struct Names {
    factor: Words,
    levels: Vec<Words>,
}

/// The complete cases of one model.
struct Prepared {
    cases: Cases,
    names: Vec<Names>,
    missing: f64,
}

fn prepare(
    data: &DatasetView<'_>,
    group: &Group<'_>,
    responses: &[String],
    factors: &[String],
    covariates: &[String],
    complete: &[bool],
) -> Result<Prepared, EngineError> {
    let numeric: Vec<String> = responses.iter().chain(covariates).cloned().collect();
    let mut usable = group.complete(&numeric)?;
    for (usable, complete) in usable.iter_mut().zip(complete) {
        *usable &= complete;
    }
    let mut codes = Vec::new();
    for factor in factors {
        let categories = Categories::new(data, factor)?;
        let found = categories.codes(group, factor)?;
        for (usable, code) in usable.iter_mut().zip(&found) {
            *usable &= code.is_some();
        }
        codes.push((variable(data, factor), categories, found));
    }
    let mut prepared = Prepared {
        cases: Cases {
            factors: Vec::new(),
            covariates: Vec::new(),
            responses: Vec::new(),
            weights: None,
        },
        names: Vec::new(),
        missing: 0.0,
    };
    let rows: Vec<usize> = (0..usable.len())
        .filter(|&row| usable[row] && group.weight(row) > 0.0)
        .collect();
    for (factor, categories, found) in codes {
        let found: Vec<usize> = rows.iter().filter_map(|&row| found[row]).collect();
        // Levels without cases take no part.
        let mut occurs = vec![false; categories.names.len()];
        found.iter().for_each(|&code| occurs[code] = true);
        let present: Vec<usize> = (0..occurs.len()).filter(|&code| occurs[code]).collect();
        let mut place = vec![0; occurs.len()];
        for (index, &code) in present.iter().enumerate() {
            place[code] = index;
        }
        prepared.cases.factors.push(Factor {
            codes: found.iter().map(|&code| place[code]).collect(),
            levels: present.len(),
        });
        prepared.names.push(Names {
            factor,
            levels: present
                .iter()
                .map(|&code| categories.names[code].clone())
                .collect(),
        });
    }
    let values = |name: &String| group.values(name, |_| true, |row| usable[row]);
    for name in responses {
        let values = values(name)?;
        prepared.missing = values.missing;
        prepared.cases.weights = values.weights;
        prepared.cases.responses.push(values.values);
    }
    for name in covariates {
        prepared.cases.covariates.push(values(name)?.values);
    }
    Ok(prepared)
}

fn refusal(problem: &Refusal, names: &[Names]) -> EngineError {
    let error = |code, id: &str, en: &str| EngineError::new(code, id.to_string(), en.to_string());
    match problem {
        Refusal::Levels(factor) => {
            let name = &names[*factor].factor;
            EngineError::new(
                ErrorCode::NotEnoughObs,
                format!(
                    "\"{}\" hanya memiliki satu kelompok dengan kasus lengkap; diperlukan sedikitnya dua.",
                    name.id
                ),
                format!(
                    "\"{}\" has fewer than two groups with complete cases; at least two are needed.",
                    name.en
                ),
            )
        }
        Refusal::EmptyCell => error(
            ErrorCode::NotEnoughObs,
            "Ada kombinasi kedua faktor yang tidak memiliki kasus, sehingga interaksinya tidak dapat \
             diuji. Gabungkan kategori atau matikan pilihan interaksi.",
            "A combination of the two factors has no cases, so the interaction cannot be tested. \
             Combine categories or switch off the interaction.",
        ),
        Refusal::TooFewCases => error(
            ErrorCode::NotEnoughObs,
            "Jumlah kasus lengkap tidak lebih banyak daripada jumlah parameter model. Bila setiap \
             kombinasi hanya berisi satu kasus, matikan pilihan interaksi.",
            "There are not more complete cases than parameters of the model. If each combination has \
             only one case, switch off the interaction.",
        ),
        Refusal::Dependent => error(
            ErrorCode::SingularMatrix,
            "Pengaruh faktor dan kovariat tidak dapat dipisahkan: sebuah kovariat konstan atau \
             ditentukan oleh yang lain, atau kombinasi faktornya tidak saling terhubung.",
            "The effects of the factors and covariates cannot be separated: a covariate is constant or \
             determined by the others, or the combinations of the factors are not connected.",
        ),
        Refusal::Numerical(problem) => error(
            ErrorCode::Internal,
            &format!("Perhitungan model gagal: {problem}"),
            &format!("The calculation of the model failed: {problem}"),
        ),
    }
}

fn numerical(problem: stat_linalg::LinalgError) -> EngineError {
    refusal(&Refusal::Numerical(problem), &[])
}

fn source_name(source: Source, names: &[Names], covariates: &[Words]) -> Words {
    match source {
        Source::Covariate(index) => covariates[index].clone(),
        Source::Factor(index) => names[index].factor.clone(),
        Source::Interaction => {
            let (a, b) = (&names[0].factor, &names[1].factor);
            Words::new(
                format!("{} × {}", a.id, b.id),
                format!("{} × {}", a.en, b.en),
            )
        }
        Source::Slopes => w("Perbedaan kemiringan", "Differences of the slopes"),
    }
}

/// The decimals of the numbers on the scale of the responses and of their squares.
#[derive(Clone, Copy)]
struct Decimals {
    scale: u32,
    square: u32,
}

/// The tables of all models.
struct Tables {
    fit: TableBuilder,
    joint: TableBuilder,
    effects: TableBuilder,
    slopes: TableBuilder,
    parallel: TableBuilder,
    means: TableBuilder,
    cells: TableBuilder,
}

impl Tables {
    fn new(data: &DatasetView<'_>, level: f64, kind: &str, decimals: Decimals) -> Self {
        let split = split_columns(data);
        let mut lead = split.clone();
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        let num = |key, id, en, decimals| Column::num(key, w(id, en), decimals);
        let limits = |builder: TableBuilder, decimals| {
            let [lower, upper] = limit_columns(level, decimals);
            builder.column(lower).column(upper)
        };

        let fit = table("fit", w("Ringkasan model", "Model summary"), &lead)
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")))
            .column(num("r2", "R kuadrat", "R squared", 3).bounded())
            .column(
                num(
                    "r2_adjusted",
                    "R kuadrat disesuaikan",
                    "Adjusted R squared",
                    3,
                )
                .bounded(),
            )
            .column(num(
                "rmse",
                "Simpangan baku galat",
                "Std. deviation of the error",
                decimals.scale,
            ));
        let mut joint = table(
            "multivariate",
            w("Uji multivariat", "Multivariate tests"),
            &split,
        )
        .column(Column::text("source", w("Sumber", "Source")))
        .column(Column::text("statistic", w("Statistik", "Statistic")))
        .column(num("value", "Nilai", "Value", 4))
        .column(num("f", "F", "F", 3))
        .column(num("df1", "db 1", "df 1", 0))
        .column(num("df2", "db 2", "df 2", 1))
        .column(Column::p("p", w("p", "p")))
        .column(
            num(
                "partial_eta2",
                "Eta kuadrat parsial",
                "Partial eta squared",
                3,
            )
            .bounded(),
        )
        .column(Column::text(
            "accuracy",
            w("Sebaran F", "Distribution of F"),
        ));
        joint.note(w(
            "Batas atas F untuk akar terbesar Roy membuat nilai p-nya menjadi batas bawah.",
            "F for Roy's largest root is an upper bound, so its p-value is a lower bound.",
        ));
        let title = Words::new(
            format!("Pengaruh, jumlah kuadrat jenis {kind}"),
            format!("Effects, type {kind} sums of squares"),
        );
        let effects =
            table("effects", title, &lead).column(Column::text("source", w("Sumber", "Source")));
        let effects = variance_columns(effects, decimals.square).column(
            num(
                "partial_eta2",
                "Eta kuadrat parsial",
                "Partial eta squared",
                3,
            )
            .bounded(),
        );
        let [lower, upper] = limit_columns(level, 3);
        let effects = effects.column(lower.bounded()).column(upper.bounded());
        let mut effects = effects.column(
            num(
                "partial_omega2",
                "Omega kuadrat parsial",
                "Partial omega squared",
                3,
            )
            .bounded(),
        );
        effects.note(w(
            "Interval adalah interval proporsi varians parsial di populasi. Interval ini diturunkan untuk \
             rancangan seimbang; untuk rancangan lain sifatnya hampiran.",
            "The interval is that of the partial proportion of variance in the population. It is derived \
             for balanced designs and is approximate for others.",
        ));
        let slopes = table(
            "slopes",
            w("Kemiringan kovariat", "Slopes of covariates"),
            &lead,
        )
        .column(Column::text("covariate", w("Kovariat", "Covariate")))
        .column(num("slope", "Kemiringan", "Slope", 4))
        .column(num("se", "Galat baku", "Std. error", 4))
        .column(num("t", "t", "t", 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        let slopes = limits(slopes, 4);
        let mut parallel = table(
            "equal_slopes",
            w("Uji kesamaan kemiringan", "Test of equal slopes"),
            &lead,
        )
        .column(Column::text("covariate", w("Kovariat", "Covariate")));
        parallel = variance_columns(parallel, decimals.square)
            .column(Column::int("df_error", w("db galat", "Error df")));
        parallel.note(w(
            "ANCOVA menganggap kemiringan sama di semua kelompok. Nilai p yang kecil menunjukkan bahwa \
             anggapan ini tidak sesuai.",
            "ANCOVA assumes the same slope in all groups. A small p-value speaks against it.",
        ));
        let means = table("means", w("Rata-rata disesuaikan", "Adjusted means"), &lead)
            .column(Column::text("factor", w("Faktor", "Factor")))
            .column(Column::text("level", w("Kelompok", "Group")))
            .column(num("mean", "Rata-rata", "Mean", decimals.scale))
            .column(num("se", "Galat baku", "Std. error", decimals.scale + 1));
        let mut means = limits(means, decimals.scale);
        means.note(w(
            "Rata-rata menurut model: setiap kelompok faktor lain berbobot sama, dan kovariat bernilai \
             rata-ratanya. Galat bakunya memakai varians galat gabungan.",
            "Means of the model: every group of the other factor has the same weight, and covariates are \
             at their means. Standard errors use the pooled variance of the error.",
        ));
        let cells = table("cells", w("Statistik kelompok", "Group statistics"), &lead)
            .column(Column::text("group", w("Kelompok", "Group")))
            .column(Column::int("n", w("N", "N")))
            .column(num("mean", "Rata-rata", "Mean", decimals.scale))
            .column(num(
                "sd",
                "Simpangan baku",
                "Std. deviation",
                decimals.scale,
            ));
        Self {
            fit,
            joint,
            effects,
            slopes,
            parallel,
            means,
            cells,
        }
    }
}

/// One fitted model with its names.
struct Fitted {
    split: Vec<Words>,
    prepared: Prepared,
    model: Model,
    /// Names of the responses.
    responses: Vec<Words>,
}

impl Fitted {
    fn lead(&self, response: usize) -> Vec<Cell> {
        let mut lead = split_cells(&self.split);
        lead.push(self.responses[response].clone().into());
        lead
    }

    fn title(&self, response: usize) -> Words {
        let name = &self.responses[response];
        match split_name(&self.split) {
            Some(split) => Words::new(
                format!("{}, {}", name.id, split.id),
                format!("{}, {}", name.en, split.en),
            ),
            None => name.clone(),
        }
    }

    /// The combinations of the factors that have cases: their levels, name and values.
    fn cells(&self, response: usize) -> Vec<(Vec<usize>, Words, Sample)> {
        let cases = &self.prepared.cases;
        let sizes: Vec<usize> = cases.factors.iter().map(|factor| factor.levels).collect();
        let second = sizes.get(1).copied().unwrap_or(1);
        let mut rows = vec![Vec::new(); sizes[0] * second];
        for row in 0..cases.responses[response].len() {
            let codes = cases.factors.iter().map(|factor| factor.codes[row]);
            rows[codes.fold(0, |place, code| place * second + code)].push(row);
        }
        let mut cells = Vec::new();
        for (place, rows) in rows.into_iter().enumerate() {
            if rows.is_empty() {
                continue;
            }
            let levels = if sizes.len() > 1 {
                vec![place / second, place % second]
            } else {
                vec![place]
            };
            let parts: Vec<Words> = levels
                .iter()
                .zip(&self.prepared.names)
                .map(|(&level, names)| names.levels[level].clone())
                .collect();
            let pick = |values: &Vec<f64>| rows.iter().map(|&row| values[row]).collect();
            let sample = Sample::new(
                pick(&cases.responses[response]),
                cases.weights.as_ref().map(pick),
            );
            let name = split_name(&parts).unwrap_or_else(|| w("Semua kasus", "All cases"));
            cells.push((levels, name, sample));
        }
        cells
    }

    fn effects(
        &self,
        squares: Squares,
        covariates: &[Words],
    ) -> Result<Vec<(Words, Effect)>, EngineError> {
        let mut effects = vec![(w("Model", "Model"), self.model.whole().map_err(numerical)?)];
        for source in self.model.sources() {
            if let Some(effect) = self.model.term(source, squares) {
                let name = source_name(source, &self.prepared.names, covariates);
                effects.push((name, effect.map_err(numerical)?));
            }
        }
        Ok(effects)
    }

    fn add_effects(
        &self,
        tables: &mut Tables,
        effects: &[(Words, Effect)],
        response: usize,
        level: f64,
    ) {
        let (model, reason) = (&self.model, no_error());
        let (error, n) = (model.error(response), model.n());
        let explained = effects[0].1.sum_of_squares(response);
        let total = explained + error;
        let r2 = if error > 0.0 {
            explained / total
        } else {
            f64::NAN
        };
        let mut line = self.lead(response);
        line.extend([
            n.into(),
            self.prepared.missing.into(),
            Cell::or(r2, &reason),
            Cell::or(1.0 - (1.0 - r2) * (n - 1.0) / model.df(), &reason),
            (error / model.df()).sqrt().into(),
        ]);
        tables.fit.row(line);
        for (name, effect) in effects {
            let test = model.test(effect, response);
            let size = Proportion::new(test, n);
            let (lower, upper) = size.limits(alpha(level));
            let mut line = self.lead(response);
            line.push(name.clone().into());
            line.extend(variance_cells(
                effect.sum_of_squares(response),
                effect.df(),
                Some((&test, &reason)),
            ));
            line.extend([size.eta(), lower, upper, size.omega()].map(|x| Cell::or(x, &reason)));
            tables.effects.row(line);
        }
        let mut rest = variance_cells(error, model.df(), None).to_vec();
        rest.extend(vec![Cell::Blank; 4]);
        let mut all = variance_cells(total, n - 1.0, None).to_vec();
        all[2] = Cell::Blank;
        all.extend(vec![Cell::Blank; 4]);
        for (name, cells) in [(w("Galat", "Error"), rest), (w("Total", "Total"), all)] {
            let mut line = self.lead(response);
            line.push(name.into());
            line.extend(cells);
            tables.effects.row(line);
        }
    }

    fn add_means(&self, tables: &mut Tables, response: usize, level: f64) {
        for (index, names) in self.prepared.names.iter().enumerate() {
            for (place, name) in names.levels.iter().enumerate() {
                if let Some(mean) = self.model.level_mean(index, place, response) {
                    let mut line = self.lead(response);
                    line.extend([names.factor.clone().into(), name.clone().into()]);
                    line.push(mean.value.into());
                    line.extend(estimate_limits(&mean, level));
                    tables.means.row(line);
                }
            }
        }
        for (_, name, sample) in self.cells(response) {
            let moments = sample.moments();
            let mut line = self.lead(response);
            line.extend([
                name.into(),
                moments.n.into(),
                moments.mean.into(),
                Cell::or(
                    moments.sd,
                    &w(
                        "diperlukan sedikitnya dua kasus",
                        "at least two cases are needed",
                    ),
                ),
            ]);
            tables.cells.row(line);
        }
    }

    fn chart(&self, response: usize, id: &str, level: f64) -> stat_contract::Chart {
        let names = &self.prepared.names;
        let title = self.title(response);
        let mut plot = ChartBuilder::new(
            id,
            ChartKind::Margins,
            Words::new(
                format!("Rata-rata disesuaikan: {}", title.id),
                format!("Adjusted means: {}", title.en),
            ),
            names[0].factor.clone(),
            title,
        );
        let mut add = |name: Words, means: Vec<Estimate>| {
            let values: Vec<f64> = means.iter().map(|mean| mean.value).collect();
            let limits = means.iter().map(|mean| mean.limits(alpha(level)));
            let (lower, upper): (Vec<f64>, Vec<f64>) = limits.unzip();
            let line = Trace::line(name, Positions::Names(&names[0].levels), &values);
            plot.series(line.with_interval(&lower, &upper));
        };
        let across = 0..names[0].levels.len();
        match names.get(1) {
            Some(second) => {
                for (b, name) in second.levels.iter().enumerate() {
                    let means = across.clone();
                    let means = means.filter_map(|a| self.model.cell_mean([a, b], response));
                    add(name.clone(), means.collect());
                }
            }
            None => {
                let means = across.filter_map(|a| self.model.level_mean(0, a, response));
                let name = Words::new(
                    format!("Rata-rata dan IK {level}%"),
                    format!("Mean and {level}% CI"),
                );
                add(name, means.collect());
            }
        }
        plot.build()
    }
}

/// Standard error and limits.
fn estimate_limits(estimate: &Estimate, level: f64) -> [Cell; 3] {
    let reason = no_error();
    let (lower, upper) = estimate.limits(alpha(level));
    let se = if estimate.se > 0.0 {
        estimate.se
    } else {
        f64::NAN
    };
    [se, lower, upper].map(|x| Cell::or(x, &reason))
}

fn add_joint(table: &mut TableBuilder, lead: &[Cell], name: &Words, joint: Option<&Joint>) {
    let reason = w(
        "variabelnya saling bergantung atau lebih banyak daripada derajat bebas galat",
        "the responses depend on each other or outnumber the error degrees of freedom",
    );
    let few = w(
        "derajat bebas galat terlalu sedikit untuk hampiran ini",
        "there are too few error degrees of freedom for this approximation",
    );
    let statistics = [
        (
            w("Jejak Pillai", "Pillai's trace"),
            joint.map(Joint::pillai),
        ),
        (w("Lambda Wilks", "Wilks' lambda"), joint.map(Joint::wilks)),
        (
            w("Jejak Hotelling-Lawley", "Hotelling-Lawley trace"),
            joint.map(Joint::hotelling_lawley),
        ),
        (
            w("Akar terbesar Roy", "Roy's largest root"),
            joint.map(Joint::roy),
        ),
    ];
    for (label, statistic) in statistics {
        let mut line = lead.to_vec();
        line.extend([name.clone().into(), label.into()]);
        match statistic {
            Some(found) => {
                let test = found.test;
                let usable = |x: f64| if test.p.is_nan() { f64::NAN } else { x };
                line.push(found.value.into());
                line.extend(
                    [test.f, test.df1, test.df2, test.p].map(|x| Cell::or(usable(x), &few)),
                );
                line.push(found.eta.into());
                line.push(
                    match found.accuracy {
                        Accuracy::Exact => w("eksak", "exact"),
                        Accuracy::Approximate => w("hampiran", "approximate"),
                        Accuracy::Bound => w("batas atas", "upper bound"),
                    }
                    .into(),
                );
            }
            None => {
                line.extend(vec![Cell::Undefined(reason.clone()); 6]);
                line.push(Cell::Blank);
            }
        }
        table.row(line);
    }
}

/// The names of the variables in each role.
struct Roles<'a> {
    responses: &'a [String],
    factors: Vec<String>,
    covariates: &'a [String],
}

impl<'a> Roles<'a> {
    fn new(request: &'a MethodRequest) -> Self {
        Self {
            responses: request.role(VARIABLES),
            factors: [request.role(GROUP), request.role(SECOND)].concat(),
            covariates: request.role(COVARIATES),
        }
    }
}

/// Fits one model for each split group and each set of responses. A model that the data do not
/// determine becomes a warning, or the error if there is no other.
fn fit_all(
    cx: &RunCx<'_>,
    request: &MethodRequest,
    kind: Kind,
    roles: &Roles<'_>,
    result: &mut MethodResult,
) -> Result<Vec<Fitted>, EngineError> {
    let sets: Vec<&[String]> = if kind == Kind::Manova {
        vec![roles.responses]
    } else {
        roles.responses.chunks(1).collect()
    };
    let design = Design {
        interaction: request.option_bool("interaction") != Some(false),
        slopes: None,
    };
    let groups = groups(cx, result);
    let mut fitted = Vec::new();
    let mut first = None;
    for (index, group) in groups.iter().enumerate() {
        cx.progress((80 * index / groups.len()) as u8, "models");
        let complete = if listwise(request) {
            group.complete(roles.responses)?
        } else {
            vec![true; group.data.n_rows()]
        };
        for responses in &sets {
            let prepared = prepare(
                &cx.data,
                group,
                responses,
                &roles.factors,
                roles.covariates,
                &complete,
            )?;
            match Model::new(&prepared.cases, design, || cx.check_cancelled())? {
                Ok(model) => fitted.push(Fitted {
                    split: group.split.clone(),
                    prepared,
                    model,
                    responses: responses.iter().map(|x| variable(&cx.data, x)).collect(),
                }),
                Err(problem) => {
                    let error = refusal(&problem, &prepared.names);
                    let mut place = vec![Words::same(&responses.join(", "))];
                    place.extend(split_name(&group.split));
                    if let Some(place) = split_name(&place) {
                        result.warn(
                            "W_MODEL_OMITTED",
                            &format!("{}: {}", place.id, error.message_id),
                            &format!("{}: {}", place.en, error.message_en),
                        );
                    }
                    first.get_or_insert(error);
                }
            }
        }
    }
    match first {
        Some(error) if fitted.is_empty() => Err(error),
        _ => Ok(fitted),
    }
}

/// Slopes, and the test that they are the same in all groups. Returns whether a test rejects.
fn add_slopes(
    cx: &RunCx<'_>,
    tables: &mut Tables,
    fit: &Fitted,
    covariates: &[Words],
    level: f64,
) -> Result<bool, EngineError> {
    let mut rejected = false;
    for (index, name) in covariates.iter().enumerate() {
        if let Some(slope) = fit.model.slope(index, 0) {
            let (t, p) = slope.t();
            let [se, lower, upper] = estimate_limits(&slope, level);
            let reason = no_error();
            let mut line = fit.lead(0);
            line.extend([
                name.clone().into(),
                slope.value.into(),
                se,
                Cell::or(t, &reason),
                slope.df.into(),
                Cell::or(p, &reason),
                lower,
                upper,
            ]);
            tables.slopes.row(line);
        }
        let design = Design {
            interaction: false,
            slopes: Some(index),
        };
        let mut line = fit.lead(0);
        line.push(name.clone().into());
        match Model::new(&fit.prepared.cases, design, || cx.check_cancelled())? {
            Ok(model) => {
                if let Some(effect) = model.term(Source::Slopes, Squares::Partial) {
                    let effect = effect.map_err(numerical)?;
                    let test = model.test(&effect, 0);
                    rejected |= test.p < alpha(level);
                    line.extend(variance_cells(
                        effect.sum_of_squares(0),
                        effect.df(),
                        Some((&test, &no_error())),
                    ));
                    line.push(model.df().into());
                }
            }
            Err(_) => {
                let reason = w(
                    "sebuah kelompok memiliki terlalu sedikit nilai kovariat yang berbeda",
                    "a group has too few different values of the covariate",
                );
                line.extend(vec![Cell::Undefined(reason); 6]);
            }
        }
        tables.parallel.row(line);
    }
    Ok(rejected)
}

impl Method for Factorial {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = match self.0 {
            Kind::TwoWay => MethodDescriptor::new(
                "general.anova.twoway",
                "ANOVA dua arah",
                "Two-way analysis of variance",
            )
            .with_description(
                "Menguji pengaruh dua faktor dan interaksinya terhadap rata-rata, juga untuk rancangan \
                 yang tidak seimbang.",
                "Tests the effects of two factors and their interaction on the mean, also for unbalanced \
                 designs.",
            )
            .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
            .with_slot(slot(GROUP, "Faktor pertama", "First factor"))
            .with_slot(slot(SECOND, "Faktor kedua", "Second factor"))
            .with_option(interaction_option())
            .with_option(squares_option())
            .with_option(level_option())
            .with_option(missing_option("pairwise"))
            .with_reference(langsrud())
            .with_reference(searle())
            .with_verification(
                VerificationLevel::Published,
                &["SAS and Stata manuals, 58 patients: types I, II and III; adjusted means"],
            ),
            Kind::Ancova => MethodDescriptor::new(
                "general.anova.ancova",
                "ANCOVA",
                "Analysis of covariance",
            )
            .with_description(
                "Membandingkan rata-rata kelompok setelah disesuaikan dengan kovariat, dan menguji apakah \
                 kemiringan kovariat sama di semua kelompok.",
                "Compares group means adjusted for covariates, and tests whether the slopes of the \
                 covariates are the same in all groups.",
            )
            .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
            .with_slot(slot(GROUP, "Kelompok", "Group"))
            .with_slot(numeric_slot(COVARIATES, "Kovariat", "Covariates"))
            .with_option(squares_option())
            .with_option(level_option())
            .with_option(missing_option("pairwise"))
            .with_reference(searle())
            .with_verification(
                VerificationLevel::Published,
                &["Printed SPSS output (Field): effects, adjusted means and the test of equal slopes"],
            ),
            Kind::Manova => MethodDescriptor::new(
                "general.anova.manova",
                "MANOVA",
                "Multivariate analysis of variance",
            )
            .with_description(
                "Menguji pengaruh satu atau dua faktor terhadap beberapa variabel sekaligus dengan \
                 statistik Pillai, Wilks, Hotelling-Lawley, dan Roy.",
                "Tests the effects of one or two factors on several variables together with the \
                 statistics of Pillai, Wilks, Hotelling-Lawley and Roy.",
            )
            .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables").with_count(2, None))
            .with_slot(slot(GROUP, "Faktor pertama", "First factor"))
            .with_slot(slot(SECOND, "Faktor kedua", "Second factor").optional())
            .with_option(interaction_option())
            .with_option(squares_option())
            .with_option(level_option())
            .with_reference(
                Reference::new(
                    "pillai_1955",
                    "Pillai, K. C. S. (1955). Some new test criteria in multivariate analysis. Annals of \
                     Mathematical Statistics, 26(1), 117-121.",
                    "Statistik dari akar karakteristik dan sebarannya.",
                    "Criteria from the characteristic roots and their distributions.",
                )
                .with_doi("10.1214/aoms/1177728599")
                .verified(),
            )
            .with_verification(
                VerificationLevel::Published,
                &["Stata manual, manova: coated fabrics; SAS output for pottery"],
            ),
        };
        descriptor
            .with_profiles(&PROFILES)
            .with_option(charts_option())
            .with_reference(olejnik_algina())
            .with_reference(steiger())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let roles = Roles::new(request);
        let mut report = check_numeric(cx, roles.responses, VARIABLES);
        if !roles.covariates.is_empty() {
            for issue in check_numeric(cx, roles.covariates, COVARIATES).issues {
                report.push(issue);
            }
        }
        let mut cells = 1;
        for (key, names) in [(GROUP, request.role(GROUP)), (SECOND, request.role(SECOND))] {
            for name in names {
                check_categories(&cx.data, key, name, LEVELS, &mut report);
                if let Some(column) = cx.data.column(name) {
                    cells *= column.categorical().levels.len();
                }
                for other in roles.responses.iter().chain(roles.covariates) {
                    check_different(key, std::slice::from_ref(other), names, &mut report);
                }
            }
        }
        for name in roles.covariates {
            for other in roles.responses {
                check_different(
                    COVARIATES,
                    std::slice::from_ref(name),
                    std::slice::from_ref(other),
                    &mut report,
                );
            }
        }
        if let [first, second] = roles.factors.as_slice() {
            check_different(
                SECOND,
                std::slice::from_ref(first),
                std::slice::from_ref(second),
                &mut report,
            );
            if cells > CELLS {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!("Kedua faktor memiliki {cells} kombinasi; paling banyak {CELLS}."),
                        format!("The two factors have {cells} combinations; at most {CELLS} are possible."),
                    )
                    .with_slot(SECOND),
                );
            }
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let cx = &*cx;
        let level = level(request);
        let (squares, kind) = squares(request);
        let roles = Roles::new(request);
        let covariates: Vec<Words> = roles
            .covariates
            .iter()
            .map(|name| variable(&cx.data, name))
            .collect();
        let mut result = result_of(self.descriptor());
        let models = fit_all(cx, request, self.0, &roles, &mut result)?;

        let each = || {
            models
                .iter()
                .flat_map(|fit| (0..fit.responses.len()).map(move |response| (fit, response)))
        };
        let errors = || each().map(|(fit, response)| fit.model.error(response) / fit.model.df());
        let decimals = Decimals {
            scale: decimals_for(errors().map(f64::sqrt)),
            square: decimals_for(errors()),
        };
        let mut tables = Tables::new(&cx.data, level, kind, decimals);
        let (mut uneven, mut unequal_slopes) = (false, false);
        for fit in &models {
            cx.check_cancelled()?;
            let effects = fit.effects(squares, &covariates)?;
            if self.0 == Kind::Manova {
                let lead = split_cells(&fit.split);
                for (name, effect) in &effects {
                    let joint = fit.model.joint(effect).map_err(numerical)?;
                    add_joint(&mut tables.joint, &lead, name, joint.as_ref());
                }
            }
            for response in 0..fit.responses.len() {
                fit.add_effects(&mut tables, &effects, response, level);
                fit.add_means(&mut tables, response, level);
            }
            if fit.prepared.names.len() > 1 {
                let sizes: Vec<f64> = fit.cells(0).iter().map(|cell| cell.2.n()).collect();
                uneven |= sizes.iter().any(|n| (n - sizes[0]).abs() > 1e-9 * sizes[0]);
            }
            if self.0 == Kind::Ancova {
                unequal_slopes |= add_slopes(cx, &mut tables, fit, &covariates, level)?;
            }
        }
        if uneven {
            result.warn(
                "W_UNBALANCED",
                "Jumlah kasus tidak sama di semua kombinasi, sehingga hasilnya bergantung pada jenis \
                 jumlah kuadrat.",
                "The combinations have different numbers of cases, so the results depend on the type of \
                 the sums of squares.",
            );
        }
        if unequal_slopes {
            result.warn(
                "W_UNEQUAL_SLOPES",
                "Kemiringan kovariat berbeda antarkelompok. Selisih rata-rata yang disesuaikan bergantung \
                 pada nilai kovariat, jadi tafsirkan dengan hati-hati.",
                "The slopes of a covariate differ between the groups. The differences of adjusted means \
                 depend on the value of the covariate, so interpret them with care.",
            );
        }

        result.push(tables.fit.build());
        if self.0 == Kind::Manova {
            result.push(tables.joint.build());
        }
        result.push(tables.effects.build());
        if self.0 == Kind::Ancova {
            result.push(tables.slopes.build());
            result.push(tables.parallel.build());
        }
        result.push(tables.means.build());
        result.push(tables.cells.build());
        if request.option_bool("charts") != Some(false) {
            if each().count() > CHARTS {
                result.warn(
                    "W_CHARTS_OMITTED",
                    &format!("Grafik hanya dibuat untuk paling banyak {CHARTS} model."),
                    &format!("Charts are only made for at most {CHARTS} models."),
                );
            } else {
                for (index, (fit, response)) in each().enumerate() {
                    result.push(fit.chart(response, &format!("means_{}", index + 1), level));
                }
            }
        }
        Ok(result)
    }
}
