//! Charts with checked series.
//!
//! Annotations have the shapes of `docs/agent/INTERFACE_METHODS.md`:
//! `{"type": "hline", "y", "label"}`, `{"type": "vline", "x", "label"}` and `{"type": "note", "text"}`.

use serde_json::{Value, json};
use stat_contract::{Axis, Chart, ChartKind, Series, SeriesKind, TextId};

use crate::Words;

/// Where the points of a series lie on the horizontal axis.
#[derive(Debug, Clone, Copy)]
pub enum Positions<'a> {
    Numbers(&'a [f64]),
    /// Categories or dates.
    Names(&'a [Words]),
}

impl Positions<'_> {
    fn values(self) -> Vec<Value> {
        match self {
            Self::Numbers(numbers) => numbers.iter().map(|&x| Value::from(x + 0.0)).collect(),
            Self::Names(names) => names.iter().map(|name| name.en.as_ref().into()).collect(),
        }
    }
}

/// One series of a chart.
#[derive(Debug, Clone)]
#[must_use]
pub struct Trace {
    name: Words,
    /// The positions, if they are names.
    places: Vec<Words>,
    series: Series,
}

impl Trace {
    fn new(name: Words, kind: SeriesKind, x: Positions<'_>, y: &[f64]) -> Self {
        let mut series = Series::new(&name.en, kind);
        series.x = x.values();
        series.y = finite(y);
        let places = match x {
            Positions::Names(names) => names.to_vec(),
            Positions::Numbers(_) => Vec::new(),
        };
        Self {
            name,
            places,
            series,
        }
    }

    pub fn line(name: Words, x: Positions<'_>, y: &[f64]) -> Self {
        Self::new(name, SeriesKind::Line, x, y)
    }

    pub fn points(name: Words, x: Positions<'_>, y: &[f64]) -> Self {
        Self::new(name, SeriesKind::Points, x, y)
    }

    pub fn bars(name: Words, x: Positions<'_>, y: &[f64]) -> Self {
        Self::new(name, SeriesKind::Bars, x, y)
    }

    pub fn step(name: Words, x: Positions<'_>, y: &[f64]) -> Self {
        Self::new(name, SeriesKind::Step, x, y)
    }

    /// The area between two curves; it has no `y`.
    pub fn band(name: Words, x: Positions<'_>, lo: &[f64], hi: &[f64]) -> Self {
        Self::new(name, SeriesKind::Band, x, &[]).with_interval(lo, hi)
    }

    /// Lower and upper limits of each point.
    pub fn with_interval(mut self, lo: &[f64], hi: &[f64]) -> Self {
        self.series.lo = finite(lo);
        self.series.hi = finite(hi);
        self
    }

    /// Points that cannot be drawn completely because a number is not finite.
    fn gaps(&self) -> usize {
        let series = &self.series;
        let gap = |values: &[Option<f64>], index| values.get(index) == Some(&None);
        (0..series.x.len())
            .filter(|&index| {
                series.x[index].is_null()
                    || [&series.y, &series.lo, &series.hi]
                        .iter()
                        .any(|values| gap(values, index))
            })
            .count()
    }
}

fn finite(values: &[f64]) -> Vec<Option<f64>> {
    let number = |&value: &f64| value.is_finite().then_some(value + 0.0);
    values.iter().map(number).collect()
}

/// Collects the axes, series and annotations of a chart, and checks that they fit together.
#[derive(Debug, Clone)]
#[must_use]
pub struct ChartBuilder {
    chart: Chart,
}

impl ChartBuilder {
    pub fn new(id: &str, kind: ChartKind, title: Words, x: Words, y: Words) -> Self {
        let mut text_id = TextId::new();
        let mut place =
            |words: Words, pointer: &str| words.place(pointer.to_string(), &mut text_id);
        let mut chart = Chart::new(id, kind, &place(title, "/title"));
        chart.x_axis = Axis::new(&place(x, "/x_axis/label"));
        chart.y_axis = Axis::new(&place(y, "/y_axis/label"));
        chart.text_id = text_id;
        Self { chart }
    }

    /// Adds a series. Values that are not finite leave a gap, and a note counts them.
    ///
    /// # Panics
    ///
    /// When the coordinates of the series have different lengths.
    pub fn series(&mut self, line: Trace) {
        let gaps = line.gaps();
        let series = line.series;
        let n = series.x.len();
        for (name, values) in [("y", &series.y), ("lo", &series.lo), ("hi", &series.hi)] {
            let absent = values.is_empty() && (name != "y" || series.kind == SeriesKind::Band);
            assert!(
                absent || values.len() == n,
                "series `{}` of chart `{}` has {n} positions and {} values of `{name}`",
                series.name,
                self.chart.id,
                values.len()
            );
        }
        if gaps > 0 {
            let Words { id, en } = &line.name;
            self.note(Words::new(
                format!("{id}: {gaps} dari {n} titik tidak terdefinisi dan tidak digambar."),
                format!("{en}: {gaps} of {n} points are not defined and not drawn."),
            ));
        }
        let number = self.chart.series.len();
        let text_id = &mut self.chart.text_id;
        line.name.place(format!("/series/{number}/name"), text_id);
        for (index, place) in line.places.iter().enumerate() {
            place.place(format!("/series/{number}/x/{index}"), text_id);
        }
        self.chart.series.push(series);
    }

    /// A horizontal reference line.
    pub fn horizontal(&mut self, y: f64, label: Words) {
        self.annotate(json!({"type": "hline", "y": y}), "label", &label);
    }

    /// A vertical reference line.
    pub fn vertical(&mut self, x: f64, label: Words) {
        self.annotate(json!({"type": "vline", "x": x}), "label", &label);
    }

    pub fn note(&mut self, note: Words) {
        self.annotate(json!({"type": "note"}), "text", &note);
    }

    fn annotate(&mut self, mut annotation: Value, key: &str, words: &Words) {
        let pointer = format!("/annotations/{}/{key}", self.chart.annotations.len());
        annotation[key] = words.place(pointer, &mut self.chart.text_id).into();
        self.chart.annotations.push(annotation);
    }

    pub fn build(self) -> Chart {
        self.chart
    }
}
