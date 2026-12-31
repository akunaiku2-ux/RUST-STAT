//! `script.run`: execute a subset of Stata, SPSS or EViews scripts over the
//! input dataset. The transpiler and interpreter live in `stat-lang`;
//! specification: `docs/literature/script-run.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    Reference, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_lang::{CommandOutput, Dialect};
use stat_math::distribution::StudentT;
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::frame::{result_of, w};

const PROFILES_STATA: [Profile; 2] = [Profile::Neutral, Profile::Stata];
const PROFILES_SPSS: [Profile; 2] = [Profile::Neutral, Profile::Spss];
const PROFILES_EIEWS: [Profile; 2] = [Profile::Neutral, Profile::Eviews];

fn invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

fn num_cell(value: f64, undefined: &Words) -> Cell {
    if value.is_finite() {
        Cell::Number(value)
    } else {
        Cell::Undefined(undefined.clone())
    }
}

fn p_value(t: f64, df: f64) -> f64 {
    StudentT::new(df).map_or(f64::NAN, |law| law.two_sided(t))
}

struct ScriptMethod {
    dialect: Dialect,
}

impl ScriptMethod {
    fn map_error(&self, error: stat_lang::LangError) -> EngineError {
        if error.line == 0 {
            invalid(&error.message_id, &error.message_en)
        } else {
            invalid(
                &format!("baris {}: {}", error.line, error.message_id),
                &format!("line {}: {}", error.line, error.message_en),
            )
        }
    }

    fn constant_term(&self) -> &'static str {
        match self.dialect {
            Dialect::Stata => "_cons",
            Dialect::Spss => "(Constant)",
            Dialect::Eviews => "c",
        }
    }
}

