//! A small random number generator (splitmix64): good enough to pick messages and colours.

#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `bound`; 0 for a bound of 0.
    pub fn below(&mut self, bound: usize) -> usize {
        let bound = bound as u64;
        usize::try_from(self.next().checked_rem(bound).unwrap_or(0)).unwrap_or(0)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, self.below(last + 1));
        }
    }

    /// The position of one of `weights`, each as likely as its share of the sum; `None`
    /// when no weight is above zero.
    pub fn weighted(&mut self, weights: &[f64]) -> Option<usize> {
        let usable = |w: f64| if w.is_finite() && w > 0.0 { w } else { 0.0 };
        let total: f64 = weights.iter().copied().map(usable).sum();
        if total <= 0.0 {
            return None;
        }
        // 53 bits, so that the share is exact in an f64 and below 1.
        #[allow(clippy::cast_precision_loss)]
        let share = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        let mut left = share * total;
        for (at, weight) in weights.iter().copied().map(usable).enumerate() {
            if left < weight {
                return Some(at);
            }
            left -= weight;
        }
        weights.iter().rposition(|w| usable(*w) > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Rng;

    #[test]
    fn shuffles_without_losing_anything() {
        let mut items: Vec<u32> = (0..20).collect();
        Rng::new(7).shuffle(&mut items);
        assert_ne!(items, (0..20).collect::<Vec<_>>());
        items.sort_unstable();
        assert_eq!(items, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn picks_by_weight() {
        let mut rng = Rng::new(1);
        let mut hits = [0u32; 3];
        for _ in 0..3000 {
            let at = rng.weighted(&[0.1, 0.0, 0.3]).unwrap();
            hits[at] += 1;
        }
        assert_eq!(hits[1], 0);
        assert!(hits[2] > hits[0] * 2, "{hits:?}");
        assert_eq!(rng.weighted(&[0.0, -1.0, f64::NAN]), None);
        assert_eq!(rng.weighted(&[]), None);
        assert_eq!(rng.below(0), 0);
    }
}
