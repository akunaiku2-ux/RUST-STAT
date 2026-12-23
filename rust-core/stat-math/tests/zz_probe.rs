//! Temporary diagnosis.
use stat_math::distribution::{Continuous, StudentizedRange};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn zz_probe() {
    let mut s: u64 = 12345;
    let mut next = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 12) as f64 / (1u64 << 52) as f64
    };
    let start = Instant::now();
    let mut out = String::new();
    let (mut n, mut found, mut slowest) = (0, 0, 0.0_f64);
    while start.elapsed() < Duration::from_secs(150) && found < 8 {
        let k = 2 + (next() * 38.0) as u32;
        let df = libm::pow(10.0, 4.0 * next());
        let p = libm::pow(10.0, -8.0 + 7.99 * next());
        for upper in [false, true] {
            n += 1;
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let t = Instant::now();
                let d = StudentizedRange::new(k, df).unwrap();
                let x = if upper { d.upper_quantile(p) } else { d.quantile(p) };
                let q_time = t.elapsed();
                let tail = if upper { d.sf(x) } else { d.cdf(x) };
                let pdf = d.pdf(x);
                let _ = tx.send((x, tail, pdf, q_time, t.elapsed()));
            });
            match rx.recv_timeout(Duration::from_secs(10)) {
                Ok((x, tail, pdf, tq, t)) => {
                    slowest = slowest.max(t.as_secs_f64());
                    if (tail - p).abs() > pdf * 1e-11 * x + 1e-12 * p || !tail.is_finite() {
                        found += 1;
                        out += &format!("FAIL up={upper} k={k} df={df:?} p={p:?} x={x:?} rel={:e} pdf={pdf:e} {tq:?} {t:?}; ", tail / p - 1.0);
                    }
                }
                Err(_) => {
                    found += 1;
                    out += &format!("HANG up={upper} k={k} df={df:?} p={p:?}; ");
                }
            }
        }
    }
    println!("\nn={n} slowest={slowest}\n{}", out.replace("; ", "\n"));
    panic!("probe");
}
