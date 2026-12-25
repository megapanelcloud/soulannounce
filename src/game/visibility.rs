//! Who may know that a player is there. A player hidden from somebody (vanished) is not
//! named to them.

use soulshale_plugin::{Player, Result, Uuid};

/// How the others see one player.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    /// The other players who may see it.
    pub by: Vec<Uuid>,
    /// Somebody may not: it counts as vanished.
    pub hidden: bool,
}

/// How the other online players see `player`. A viewer whose answer fails does not see it.
pub fn of(player: Uuid) -> Result<Seen> {
    let mut seen = Seen::default();
    for viewer in Player::online()? {
        if viewer.uuid().to_u128() == player.to_u128() {
            continue;
        }
        if viewer.can_see(player).unwrap_or(false) {
            seen.by.push(viewer.uuid());
        } else {
            seen.hidden = true;
        }
    }
    Ok(seen)
}