impl Method for ScriptMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let (id, title_id, title_en, desc_id, desc_en, profiles, reference, source) =
            match self.dialect {
                Dialect::Stata => (
                    "script.run.stata",
                    "Jalankan skrip Stata",
                    "Run a Stata script",
                    "Menjalankan subset perintah Stata atas dataset masukan dan melaporkan tabel ringkasan, regresi, uji-t, dan korelasi yang dihasilkan skrip.",
                    "Runs a subset of Stata commands over the input dataset and reports the summary, regression, t-test and correlation tables produced by the script.",
                    &PROFILES_STATA[..],
                    Reference::new(
                        "stata_manual",
                        "StataCorp LP. (2023). Stata 18 programming reference manual. College Station, TX: StataCorp LLC.",
                        "Sintaks perintah subset Stata (.do) yang didukung.",
                        "Syntax of the supported Stata (.do) command subset.",
                    ),
                    "Direct implementation of the documented Stata subset on a synthetic anchor (n=12): the regression and the pooled t-test were recomputed with statsmodels 0.15.0 and SciPy; see docs/literature/script-run.md",
                ),
                Dialect::Spss => (
                    "script.run.spss",
                    "Jalankan skrip SPSS",
                    "Run an SPSS script",
                    "Menjalankan subset perintah SPSS atas dataset masukan dan melaporkan tabel ringkasan, regresi, dan uji-t yang dihasilkan skrip.",
                    "Runs a subset of SPSS commands over the input dataset and reports the summary, regression and t-test tables produced by the script.",
                    &PROFILES_SPSS[..],
                    Reference::new(
                        "spss_manual",
                        "IBM Corp. IBM SPSS Statistics base programming reference guide. Armonk, NY: IBM Corp.",
                        "Sintaks perintah subset SPSS (.sps) yang didukung.",
                        "Syntax of the supported SPSS (.sps) command subset.",
                    ),
                    "Direct implementation of the documented SPSS subset on a synthetic anchor (n=12): the regression and the pooled t-test were recomputed with statsmodels 0.15.0 and SciPy; see docs/literature/script-run.md",
                ),
                Dialect::Eviews => (
                    "script.run.eviews",
                    "Jalankan skrip EViews",
                    "Run an EViews program",
                    "Menjalankan subset perintah program EViews atas dataset masukan dan melaporkan regresi dan skalar yang dihasilkan program.",
                    "Runs a subset of EViews program commands over the input dataset and reports the regression and scalar results produced by the program.",
                    &PROFILES_EIEWS[..],
                    Reference::new(
                        "eviews_manual",
                        "IHS Markit. EViews 13 user's guide. Irvine, CA: IHS Markit.",
                        "Sintaks perintah subset EViews (.prg) yang didukung.",
                        "Syntax of the supported EViews (.prg) command subset.",
                    ),
                    "Direct implementation of the documented EViews subset on a synthetic anchor (n=12): the regression on the sample rows was recomputed with statsmodels 0.15.0; see docs/literature/script-run.md",
                ),
            };
        MethodDescriptor::new(id, title_id, title_en)
            .with_profiles(profiles)
            .with_description(desc_id, desc_en)
            .with_option(OptionSpec::text(
                "script",
                "Skrip",
                "Script",
                "",
            ))
            .with_verification(VerificationLevel::Published, &[source])
            .with_reference(reference)
    }

    fn validate(&self, cx: &ValidateCx<'_>, _request: &MethodRequest) -> ValidationReport {
        crate::econ_ts::validate_unweighted(cx)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let script = request.option_str("script").unwrap_or_default();
        if script.trim().is_empty() {
            return Err(invalid(
                "Skrip kosong: isi opsi skrip terlebih dahulu.",
                "Empty script: fill in the script option first.",
            ));
        }
        let program = stat_lang::parse_program(script, self.dialect).map_err(|e| self.map_error(e))?;
        if program.stmts.is_empty() {
            return Err(invalid(
                "Skrip kosong: isi opsi skrip terlebih dahulu.",
                "Empty script: fill in the script option first.",
            ));
        }
        cx.check_cancelled()?;
        let mut columns: Vec<(String, Vec<f64>)> = Vec::new();
        let mut skipped: Vec<String> = Vec::new();
        for column in cx.data.columns() {
            match column.numeric() {
                Some(values) => columns.push((column.name().to_string(), values.into_owned())),
                None => skipped.push(column.name().to_string()),
            }
        }
        if columns.is_empty() {
            return Err(invalid(
                "Dataset tidak memiliki kolom numerik untuk dijalankan skrip.",
                "The dataset has no numeric columns to run the script on.",
            ));
        }
        if !skipped.is_empty() {
            result.warn(
                "W_SCRIPT_COLUMNS_SKIPPED",
                &format!(
                    "Kolom nonnumerik dilewati karena skrip hanya bekerja pada angka: {}.",
                    skipped.join(", ")
                ),
                &format!(
                    "Non-numeric columns were skipped because scripts work on numbers only: {}.",
                    skipped.join(", ")
                ),
            );
        }
        let mut table =
            stat_lang::Table::from_columns(columns).map_err(|e| self.map_error(e))?;
        let outcome = stat_lang::execute(&mut table, &program, self.dialect, &|| {
            cx.check_cancelled().is_err()
        })
        .map_err(|e| self.map_error(e))?;

        let undefined = w(
            "data tidak menentukan nilai ini",
            "the data do not determine this value",
        );
        let mut summary = TableBuilder::new("summary", w("Ringkasan variabel", "Variable summary"))
            .column(Column::text("variable", w("Variabel", "Variable")))
            .column(Column::num("n", w("n", "n"), 0))
            .column(Column::num("mean", w("Rerata", "Mean"), 10))
            .column(Column::num("sd", w("Simpangan baku", "Std. dev."), 10))
            .column(Column::num("min", w("Minimum", "Minimum"), 10))
            .column(Column::num("max", w("Maksimum", "Maximum"), 10));
        let mut regression = TableBuilder::new("regression", w("Regresi", "Regression"))
            .column(Column::text("model", w("Model", "Model")))
            .column(Column::text("term", w("Istilah", "Term")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("t", w("t", "t"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let mut ttest = TableBuilder::new("ttest", w("Uji-t dua sampel", "Two-sample t-test"))
            .column(Column::text("variable", w("Variabel", "Variable")))
            .column(Column::text("statistic", w("Statistik", "Statistic")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        let mut correlation =
            TableBuilder::new("correlation", w("Korelasi", "Correlation"))
                .column(Column::text("row_variable", w("Variabel baris", "Row variable")))
                .column(Column::text("column_variable", w("Variabel kolom", "Column variable")))
                .column(
                    Column::num("correlation", w("Korelasi", "Correlation"), 10).bounded(),
                );
        let (mut has_summary, mut has_regression, mut has_ttest, mut has_correlation) =
            (false, false, false, false);
        for output in &outcome.outputs {
            match output {
                CommandOutput::Summary(rows) => {
                    for row in rows {
                        has_summary = true;
                        summary.row(vec![
                            Cell::Words(Words::same(&row.variable)),
                            Cell::Number(row.n as f64),
                            num_cell(row.mean, &undefined),
                            num_cell(row.sd, &undefined),
                            num_cell(row.min, &undefined),
                            num_cell(row.max, &undefined),
                        ]);
                    }
                }
                CommandOutput::Regression(reg) => {
                    let model = if reg.constant {
                        let mut text = format!("{} ~ 1", reg.dependent);
                        for x in &reg.regressors {
                            text.push_str(&format!(" + {x}"));
                        }
                        text
                    } else {
                        format!("{} ~ {}", reg.dependent, reg.regressors.join(" + "))
                    };
                    let mut terms: Vec<String> = Vec::new();
                    if reg.constant {
                        terms.push(self.constant_term().to_string());
                    }
                    terms.extend(reg.regressors.iter().cloned());
                    for (i, term) in terms.iter().enumerate() {
                        has_regression = true;
                        regression.row(vec![
                            Cell::Words(Words::same(&model)),
                            Cell::Words(Words::same(term)),
                            num_cell(reg.estimate[i], &undefined),
                            num_cell(reg.se[i], &undefined),
                            num_cell(reg.t[i], &undefined),
                            num_cell(p_value(reg.t[i], reg.df), &undefined),
                        ]);
                    }
                }
                CommandOutput::TTest(test) => {
                    has_ttest = true;
                    let rows: [(String, f64); 9] = [
                        (
                            format!("n where {} = {}", test.by, test.level0),
                            test.n0 as f64,
                        ),
                        (
                            format!("mean where {} = {}", test.by, test.level0),
                            test.mean0,
                        ),
                        (
                            format!("n where {} = {}", test.by, test.level1),
                            test.n1 as f64,
                        ),
                        (
                            format!("mean where {} = {}", test.by, test.level1),
                            test.mean1,
                        ),
                        ("difference".to_string(), test.difference),
                        ("se_difference".to_string(), test.se),
                        ("t".to_string(), test.t),
                        ("df".to_string(), test.df),
                        ("p".to_string(), p_value(test.t, test.df)),
                    ];
                    for (statistic, value) in rows {
                        ttest.row(vec![
                            Cell::Words(Words::same(&test.variable)),
                            Cell::Words(Words::same(&statistic)),
                            num_cell(value, &undefined),
                        ]);
                    }
                }
                CommandOutput::Correlation(corr) => {
                    for (i, row_name) in corr.vars.iter().enumerate() {
                        for (j, col_name) in corr.vars.iter().enumerate() {
                            has_correlation = true;
                            correlation.row(vec![
                                Cell::Words(Words::same(row_name)),
                                Cell::Words(Words::same(col_name)),
                                num_cell(corr.values[i][j], &undefined),
                            ]);
                        }
                    }
                }
            }
        }
        if has_summary {
            result.push(summary.build());
        }
        if has_regression {
            result.push(regression.build());
        }
        if has_ttest {
            result.push(ttest.build());
        }
        if has_correlation {
            result.push(correlation.build());
        }

        let mut dataset_table = TableBuilder::new("dataset", w("Dataset hasil", "Resulting dataset"))
            .column(Column::text("variable", w("Variabel", "Variable")))
            .column(Column::num("observations", w("Observasi", "Observations"), 0))
            .column(Column::num("missing", w("Hilang", "Missing"), 0));
        for name in table.names() {
            let col = table.column(name).unwrap_or(&[]);
            let missing = col.iter().filter(|v| v.is_nan()).count();
            dataset_table.row(vec![
                Cell::Words(Words::same(name)),
                Cell::Number(table.n_rows() as f64),
                Cell::Number(missing as f64),
            ]);
        }
        result.push(dataset_table.build());

        if !outcome.scalars.is_empty() {
            let mut scalars = TableBuilder::new("scalars", w("Skalar", "Scalars"))
                .column(Column::text("scalar", w("Skalar", "Scalar")))
                .column(Column::num("value", w("Nilai", "Value"), 10));
            for (name, value) in &outcome.scalars {
                scalars.row(vec![
                    Cell::Words(Words::same(name)),
                    num_cell(*value, &undefined),
                ]);
            }
            result.push(scalars.build());
        }
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(ScriptMethod {
        dialect: Dialect::Stata,
    });
    registry.register(ScriptMethod {
        dialect: Dialect::Spss,
    });
    registry.register(ScriptMethod {
        dialect: Dialect::Eviews,
    });
}
