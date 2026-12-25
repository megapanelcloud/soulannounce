//! Which online players count: for a reader's number and for a world.

use std::collections::HashSet;

/// The `online` players without those `hidden` from the reader and the one who is `gone`.
/// `hidden` may name entities that are no online player.
pub fn count(online: &HashSet<u128>, hidden: &[u128], gone: Option<u128>) -> usize {
    let left_out: HashSet<u128> = hidden
        .iter()
        .copied()
        .chain(gone)
        .filter(|one| online.contains(one))
        .collect();
    online.len().saturating_sub(left_out.len())
}

/// The `online` players in `world`, by where each one is. One who is still joining is in no
/// world yet and is left out.
pub fn in_world<P: Copy, W: PartialEq>(
    online: impl IntoIterator<Item = P>,
    world: &W,
    at: impl Fn(P) -> Option<W>,
) -> Vec<P> {
    online
        .into_iter()
        .filter(|&player| at(player).as_ref() == Some(world))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{count, in_world};

    #[test]
    fn only_online_players_are_taken_off_and_once() {
        let online = HashSet::from([1, 2, 3]);
        assert_eq!(count(&online, &[], None), 3);
        assert_eq!(count(&online, &[2, 9], None), 2);
        assert_eq!(count(&online, &[2], Some(2)), 2);
        assert_eq!(count(&online, &[2], Some(3)), 1);
        assert_eq!(count(&online, &[], Some(9)), 3);
    }

    #[test]
    fn a_world_gets_its_players_and_passes_over_a_joining_one() {
        let at = |player| match player {
            1 | 4 => Some("overworld"),
            2 => Some("nether"),
            _ => None,
        };
        assert_eq!(in_world([1, 2, 3, 4], &"overworld", at), [1, 4]);
        assert!(in_world([3], &"overworld", at).is_empty());
    }
}
