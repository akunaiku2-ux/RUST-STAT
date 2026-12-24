use proptest::prelude::*;
use serde_json::{Value, json};
use stat_contract::{Align, Block, ChartKind, ColumnFormat, Table};
use stat_report::{
    Cell, ChartBuilder, Column, ModelBuilder, Positions, TableBuilder, Trace, Words, decimals_for,
    paragraph,
};

fn words(en: &str) -> Words {
    Words::new(format!("id {en}"), en.to_string())
}

fn descriptives() -> TableBuilder {
    TableBuilder::new("descriptives", words("Descriptive statistics"))
        .column(Column::text("variable", words("Variable")))
        .column(Column::int("n", words("N")))
        .column(Column::num("mean", words("Mean"), 2))
        .column(Column::num("skewness", words("Skewness"), 2))
        .column(Column::num("kurtosis", words("Kurtosis"), 2))
}

#[test]
fn a_table_keeps_full_precision_and_describes_its_columns() {
    let mut builder = descriptives().column(Column::p("p", words("p")));
    let third = 1.0 / 3.0;
    builder.row(vec![
        Cell::name("height"),
        12_usize.into(),
        third.into(),
        (-0.0).into(),
        Cell::Blank,
        1e-300.into(),
    ]);
    let table = builder.build();
    assert_eq!(table.id, "descriptives");
    assert_eq!(table.title, "Descriptive statistics");
    let formats: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.format, c.decimals))
        .collect();
    let num = (ColumnFormat::Num, Some(2));
    assert_eq!(
        formats,
        [
            (ColumnFormat::Text, None),
            (ColumnFormat::Int, None),
            num,
            num,
            num,
            (ColumnFormat::P, Some(3)),
        ]
    );
    assert_eq!(table.columns[0].align, Align::Left);
    let row = json!(["height", 12.0, third, 0.0, null, 1e-300]);
    assert_eq!(Value::from(table.rows[0].clone()), row);
    // A negative zero would be printed as "-0.00".
    let zero = table.rows[0][3].as_f64().expect("a number");
    assert!(zero.is_sign_positive());
    // The cell is blank on purpose and needs no reason.
    assert_eq!(table.notes, [] as [&str; 0]);
}

#[test]
fn weighted_counts_with_a_fraction_are_not_shown_as_integers() {
    let mut builder = descriptives();
    for (name, n) in [("a", 3.0), ("b", 2.5)] {
        builder.row(vec![
            Cell::name(name),
            n.into(),
            Cell::Blank,
            Cell::Blank,
            Cell::Blank,
        ]);
    }
    let table = builder.build();
    let column = &table.columns[1];
    assert_eq!(
        (column.format, column.decimals),
        (ColumnFormat::Num, Some(2))
    );
}

#[test]
fn notes_name_the_empty_cells_and_follow_the_order_of_apa_style() {
    let constant = words("the variable is constant");
    let mut builder = descriptives();
    builder.probability_note(words("p values are two-sided."));
    builder.row(vec![
        Cell::name("height"),
        9_usize.into(),
        1.0.into(),
        0.5.into(),
        0.25.into(),
    ]);
    builder.row(vec![
        Cell::name("site"),
        9_usize.into(),
        f64::INFINITY.into(),
        Cell::or(f64::NAN, &constant),
        Cell::or(f64::NAN, &constant),
    ]);
    builder.row(vec![
        words("Total").into(),
        9_usize.into(),
        1.0.into(),
        f64::NAN.into(),
        Cell::or(2.0, &constant),
    ]);
    builder.note(words("Quantiles use rule 7."));
    let table = builder.build();
    assert_eq!(
        table.notes,
        [
            "Quantiles use rule 7.",
            "Mean (site): infinite.",
            "Skewness, Kurtosis (site): the variable is constant.",
            "Skewness (Total): not defined for these data.",
            "p values are two-sided.",
        ]
    );
    assert_eq!(table.rows[2][4], json!(2.0));
}

