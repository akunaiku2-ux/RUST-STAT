use crate::control::{Control, Minimum, OptimError, Reason};
use crate::vector;

/// The simplex counts as a point when it is smaller than this fraction of the parameters.
const SIZE: f64 = 1e-9;
/// Relative improvement of a restart below which the search ends.
const IMPROVEMENT: f64 = 1e-14;

/// Minimises a function without derivatives by the simplex method of Nelder and Mead.
///
/// `steps` are the sizes of the first simplex, one per parameter; they should be as large as the
/// plausible error of the start. The method can stop at a point that is not a minimum, so it is
/// restarted with a new simplex until that no longer helps. The parameters are accurate to about
/// `1e-8` at best, because the function is flat near its minimum. NaN counts as infinity.
///
/// Use it for a few parameters only, and prefer [`bfgs`](crate::bfgs) where a gradient exists.
///
/// ```
/// use stat_optim::{Control, nelder_mead};
///
/// // The median minimises the sum of absolute deviations, which is not smooth.
/// let loss = |x: &[f64]| [1.0, 2.0, 7.0].iter().map(|y| (y - x[0]).abs()).sum();
/// let result = nelder_mead(loss, &[0.0], &[1.0], Control::default()).unwrap();
/// assert!((result.x[0] - 2.0).abs() < 1e-7);
/// ```
pub fn nelder_mead(
    mut function: impl FnMut(&[f64]) -> f64,
    start: &[f64],
    steps: &[f64],
    mut control: Control,
) -> Result<Minimum, OptimError> {
    if start.is_empty() {
        return Err(OptimError::Shape("there are no parameters to estimate"));
    }
    if steps.len() != start.len() || steps.iter().any(|s| *s == 0.0 || !s.is_finite()) {
        return Err(OptimError::Shape(
            "every parameter needs a step that is finite and not zero",
        ));
    }
    let mut evaluations = 0;
    let mut evaluate = |x: Vec<f64>| {
        evaluations += 1;
        let value = function(&x);
        Vertex {
            x,
            value: if value.is_nan() { f64::INFINITY } else { value },
        }
    };
    let mut best = evaluate(start.to_vec());
    if !best.value.is_finite() {
        return Err(OptimError::NonFiniteStart);
    }
    let mut iterations = 0;
    // Alternating signs turn the simplex of every restart around.
    let mut sign = 1.0;
    loop {
        let before = best.value;
        let mut simplex = vec![best];
        for j in 0..start.len() {
            let mut x = simplex[0].x.clone();
            x[j] += sign * steps[j];
            simplex.push(evaluate(x));
        }
        while !is_point(&simplex, steps) {
            iterations += 1;
            if iterations > control.max_iterations {
                let Vertex { x, value } = lowest(simplex);
                return Err(OptimError::IterationLimit { x, value });
            }
            sort(&mut simplex);
            control.report(iterations, simplex[0].value)?;
            improve(&mut simplex, &mut evaluate);
        }
        best = lowest(simplex);
        if before - best.value <= IMPROVEMENT * best.value.abs() {
            return Ok(Minimum {
                x: best.x,
                value: best.value,
                iterations,
                evaluations,
                reason: Reason::Step,
            });
        }
        sign = -sign;
    }
}

#[derive(Debug, Clone)]
struct Vertex {
    x: Vec<f64>,
    value: f64,
}

/// Stable, so among equal values the older vertex stays ahead (Lagarias et al. 1998).
fn sort(simplex: &mut [Vertex]) {
    simplex.sort_by(|a, b| a.value.total_cmp(&b.value));
}

fn lowest(mut simplex: Vec<Vertex>) -> Vertex {
    sort(&mut simplex);
    simplex.swap_remove(0)
}

fn is_point(simplex: &[Vertex], steps: &[f64]) -> bool {
    simplex.iter().skip(1).all(|vertex| {
        (vertex.x.iter().zip(&simplex[0].x).zip(steps))
            .all(|((a, b), step)| (a - b).abs() <= SIZE * b.abs().max(1e-3 * step.abs()))
    })
}

/// One step of the method on a sorted simplex, with the coefficients of Gao and Han (2012,
/// doi:10.1007/s10589-010-9329-3) for the number of parameters.
fn improve(simplex: &mut Vec<Vertex>, evaluate: &mut impl FnMut(Vec<f64>) -> Vertex) {
    let n = simplex.len() - 1;
    // One parameter keeps the original coefficients; the formulas would not shrink it.
    let size = (n as f64).max(2.0);
    let expansion = 1.0 + 2.0 / size;
    let contraction = 0.75 - 0.5 / size;
    let shrinkage = 1.0 - 1.0 / size;

    let Some(worst) = simplex.pop() else { return };
    let mut centre = vec![0.0; n];
    for vertex in simplex.iter() {
        centre = vector::shifted(&centre, 1.0 / n as f64, &vertex.x);
    }
    let away = vector::difference(&centre, &worst.x);
    let mut at = |factor: f64| evaluate(vector::shifted(&centre, factor, &away));

    let reflected = at(1.0);
    let accepted = if reflected.value < simplex[0].value {
        let expanded = at(expansion);
        Some(if expanded.value < reflected.value {
            expanded
        } else {
            reflected
        })
    } else if reflected.value < simplex[n - 1].value {
        Some(reflected)
    } else if reflected.value < worst.value {
        let contracted = at(contraction);
        (contracted.value <= reflected.value).then_some(contracted)
    } else {
        let contracted = at(-contraction);
        (contracted.value < worst.value).then_some(contracted)
    };
    match accepted {
        Some(vertex) => simplex.push(vertex),
        None => {
            simplex.push(worst);
            let best = simplex[0].x.clone();
            for vertex in simplex.iter_mut().skip(1) {
                let side = vector::difference(&vertex.x, &best);
                *vertex = evaluate(vector::shifted(&best, shrinkage, &side));
            }
        }
    }
}
