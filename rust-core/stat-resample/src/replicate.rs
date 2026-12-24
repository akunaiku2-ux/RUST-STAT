use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use rayon::prelude::*;

use crate::error::ResampleError;
use crate::stream::{Stream, Streams};

/// Called after every replicate with the number of finished ones, from any thread. The computation
/// stops when it returns `false`.
pub type Observe<'a> = dyn Fn(usize) -> bool + Sync + 'a;

/// An [`Observe`] that never stops.
pub fn unobserved(_finished: usize) -> bool {
    true
}

/// Computes `count` replicates in parallel, in the current `rayon` pool.
///
/// The results are in the order of the replicates. Sums over them are therefore the same for any
/// number of threads.
///
/// ```
/// use stat_math::random::RandomBits;
/// use stat_resample::{Streams, replicate, unobserved};
///
/// let values = replicate(100, &Streams::new(1), &unobserved, |_, random| random.normal());
/// assert_eq!(values.unwrap().len(), 100);
/// ```
pub fn replicate<T: Send>(
    count: usize,
    streams: &Streams,
    observe: &Observe<'_>,
    compute: impl Fn(usize, &mut Stream) -> T + Sync,
) -> Result<Vec<T>, ResampleError> {
    let finished = AtomicUsize::new(0);
    let stopped = AtomicBool::new(false);
    (0..count)
        .into_par_iter()
        .map(|i| {
            if stopped.load(Ordering::Relaxed) {
                return Err(ResampleError::Cancelled);
            }
            let value = compute(i, &mut streams.stream(i as u64));
            if !observe(finished.fetch_add(1, Ordering::Relaxed) + 1) {
                stopped.store(true, Ordering::Relaxed);
                return Err(ResampleError::Cancelled);
            }
            Ok(value)
        })
        .collect()
}