#[test]
fn a_long_list_of_rows_is_counted() {
    let mut builder = TableBuilder::new("t", words("T"))
        .column(Column::num("x", words("X"), 2))
        .column(Column::num("y", words("Y"), 2));
    for row in 0..9 {
        let x = if row == 4 { 1.0 } else { f64::NAN };
        builder.row(vec![x.into(), f64::NAN.into()]);
    }
    assert_eq!(
        builder.build().notes,
        [
            "X (#1, #2, #3, #4, #6, +3 more rows): not defined for these data.",
            // Every row is empty, so the note names none.
            "Y: not defined for these data.",
        ]
    );
}

fn single(column: Column, cell: Cell) -> Table {
    let mut builder = TableBuilder::new("t", words("T")).column(column);
    builder.row(vec![cell]);
    builder.build()
}

#[test]
#[should_panic(expected = "in column `p`")]
fn a_probability_above_one_is_refused() {
    single(Column::p("p", words("p")), 1.5.into());
}

#[test]
#[should_panic(expected = "in column `n`")]
fn words_among_counts_are_refused() {
    single(Column::int("n", words("N")), Cell::name("many"));
}

#[test]
#[should_panic(expected = "cells in row 0")]
fn a_short_row_is_refused() {
    let mut builder = descriptives();
    builder.row(vec![Cell::name("height")]);
    builder.build();
}

#[test]
#[should_panic(expected = "two columns `mean`")]
fn a_repeated_key_is_refused() {
    descriptives()
        .column(Column::num("mean", words("Mean"), 2))
        .build();
}

#[test]
fn decimals_follow_the_smallest_spread() {
    assert_eq!(decimals_for([]), 2);
    assert_eq!(decimals_for([0.0, f64::NAN]), 2);
    // Birth weight in grams and kilograms, the example of Cole (2015).
    assert_eq!(decimals_for([570.0]), 2);
    assert_eq!(decimals_for([0.57]), 2);
    assert_eq!(decimals_for([12.0, 0.0004]), 5);
    assert_eq!(decimals_for([1e-200]), 12);
}

#[test]
fn charts_check_lengths_and_explain_gaps() {
    let mut chart = ChartBuilder::new(
        "fit",
        ChartKind::Residuals,
        words("Fit"),
        words("x"),
        words("y"),
    );
    let x = [0.0, 1.0, f64::NAN, 3.0];
    let y = [1.0, f64::INFINITY, 2.0, -0.0];
    let zero = [0.0; 4];
    chart.series(Trace::points(words("data"), Positions::Numbers(&x), &y).with_interval(&zero, &y));
    let names = [words("a"), words("b")];
    let names = Positions::Names(&names);
    chart.series(Trace::band(words("band"), names, &[0.0, 1.0], &[1.0, 2.0]));
    chart.series(Trace::bars(words("bars"), names, &[0.0, 1.0]));
    chart.horizontal(0.0, words("zero"));
    chart.vertical(2.0, words("start"));
    let chart = chart.build();
    assert_eq!(chart.x_axis.label, "x");
    assert_eq!(chart.series[0].y, [Some(1.0), None, Some(2.0), Some(0.0)]);
    assert_eq!(chart.series[0].hi[1], None);
    assert_eq!(chart.series[1].x, [json!("a"), json!("b")]);
    assert_eq!(chart.series[1].y, [] as [Option<f64>; 0]);
    assert_eq!(
        chart.annotations,
        [
            json!({"type": "note", "text": "data: 2 of 4 points are not defined and not drawn."}),
            json!({"type": "hline", "y": 0.0, "label": "zero"}),
            json!({"type": "vline", "x": 2.0, "label": "start"}),
        ]
    );
}

#[test]
fn names_on_the_axis_are_translated_but_data_are_not() {
    let mut chart = ChartBuilder::new("c", ChartKind::Generic, words("t"), words("x"), words("y"));
    let names = [Words::new("Semua kasus", "All cases"), Words::same("Aceh")];
    chart.series(Trace::points(
        words("p"),
        Positions::Names(&names),
        &[1.0, 2.0],
    ));
    let chart = chart.build();
    assert_eq!(chart.series[0].x, [json!("All cases"), json!("Aceh")]);
    let translated = chart.text_id.get("/series/0/x/0");
    assert_eq!(translated.map(String::as_str), Some("Semua kasus"));
    assert!(!chart.text_id.contains_key("/series/0/x/1"));
}

