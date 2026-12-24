use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use stat_math::random::RandomBits;

/// Family of independent random streams that belong to one seed.
///
/// The streams are those of the ChaCha20 cipher: the seed is the key, and the number of the
/// replicate is the nonce. Replicate 17 therefore sees the same numbers whichever thread computes it
/// and however many replicates there are.
///
/// ```
/// use stat_math::random::RandomBits;
/// use stat_resample::Streams;
///
/// let streams = Streams::new(42);
/// assert_eq!(streams.stream(17).next_u64(), streams.stream(17).next_u64());
/// assert_ne!(streams.stream(17).next_u64(), streams.stream(18).next_u64());
/// ```
#[derive(Debug, Clone)]
pub struct Streams {
    key: [u8; 32],
}

impl Streams {
    pub fn new(seed: u64) -> Self {
        let mut key = [0; 32];
        key[..8].copy_from_slice(&seed.to_le_bytes());
        Self { key }
    }

    /// Another family for the same seed. A method with several random steps gives each a number of
    /// its own, so that the steps are independent.
    #[must_use]
    pub fn for_step(&self, step: u64) -> Self {
        let mut key = self.key;
        key[8..16].copy_from_slice(&step.to_le_bytes());
        Self { key }
    }

    /// Stream of a replicate, from its beginning.
    pub fn stream(&self, replicate: u64) -> Stream {
        let mut generator = ChaCha20Rng::from_seed(self.key);
        generator.set_stream(replicate);
        Stream { generator }
    }
}

/// Random numbers of one replicate.
#[derive(Debug, Clone)]
pub struct Stream {
    generator: ChaCha20Rng,
}

impl RandomBits for Stream {
    fn next_u64(&mut self) -> u64 {
        self.generator.next_u64()
    }
}
