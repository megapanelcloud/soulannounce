//! How often a running display asks for values and sends again. Placeholders of other plugins
//! may be slow, so they are not asked for in every tick.

use crate::logic::animation::animated;

/// Ticks between two askings for the values of a display.
const REFRESH: u64 = 20;
/// The width of a boss bar on screen; finer steps of its progress do not show.
const BAR_PIXELS: f32 = 182.0;

/// Whether a display that has lived `lived` ticks asks for its values again. `phase` spreads
/// displays that started together over the ticks of a second.
pub fn refresh_due(lived: u64, phase: u64) -> bool {
    lived
        .checked_sub(REFRESH + phase % REFRESH)
        .is_some_and(|since| since.is_multiple_of(REFRESH))
}

/// Whether a text of a display is built anew in this tick: it moves, or its values are due.
pub fn renders_again(source: &str, due: bool) -> bool {
    animated(source) || (due && source.contains(['{', '%']))
}

/// The pixel a boss bar's progress reaches.
pub fn bar_pixel(progress: f32) -> u8 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let pixel = (progress.clamp(0.0, 1.0) * BAR_PIXELS).round() as u8;
    pixel
}

#[cfg(test)]
mod tests {
    use super::{bar_pixel, refresh_due, renders_again};

    #[test]
    fn values_are_asked_for_once_a_second() {
        for phase in [0, 7, 19, 27] {
            let due: Vec<u64> = (0..100).filter(|t| refresh_due(*t, phase)).collect();
            let first = 20 + phase % 20;
            assert_eq!(due.first(), Some(&first), "{phase}");
            assert!(due.windows(2).all(|w| w[1] - w[0] == 20), "{due:?}");
        }
    }

    #[test]
    fn only_moving_or_due_texts_are_built_again() {
        assert!(renders_again("{animate:scroll:0.1}", false));
        assert!(renders_again("%some_value%", true));
        assert!(!renders_again("%some_value%", false));
        assert!(!renders_again("<gold>plain", true));
        assert_eq!(bar_pixel(1.0), 182);
        assert_eq!(bar_pixel(0.5), 91);
        assert_eq!(bar_pixel(0.5001), 91);
    }
}