/// Series that share categories still share them after the translation. The application translates
/// first and aligns afterwards; `translate` stands in for it.
#[test]
fn series_stay_aligned_after_translation() {
    let translate = |chart: &stat_contract::Chart, series: usize| -> Vec<Value> {
        let positions = chart.series[series].x.iter().enumerate();
        let shown = positions.map(|(index, at)| {
            let pointer = format!("/series/{series}/x/{index}");
            match (at, chart.text_id.get(&pointer)) {
                (Value::String(_), Some(text)) => json!(text),
                _ => at.clone(),
            }
        });
        shown.collect()
    };
    let mut chart = ChartBuilder::new("c", ChartKind::Generic, words("t"), words("x"), words("y"));
    let (all, city) = (Words::new("Semua kasus", "All cases"), Words::same("Aceh"));
    let (one, other) = ([city.clone(), all.clone()], [all, city]);
    chart.series(Trace::points(
        words("a"),
        Positions::Names(&one),
        &[1.0, 2.0],
    ));
    chart.series(Trace::points(
        words("b"),
        Positions::Names(&other),
        &[2.0, 1.0],
    ));
    let numbers = [1.5, f64::NAN];
    chart.series(Trace::points(
        words("c"),
        Positions::Numbers(&numbers),
        &[1.0, 2.0],
    ));
    let chart = chart.build();
    assert_eq!(translate(&chart, 0), [json!("Aceh"), json!("Semua kasus")]);
    assert_eq!(translate(&chart, 1), [json!("Semua kasus"), json!("Aceh")]);
    assert_eq!(translate(&chart, 2), [json!(1.5), Value::Null]);
    let places: Vec<&str> = chart
        .text_id
        .keys()
        .map(String::as_str)
        .filter(|key| key.contains("/x/"))
        .collect();
    assert_eq!(places, ["/series/0/x/1", "/series/1/x/0"]);
}

#[test]
#[should_panic(expected = "has 2 positions and 1 values of `y`")]
fn a_series_with_missing_coordinates_is_refused() {
    let (id, label) = ("c", words("x"));
    let mut chart = ChartBuilder::new(id, ChartKind::Generic, label.clone(), label.clone(), label);
    let line = Trace::line(words("s"), Positions::Numbers(&[1.0, 2.0]), &[1.0]);
    chart.series(line);
}

#[test]
fn a_model_explains_missing_statistics() {
    let mut model = ModelBuilder::new("pls");
    model.node("trust", "r2", 0.4);
    model.edge("trust", "loyalty", "beta", 0.3);
    model.edge("trust", "loyalty", "t", f64::NAN);
    model.flag("converged", true);
    let model = model.build();
    assert_eq!(model.node_stats["trust"]["r2"], Some(0.4));
    assert_eq!(model.edge_stats["trust->loyalty"]["beta"], Some(0.3));
    assert_eq!(model.edge_stats["trust->loyalty"]["t"], None);
    assert_eq!(
        Value::Object(model.flags),
        json!({"converged": true, "notes": ["t (trust->loyalty): not defined for these data."]})
    );
}

#[test]
fn a_paragraph_is_a_text_block() {
    let text = paragraph("summary", words("**No** difference."));
    assert_eq!(
        (text.id.as_str(), text.markdown.as_str()),
        ("summary", "**No** difference.")
    );
}

fn cell() -> impl Strategy<Value = f64> {
    prop_oneof![
        3 => any::<f64>().prop_filter("finite", |x| x.is_finite()),
        1 => Just(f64::NAN),
        1 => Just(f64::INFINITY),
        1 => Just(f64::NEG_INFINITY),
    ]
}

