//! Titles, action bars and boss bars that change while they are shown. One task steps them
//! every tick. A player has one title and one action bar at a time: a new one replaces the
//! old. Boss bars stack.

use std::collections::HashMap;
use std::sync::Arc;

use soulshale_plugin::bossbar::{BarColor, BarStyle, BossBar};
use soulshale_plugin::{Player, Result, Text, Uuid};

use crate::config::{ActionBar, BossBar as BarSettings, Overlay, Title};
use crate::core::{Core, lock};
use crate::logic::animation::animated;
use crate::logic::frames::Frames;
use crate::logic::pacing;
use crate::logic::running::{Running, Shown};
use crate::render::{self, Frame, Roster, Vars};

/// Ticks a title stays after it was last sent.
const TITLE_HOLD: i32 = 4;
/// The most boss bars the plugin shows one player at a time.
const BARS_PER_PLAYER: usize = 4;

enum Kind {
    Title(Title),
    ActionBar(ActionBar),
    BossBar {
        settings: BarSettings,
        bar: Option<BossBar>,
    },
}

pub struct Display {
    player: Uuid,
    vars: Vars,
    seed: u64,
    lived: u64,
    /// Spreads the refreshes of displays that started together.
    phase: u64,
    /// For titles and action bars: which one of the player's this is.
    nth: u64,
    kind: Kind,
}

impl Shown for Display {
    fn owner(&self) -> u128 {
        self.player.to_u128()
    }

    fn stacks(&self) -> bool {
        matches!(self.kind, Kind::BossBar { .. })
    }
}

/// The displays being shown.
#[derive(Default)]
pub struct Displays {
    running: Running<Display>,
    /// How many were added.
    added: u64,
    /// The newest title and action bar of each player.
    latest: HashMap<(u128, bool), u64>,
    count: u64,
}

impl Displays {
    /// Ends what is shown before the next one of the same kind.
    fn replaces(&mut self, player: Uuid, title: bool) -> u64 {
        self.count += 1;
        self.latest.insert((player.to_u128(), title), self.count);
        self.count
    }

    fn current(&self, display: &Display) -> bool {
        let title = match display.kind {
            Kind::Title(_) => true,
            Kind::ActionBar(_) => false,
            Kind::BossBar { .. } => return true,
        };
        self.latest.get(&(display.player.to_u128(), title)) == Some(&display.nth)
    }
}

fn ticks(seconds: u32) -> i32 {
    i32::try_from(seconds.saturating_mul(20)).unwrap_or(i32::MAX)
}

impl Displays {
    fn add(&mut self, seed: u64, player: Uuid, vars: &Vars, nth: u64, kind: Kind) {
        self.added += 1;
        self.running.push(Display {
            player,
            vars: vars.clone(),
            seed,
            lived: 0,
            phase: self.added,
            nth,
            kind,
        });
    }
}

fn add(core: &Core, player: Uuid, vars: &Vars, nth: u64, kind: Kind) {
    let seed = core.seed();
    lock(&core.displays).add(seed, player, vars, nth, kind);
}

pub fn title(core: &Arc<Core>, player: Uuid, title: &Title, vars: &Vars) {
    let nth = lock(&core.displays).replaces(player, true);
    if animated(&title.title) || animated(&title.subtitle) {
        add(core, player, vars, nth, Kind::Title(title.clone()));
        return;
    }
    // One packet does it all when nothing moves.
    let settings = core.settings();
    let frame = Frame::FIRST;
    let shown = Player::new(player).title(
        &render::text(&settings, &title.title, vars, frame),
        &render::text(&settings, &title.subtitle, vars, frame),
        ticks(title.fade_in_seconds),
        ticks(title.duration_seconds),
        ticks(title.fade_out_seconds),
    );
    if let Err(e) = shown {
        soulshale_plugin::debug!("title not shown: {e}");
    }
}

pub fn action_bar(core: &Arc<Core>, player: Uuid, bar: &ActionBar, vars: &Vars) {
    let nth = lock(&core.displays).replaces(player, false);
    add(core, player, vars, nth, Kind::ActionBar(bar.clone()));
}

pub fn boss_bar(core: &Arc<Core>, player: Uuid, settings: &BarSettings, vars: &Vars) {
    let seed = core.seed();
    let kind = Kind::BossBar {
        settings: settings.clone(),
        bar: None,
    };
    // Counted and added under one lock.
    let mut displays = lock(&core.displays);
    if displays.running.stacked(player.to_u128()) < BARS_PER_PLAYER {
        displays.add(seed, player, vars, 0, kind);
    }
}

/// What the displays of one tick share.
#[derive(Default)]
struct Shared {
    texts: Frames<Text>,
    roster: Roster,
}

fn step_title(core: &Core, d: &Display, title: &Title, shared: &mut Shared) -> Result<bool> {
    let settings = core.settings();
    let frame = Frame {
        number: d.lived + 1,
        seed: d.seed,
    };
    let fade_in = u64::from(title.fade_in_seconds) * 20;
    let life = fade_in + u64::from(title.duration_seconds) * 20;
    let mut send = |fade_in: i32, fade_out: i32| {
        let mut built =
            |source: &str| render::shared(&mut shared.texts, &settings, source, &d.vars, frame);
        Player::new(d.player).title(
            &built(&title.title),
            &built(&title.subtitle),
            fade_in,
            TITLE_HOLD,
            fade_out,
        )
    };
    if d.lived >= life {
        if title.fade_out_seconds > 0 {
            send(0, ticks(title.fade_out_seconds))?;
        }
        return Ok(false);
    }
    if d.lived == 0 {
        send(ticks(title.fade_in_seconds), 0)?;
    } else if d.lived > fade_in || fade_in == 0 {
        send(0, 0)?;
    }
    Ok(true)
}

