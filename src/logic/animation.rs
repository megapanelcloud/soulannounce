//! The `{animate:...}` tags of the original. Each is a function of the frame number (1 for the
//! first one shown), so nothing but that number has to be kept between frames.

use crate::logic::rng::Rng;

/// Colours a random animation goes through before it repeats.
const RANDOM_COLOURS: usize = 128;
/// The longest scrolling window.
const WIDEST: usize = 256;

type Rgb = [u8; 3];

/// The sixteen named colours, as `MiniMessage` names them.
const NAMED: &[(&str, Rgb)] = &[
    ("black", [0, 0, 0]),
    ("dark_blue", [0, 0, 170]),
    ("dark_green", [0, 170, 0]),
    ("dark_aqua", [0, 170, 170]),
    ("dark_red", [170, 0, 0]),
    ("dark_purple", [170, 0, 170]),
    ("gold", [255, 170, 0]),
    ("gray", [170, 170, 170]),
    ("dark_gray", [85, 85, 85]),
    ("blue", [85, 85, 255]),
    ("green", [85, 255, 85]),
    ("aqua", [85, 255, 255]),
    ("red", [255, 85, 85]),
    ("light_purple", [255, 85, 255]),
    ("yellow", [255, 255, 85]),
    ("white", [255, 255, 255]),
];

fn colour(name: &str) -> Rgb {
    if let Some((_, rgb)) = NAMED.iter().find(|(n, _)| name.eq_ignore_ascii_case(n)) {
        return *rgb;
    }
    let hex = name.strip_prefix('#').filter(|h| h.len() == 6);
    match hex.and_then(|h| u32::from_str_radix(h, 16).ok()) {
        Some(value) => {
            let [_, r, g, b] = value.to_be_bytes();
            [r, g, b]
        }
        None => [255, 255, 255],
    }
}

