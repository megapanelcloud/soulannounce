//! How many online players a reader is told of.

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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::count;

    #[test]
    fn only_online_players_are_taken_off_and_once() {
        let online = HashSet::from([1, 2, 3]);
        assert_eq!(count(&online, &[], None), 3);
        assert_eq!(count(&online, &[2, 9], None), 2);
        assert_eq!(count(&online, &[2], Some(2)), 2);
        assert_eq!(count(&online, &[2], Some(3)), 1);
        assert_eq!(count(&online, &[], Some(9)), 3);
    }
}