fn step_action_bar(core: &Core, d: &Display, bar: &ActionBar, shared: &mut Shared) -> Result<bool> {
    let player = Player::new(d.player);
    if d.lived >= u64::from(bar.duration_seconds) * 20 {
        if !bar.enable_fade_out {
            player.action_bar(Text::plain(""))?;
        }
        return Ok(false);
    }
    let due = pacing::refresh_due(d.lived, d.phase);
    // The one that does not move is sent again before it fades.
    if d.lived == 0 || due || animated(&bar.text) {
        let frame = Frame {
            number: d.lived + 1,
            seed: d.seed,
        };
        let settings = core.settings();
        let text = render::shared(&mut shared.texts, &settings, &bar.text, &d.vars, frame);
        player.action_bar(text)?;
    }
    Ok(true)
}

/// The colour of a boss bar; yellow, the default, for a name that is none.
fn color(core: &Core, name: &str) -> BarColor {
    match name.trim().to_ascii_lowercase().as_str() {
        "pink" => BarColor::Pink,
        "blue" => BarColor::Blue,
        "red" => BarColor::Red,
        "green" => BarColor::Green,
        "yellow" => BarColor::Yellow,
        "purple" => BarColor::Purple,
        "white" => BarColor::White,
        _ => {
            core.warn_once(format!(
                "boss bar colour '{name}' is unknown; yellow is used"
            ));
            BarColor::Yellow
        }
    }
}

fn style(overlay: Overlay) -> BarStyle {
    match overlay {
        Overlay::Progress => BarStyle::Progress,
        Overlay::Notched6 => BarStyle::Notched6,
        Overlay::Notched10 => BarStyle::Notched10,
        Overlay::Notched12 => BarStyle::Notched12,
        Overlay::Notched20 => BarStyle::Notched20,
    }
}

fn step_boss_bar(
    core: &Core,
    d: &Display,
    bar_settings: &BarSettings,
    bar: &mut Option<BossBar>,
    shared: &mut Shared,
) -> Result<bool> {
    let life = u64::from(bar_settings.duration_seconds) * 20;
    if d.lived >= life {
        return Ok(false);
    }
    let settings = core.settings();
    let frame = Frame {
        number: d.lived + 1,
        seed: d.seed,
    };
    let mut name = || {
        let source = &bar_settings.text;
        render::shared(&mut shared.texts, &settings, source, &d.vars, frame)
    };
    let colored = || {
        let word = render::word(&settings, &bar_settings.color, &d.vars, frame);
        color(core, &word)
    };
    let progress = bar_settings.fill_mode.progress(d.lived, life);
    let due = pacing::refresh_due(d.lived, d.phase);
    match bar {
        None => {
            let style = style(bar_settings.overlay);
            let shown = BossBar::new(name(), progress, colored(), style)?;
            shown.show(&[d.player])?;
            *bar = Some(shown);
        }
        Some(shown) => {
            if pacing::renders_again(&bar_settings.text, due) {
                let name = name();
                if *shown.name() != name {
                    shown.set_name(name)?;
                }
            }
            if pacing::renders_again(&bar_settings.color, due) {
                let colored = colored();
                if shown.color() != colored {
                    shown.set_color(colored)?;
                }
            }
            if pacing::bar_pixel(shown.progress()) != pacing::bar_pixel(progress) {
                shown.set_progress(progress)?;
            }
        }
    }
    Ok(true)
}

/// Shows the next frame; `false` when the display is over.
fn step(core: &Core, d: &mut Display, shared: &mut Shared) -> bool {
    d.vars.among(&shared.roster);
    if pacing::refresh_due(d.lived, d.phase) {
        d.vars.forget();
    }
    let mut kind = std::mem::replace(&mut d.kind, Kind::Title(Title::default()));
    let result = match &mut kind {
        Kind::Title(title) => step_title(core, d, title, shared),
        Kind::ActionBar(bar) => step_action_bar(core, d, bar, shared),
        Kind::BossBar { settings, bar } => step_boss_bar(core, d, settings, bar, shared),
    };
    d.kind = kind;
    d.lived += 1;
    let going = result.unwrap_or(false);
    if !going {
        remove_bar(d);
    }
    going
}

fn remove_bar(d: &mut Display) {
    if let Kind::BossBar { bar, .. } = &mut d.kind
        && let Some(bar) = bar.take()
    {
        // Nothing to do about a player who is gone.
        let _ = bar.hide(&[d.player]);
    }
}

/// One tick of every display.
pub fn tick(core: &Core) {
    let running = lock(&core.displays).running.take();
    let mut kept = Vec::with_capacity(running.len());
    let mut shared = Shared::default();
    for mut display in running {
        if !lock(&core.displays).current(&display) {
            continue;
        }
        if step(core, &mut display, &mut shared) {
            kept.push(display);
        }
    }
    // Ended on another thread during the step.
    let ended = lock(&core.displays).running.finish(kept);
    ended.into_iter().for_each(|mut d| remove_bar(&mut d));
}

/// Ends what a player sees; with `None` everything (the plugin stops).
pub fn clear(core: &Core, player: Option<Uuid>) {
    let ended = {
        let mut displays = lock(&core.displays);
        if let Some(player) = player {
            displays.latest.retain(|(p, _), _| *p != player.to_u128());
        }
        displays.running.end(player.map(Uuid::to_u128))
    };
    ended.into_iter().for_each(|mut d| remove_bar(&mut d));
}
