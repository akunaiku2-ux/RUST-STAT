//! `general.anova`. Specification: `docs/literature/anova.md`.

mod contrasts;
pub mod crossed;
mod factorial;
mod nway;
mod oneway;
mod repeated;
mod welch_oneway;
pub mod variation;

use stat_contract::{Profile, Reference};
use stat_data::method::MethodRegistry;
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::frame::w;
use factorial::{Factorial, Kind};
use variation::Test;

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(oneway::OneWayAnova);
    registry.register(Factorial(Kind::TwoWay));
    registry.register(Factorial(Kind::Ancova));
    registry.register(Factorial(Kind::Manova));
    registry.register(welch_oneway::WelchOneWay);
    registry.register(repeated::RepeatedMeasures);
    registry.register(repeated::MixedDesign);
    registry.register(nway::NwayFactorial);
    registry.register(contrasts::PlannedContrasts);
    registry.register(contrasts::PolynomialTrend);
}

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// The most charts of means.
const CHARTS: usize = 12;

/// Adds the columns of a table of variance; [`variance_cells`] fills them.
fn variance_columns(table: TableBuilder, decimals: u32) -> TableBuilder {
    table
        .column(Column::num(
            "ss",
            w("Jumlah kuadrat", "Sum of squares"),
            decimals,
        ))
        .column(Column::int("df", w("db", "df")))
        .column(Column::num(
            "ms",
            w("Rata-rata kuadrat", "Mean square"),
            decimals,
        ))
        .column(Column::num("f", w("F", "F"), 3))
        .column(Column::p("p", w("p", "p")))
}

/// An effect with its test, or the error or the total without one.
fn variance_cells(ss: f64, df: f64, test: Option<(&Test, &Words)>) -> [Cell; 5] {
    let (f, p) = match test {
        Some((test, reason)) => (Cell::or(test.f, reason), Cell::or(test.p, reason)),
        None => (Cell::Blank, Cell::Blank),
    };
    [ss.into(), df.into(), (ss / df).into(), f, p]
}

pub(crate) fn no_error() -> Words {
    w(
        "tidak ada variasi di dalam kelompok",
        "there is no variation within the groups",
    )
}

fn steiger() -> Reference {
    Reference::new(
        "steiger_2004",
        "Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests of close \
         fit in the analysis of variance and contrast analysis. Psychological Methods, 9(2), 164-182.",
        "Interval ukuran efek dari distribusi F nonsentral.",
        "Intervals of effect sizes from the noncentral F distribution.",
    )
    .with_doi("10.1037/1082-989X.9.2.164")
    .verified()
}

fn olejnik_algina() -> Reference {
    Reference::new(
        "olejnik_algina_2003",
        "Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: Measures of \
         effect size for some common research designs. Psychological Methods, 8(4), 434-447.",
        "Eta kuadrat parsial dan omega kuadrat parsial.",
        "Partial eta squared and partial omega squared.",
    )
    .with_doi("10.1037/1082-989X.8.4.434")
    .verified()
}
