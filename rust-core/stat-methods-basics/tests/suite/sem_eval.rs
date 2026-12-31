//! Tests for `sem.eval` (C-132): HTMT, Fornell-Larcker,
//! blindfolding Q2, cross-loadings, composite reliability, AVE
//! and f-squared against direct numpy implementations on the
//! synthetic model shared with `sem.pls` (n=300, seed 20240607).
//! Specification: `docs/literature/sem-eval.md`.

use stat_contract::{MethodRequest, MethodResult};

use crate::sem_pls::{anchor_data, anchor_model};
use crate::{numbers, run, table};

const HTMT: &str = "sem.eval.htmt";
const FORNELL: &str = "sem.eval.fornell_larcker";
const BLIND: &str = "sem.eval.blindfolding_q2";
const CROSS: &str = "sem.eval.cross_loadings";
const COMP_REL: &str = "sem.eval.composite_reliability";
const AVE: &str = "sem.eval.ave";
const F2: &str = "sem.eval.f_squared";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

fn ev_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_model(anchor_model(false))
}

#[test]
fn htmt_printed() {
    let res = run(&anchor_data(false), &ev_request(HTMT));
    // Reflective pairs in construct order: AB, AC, AD, AM, BC,
    // BD, BM, CD, CM, DM.
    assert!(close(cell(&res, "htmt", "htmt", 0), 0.51789714, 1e-6));
    assert!(close(cell(&res, "htmt", "htmt", 1), 0.78095305, 1e-6));
    assert!(close(cell(&res, "htmt", "htmt", 7), 0.77173036, 1e-6));
    assert!(close(cell(&res, "htmt", "hetero", 1), 0.57119624, 1e-6));
    assert!(close(cell(&res, "htmt", "mono_a", 1), 0.67441815, 1e-6));
}

#[test]
fn fornell_larcker_printed() {
    let res = run(&anchor_data(false), &ev_request(FORNELL));
    // Same pair order as HTMT.
    assert!(close(
        cell(&res, "fornell_larcker", "corr", 0),
        0.43836570,
        1e-6
    ));
    assert!(close(
        cell(&res, "fornell_larcker", "corr", 1),
        0.69644314,
        1e-6
    ));
    assert!(close(
        cell(&res, "fornell_larcker", "sqrt_ave_a", 1),
        0.88500983,
        1e-6
    ));
    assert!(close(
        cell(&res, "fornell_larcker", "sqrt_ave_b", 1),
        0.92862223,
        1e-6
    ));
    assert!(close(cell(&res, "fornell_larcker", "ok", 1), 1.0, 1e-9));
}

#[test]
fn blindfolding_printed() {
    let res = run(&anchor_data(false), &ev_request(BLIND));
    // Endogenous constructs in model order: A, B, C, D.
    assert!(close(cell(&res, "blindfolding", "q2", 0), 0.10094912, 1e-6));
    assert!(close(
        cell(&res, "blindfolding", "sse", 0),
        993.63633393,
        1e-4
    ));
    assert!(close(
        cell(&res, "blindfolding", "sso", 0),
        1105.20590093,
        1e-4
    ));
    assert!(close(cell(&res, "blindfolding", "q2", 1), 0.22019046, 1e-6));
    assert!(close(cell(&res, "blindfolding", "q2", 2), 0.09240614, 1e-6));
    assert!(close(cell(&res, "blindfolding", "q2", 3), 0.05325225, 1e-6));
    assert!(close(cell(&res, "indicators", "q2", 0), 0.12522286, 1e-6));
}

#[test]
fn cross_loadings_printed() {
    let res = run(&anchor_data(false), &ev_request(CROSS));
    // Indicator-major order: E.e1..e3 occupy rows 0..18 (six
    // constructs each); A.a1 follows at rows 18..24.
    assert!(close(
        cell(&res, "cross_loadings", "loading", 18),
        0.38267247,
        1e-6
    ));
    assert!(close(
        cell(&res, "cross_loadings", "loading", 19),
        0.89673415,
        1e-6
    ));
    assert!(close(
        cell(&res, "cross_loadings", "loading", 21),
        0.63269012,
        1e-6
    ));
    assert!(close(cell(&res, "cross_loadings", "own", 19), 1.0, 1e-9));
    assert!(close(cell(&res, "cross_loadings", "own", 18), 0.0, 1e-9));
}

#[test]
fn composite_reliability_printed() {
    let res = run(&anchor_data(false), &ev_request(COMP_REL));
    // Reflective constructs in model order: A, B, C, D, M.
    assert!(close(
        cell(&res, "composite_reliability", "rho_c", 0),
        0.91548585,
        1e-6
    ));
    assert!(close(
        cell(&res, "composite_reliability", "rho_c", 2),
        0.94945616,
        1e-6
    ));
    assert!(close(
        cell(&res, "composite_reliability", "rho_c", 4),
        0.92959120,
        1e-6
    ));
}

#[test]
fn ave_printed() {
    let res = run(&anchor_data(false), &ev_request(AVE));
    assert!(close(cell(&res, "ave", "ave", 0), 0.78324241, 1e-6));
    assert!(close(cell(&res, "ave", "sqrt_ave", 0), 0.88500983, 1e-6));
    assert!(close(cell(&res, "ave", "ave", 2), 0.86233925, 1e-6));
    assert!(close(cell(&res, "ave", "ave", 4), 0.86856183, 1e-6));
}

#[test]
fn f_squared_printed() {
    let res = run(&anchor_data(false), &ev_request(F2));
    // Path order: E->A, E->B, A->B, A->C, B->C, C->D, A->D, M->C.
    assert!(close(
        cell(&res, "f_squared", "f_squared", 0),
        0.18649062,
        1e-6
    ));
    assert!(close(cell(&res, "f_squared", "r2_excl", 0), 0.0, 1e-9));
    assert!(close(
        cell(&res, "f_squared", "f_squared", 3),
        0.66497114,
        1e-6
    ));
    assert!(close(
        cell(&res, "f_squared", "r2_incl", 3),
        0.54289946,
        1e-6
    ));
    assert!(close(
        cell(&res, "f_squared", "r2_excl", 3),
        0.23894080,
        1e-6
    ));
    assert!(close(
        cell(&res, "f_squared", "f_squared", 6),
        0.02714643,
        1e-6
    ));
}