/// Every pointer leads to a text, and the texts from the data have none.
#[track_caller]
fn assert_translations(block: impl Into<Block>, expected: &[(&str, &str)]) {
    let block = serde_json::to_value(block.into()).expect("a JSON object");
    let translations = block["text_id"].as_object().expect("translations");
    let found: Vec<(&str, &str)> = translations
        .iter()
        .map(|(pointer, text)| {
            assert!(
                block.pointer(pointer).is_some_and(Value::is_string),
                "{pointer}"
            );
            (pointer.as_str(), text.as_str().expect("a text"))
        })
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn tables_carry_both_languages() {
    let mut builder = TableBuilder::new("t", words("Table"))
        .column(Column::text("name", Words::same("sex")))
        .column(Column::num("r", words("Correlation"), 2).bounded());
    builder.row(vec![
        Cell::name("height"),
        Cell::or(f64::NAN, &words("no pairs")),
    ]);
    builder.row(vec![words("Total").into(), 0.5.into()]);
    builder.note(words("General."));
    builder.probability_note(words("Two-sided."));
    let table = builder.build();
    assert!(table.columns[1].bounded && !table.columns[0].bounded);
    assert_translations(
        table,
        &[
            ("/columns/1/label", "id Correlation"),
            ("/notes/0", "id General."),
            ("/notes/1", "id Correlation (height): id no pairs."),
            ("/notes/2", "id Two-sided."),
            ("/rows/1/0", "id Total"),
            ("/title", "id Table"),
        ],
    );
}

#[test]
fn blocks_without_translations_have_no_map() {
    let mut builder =
        TableBuilder::new("t", Words::same("R²")).column(Column::text("x", Words::same("x")));
    builder.row(vec![Cell::name("a")]);
    let value = serde_json::to_value(builder.build()).expect("a JSON object");
    assert!(value.get("text_id").is_none());
    assert!(value["columns"][0].get("bounded").is_none());
}

#[test]
#[should_panic(expected = "in column `r`")]
fn a_bounded_column_refuses_larger_numbers() {
    let mut builder =
        TableBuilder::new("t", words("T")).column(Column::num("r", words("r"), 2).bounded());
    builder.row(vec![1.5.into()]);
    builder.build();
}

#[test]
fn charts_texts_and_models_carry_both_languages() {
    let mut chart = ChartBuilder::new(
        "c",
        ChartKind::Generic,
        words("Fit"),
        Words::same("age"),
        words("y"),
    );
    chart.horizontal(0.0, words("zero"));
    chart.series(Trace::points(
        Words::same("men"),
        Positions::Numbers(&[1.0]),
        &[1.0],
    ));
    chart.series(Trace::points(
        words("all"),
        Positions::Numbers(&[1.0]),
        &[f64::NAN],
    ));
    chart.vertical(1.0, words("start"));
    assert_translations(
        chart.build(),
        &[
            ("/annotations/0/label", "id zero"),
            (
                "/annotations/1/text",
                "id all: 1 dari 1 titik tidak terdefinisi dan tidak digambar.",
            ),
            ("/annotations/2/label", "id start"),
            ("/series/1/name", "id all"),
            ("/title", "id Fit"),
            ("/y_axis/label", "id y"),
        ],
    );
    assert_translations(paragraph("p", words("Text")), &[("/markdown", "id Text")]);
    let mut model = ModelBuilder::new("m");
    model.node("trust", "r2", f64::NAN);
    assert_translations(
        model.build(),
        &[(
            "/flags/notes/0",
            "r2 (trust): tidak terdefinisi untuk data ini.",
        )],
    );
}

proptest! {
    /// Numbers arrive unchanged, and each empty cell is explained by a note with its column.
    #[test]
    fn every_empty_cell_has_a_reason(rows in prop::collection::vec([cell(), cell(), cell()], 0..12)) {
        let mut builder = TableBuilder::new("t", words("T"));
        for label in ["A", "B", "C"] {
            builder = builder.column(Column::num(label, words(label), 2));
        }
        for row in &rows {
            builder.row(row.iter().map(|&x| x.into()).collect());
        }
        let table = builder.build();
        for (index, label) in ["A", "B", "C"].into_iter().enumerate() {
            let named = table.notes.iter().any(|note| {
                note.split([':', '(']).next().is_some_and(|head| head.contains(label))
            });
            let empty = rows.iter().any(|row| !row[index].is_finite());
            prop_assert_eq!(named, empty);
            for (row, cells) in rows.iter().zip(&table.rows) {
                let expected = row[index].is_finite().then_some(row[index]);
                prop_assert_eq!(cells[index].as_f64(), expected);
            }
        }
    }
}