fn hex([r, g, b]: Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The number that ends the parts, taken off; `fallback` when the last part is none.
fn take_ticks<'a>(parts: &'a [&'a str], fallback: u64) -> (&'a [&'a str], u64) {
    match parts.split_last() {
        Some((last, rest)) => match last.parse::<u64>() {
            Ok(ticks) => (rest, ticks.max(1)),
            Err(_) => (parts, fallback),
        },
        None => (parts, fallback),
    }
}

fn number(parts: &[&str], at: usize, fallback: u64) -> u64 {
    parts
        .get(at)
        .and_then(|p| p.parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(fallback)
}

/// `values[at]`, wrapping around.
fn cycle<T>(values: &[T], at: u64) -> Option<&T> {
    let at = at.checked_rem(values.len() as u64)?;
    values.get(usize::try_from(at).ok()?)
}

/// The colour between two of the list, `ticks` frames from one to the next.
fn pulse(colours: &[Rgb], ticks: u64, frame: u64) -> String {
    let step = ticks.saturating_add(1);
    let segment = (frame.saturating_sub(1)) / step;
    let within = (frame.saturating_sub(1)) % step;
    let from = cycle(colours, segment).copied().unwrap_or([255; 3]);
    let to = cycle(colours, segment + 1).copied().unwrap_or(from);
    let mix = |a: u8, b: u8| {
        let (a, b, within, ticks) = (
            i128::from(a),
            i128::from(b),
            i128::from(within),
            i128::from(ticks),
        );
        // Rounded to the nearest.
        let value = (a * ticks + (b - a) * within + ticks / 2) / ticks;
        u8::try_from(value.clamp(0, 255)).unwrap_or(u8::MAX)
    };
    let [r, g, b] = from;
    let [x, y, z] = to;
    hex([mix(r, x), mix(g, y), mix(b, z)])
}

fn random_colours(seed: u64) -> Vec<Rgb> {
    let mut rng = Rng::new(seed);
    (0..RANDOM_COLOURS)
        .map(|_| {
            // Bright ones: one channel full, one low, one anywhere.
            let [any, ..] = rng.next().to_le_bytes();
            let mut rgb = [255, 60, any];
            rng.shuffle(&mut rgb);
            rgb
        })
        .collect()
}

/// A gradient phase from -1 to 1, `speed` further each frame.
fn scroll(speed: f64, frame: u64) -> String {
    let speed = if speed.is_finite() && speed > 0.0 {
        speed.min(2.0)
    } else {
        0.1
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let steps = (2.0 / speed - 1e-9).ceil().clamp(1.0, 1e9) as u64;
    #[allow(clippy::cast_precision_loss)]
    let into = (frame.saturating_sub(1) % steps + 1) as f64;
    format!("{:.3}", (-1.0 + speed * into).clamp(-1.0, 1.0))
}

fn scroll_text(text: &str, window: u64, ticks: u64, frame: u64) -> String {
    let window = usize::try_from(window).unwrap_or(WIDEST).min(WIDEST);
    let padding = std::iter::repeat_n(' ', window);
    let all: Vec<char> = padding.clone().chain(text.chars()).chain(padding).collect();
    let places = (all.len() - window) as u64 + 1;
    let start = usize::try_from((frame / ticks) % places).unwrap_or(0);
    all.iter().skip(start).take(window).collect()
}

fn type_writer(text: &str, ticks: u64, frame: u64) -> String {
    let length = text.chars().count() as u64;
    let shown = usize::try_from((frame / ticks) % (length + 1)).unwrap_or(0);
    let cursor = if (frame / 5).is_multiple_of(2) {
        '_'
    } else {
        ' '
    };
    let mut out: String = text.chars().take(shown).collect();
    out.push(cursor);
    out
}

/// What the tag with these parts shows in a frame; `None` for a kind it does not know.
fn value(parts: &[&str], frame: u64, seed: u64) -> Option<String> {
    let (&kind, rest) = parts.split_first()?;
    let first = rest.first().copied().unwrap_or_default();
    match kind.to_ascii_lowercase().as_str() {
        "scroll" => Some(scroll(first.parse().unwrap_or(0.1), frame)),
        "flash" => {
            let (colours, ticks) = take_ticks(rest, 10);
            cycle(colours, frame / ticks).map(|c| (*c).to_owned())
        }
        "pulse" => {
            let (names, ticks) = take_ticks(rest, 10);
            let colours: Vec<Rgb> = names.iter().map(|n| colour(n)).collect();
            (!colours.is_empty()).then(|| pulse(&colours, ticks, frame))
        }
        "randomcolor" => {
            let ticks = number(rest, 1, 10);
            let colours = random_colours(seed);
            if first.eq_ignore_ascii_case("flash") {
                cycle(&colours, frame / ticks).map(|c| hex(*c))
            } else {
                Some(pulse(&colours, ticks, frame))
            }
        }
        "scrolltext" => Some(scroll_text(
            first,
            number(rest, 1, 10),
            number(rest, 2, 4),
            frame,
        )),
        "type" => Some(type_writer(first, number(rest, 1, 6), frame)),
        _ => None,
    }
}

/// Whether a template holds an animation.
pub fn animated(template: &str) -> bool {
    template.contains("{animate:")
}

/// Whether a template holds random colours, which differ from display to display.
pub fn random(template: &str) -> bool {
    let word = b"randomcolor";
    template
        .as_bytes()
        .windows(word.len())
        .any(|w| w.eq_ignore_ascii_case(word))
}

/// The template as it looks in a frame. Tags of unknown kinds stay as written. `seed` makes
/// the random colours of one display.
pub fn frame(template: &str, frame: u64, seed: u64) -> String {
    let mut out = String::new();
    let mut rest = template;
    let mut nth = 0u64;
    while let Some(start) = rest.find("{animate:") {
        let (before, tag) = rest.split_at_checked(start).unwrap_or((rest, ""));
        out.push_str(before);
        let Some(end) = tag.find('}') else {
            rest = tag;
            break;
        };
        let inner = tag.get("{animate:".len()..end).unwrap_or_default();
        let parts: Vec<&str> = inner
            .trim_start_matches('/')
            .trim_end_matches('/')
            .split(':')
            .collect();
        nth += 1;
        match value(&parts, frame, seed.wrapping_add(nth)) {
            Some(value) => out.push_str(&value),
            None => out.push_str(tag.get(..=end).unwrap_or_default()),
        }
        rest = tag.get(end + 1..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests;
