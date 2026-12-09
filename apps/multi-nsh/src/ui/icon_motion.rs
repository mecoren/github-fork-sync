//! One-shot hover motions for icons, matching GPUI's Argus animations.
//!
//! Each named control owns an [`AnimatedValue`]. Hovering the control starts
//! a short motion on that value; the icon view binds transforms derived from
//! it. Values are created under the app's long-lived owner, so they survive
//! page rebuilds.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

use nsh_core::TransformKind;
use nsh_core::element::{ImageSrc, Svg, animated_value};
use nsh_core::prelude::*;

use crate::icons;

/// What an icon does when the pointer enters its control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Turn back from this angle (the icon's symmetry hides the jump).
    Spin(f32),
    /// Swing out to this angle and back.
    Swing(f32),
    /// Move by this distance and back.
    Nudge(f32, f32),
    /// Scale up slightly and settle.
    Pop,
    /// Squash like a blink.
    Blink,
}

impl Motion {
    fn duration(self) -> f32 {
        match self {
            Self::Spin(degrees) if degrees.abs() >= 180. => 620.,
            Self::Spin(_) => 420.,
            Self::Swing(_) => 460.,
            Self::Nudge(..) => 420.,
            Self::Pop => 320.,
            Self::Blink => 240.,
        }
    }
}

struct Registry {
    owner: Owner,
    values: HashMap<String, AnimatedValue>,
}

thread_local! {
    static REGISTRY: RefCell<Option<Registry>> = const { RefCell::new(None) };
    static STILL: Cell<bool> = const { Cell::new(false) };
    /// The angle every loading indicator turns by (degrees).
    static SPIN: RefCell<Option<AnimatedValue>> = const { RefCell::new(None) };
    static SPINNING: Cell<bool> = const { Cell::new(false) };
}

/// Creates the motion values under `owner`, the app component's.
pub fn init(owner: Owner, still: bool) {
    let value = Registry {
        owner,
        values: HashMap::new(),
    };
    REGISTRY.with(|registry| *registry.borrow_mut() = Some(value));
    STILL.with(|state| state.set(still));
    let spin = owner.run(|| animated_value(0.0));
    SPIN.with(|slot| *slot.borrow_mut() = Some(spin));
    SPINNING.with(|state| state.set(false));
}

fn value(key: &str) -> Option<AnimatedValue> {
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let registry = registry.as_mut()?;
        if let Some(value) = registry.values.get(key) {
            return Some(*value);
        }
        let value = registry.owner.run(|| animated_value(0.0));
        registry.values.insert(key.to_owned(), value);
        Some(value)
    })
}

/// Plays `motion` once on `key`'s icon.
pub fn play(key: &str, motion: Motion) {
    if STILL.with(Cell::get) {
        return;
    }
    let Some(value) = value(key) else {
        return;
    };
    if let Motion::Spin(_) = motion {
        // The angle shrinks to zero; set the start, then ease it away.
        value.set(1.0);
        std::mem::drop(value.timing(0.0, motion.duration(), Easing::Bezier(0.22, 1.0, 0.36, 1.0)));
        return;
    }
    // Out and back: the peak sits early, so the return feels eased.
    let peak = if motion == Motion::Blink { 0.5 } else { 0.2 };
    value.set(0.0);
    std::mem::drop(value.keyframes(
        [
            Keyframe::at(0.0, 0.0),
            Keyframe::at(peak, 1.0),
            Keyframe::at(1.0, 0.0),
        ],
        KeyframeTiming::new(motion.duration()).easing(Easing::Bezier(0.3, 0.0, 0.0, 1.0)),
    ));
}

/// The angle the loading indicators turn by, when one shows them.
pub fn spin_angle() -> Option<AnimatedNode> {
    SPIN.with(|slot| slot.borrow().as_ref().map(|value| *value.node()))
}

/// Turns the shared loading angle while `busy`: one 1.2 s turn per loop, as
/// GPUI's `loading_spinner`, stopped when nothing is loading so an idle window
/// keeps its frames. Reduced motion leaves the dot where it starts.
pub fn set_spinning(busy: bool) {
    if SPINNING.replace(busy) == busy {
        return;
    }
    let Some(value) = SPIN.with(|slot| *slot.borrow()) else {
        return;
    };
    if !busy || STILL.with(Cell::get) {
        value.stop();
        return;
    }
    value.set(0.0);
    let turn = Animation::timing(&value, 360.0, Timing::new(1200., Easing::Linear));
    std::mem::drop(turn.looped(None).start());
}

/// The icon bound to `key`'s motion. Without a registry (a headless render
/// before `init`) it is the plain icon.
pub fn moving_icon(
    key: &str,
    src: ImageSrc,
    size: f32,
    color: Option<Hsla>,
    motion: Motion,
) -> Svg {
    let glyph = match color {
        Some(color) => icons::icon(src.clone(), size, color),
        None => icons::icon_inherit(src.clone(), size),
    };
    let Some(value) = value(key) else {
        return glyph;
    };
    match motion {
        Motion::Nudge(x, y) => {
            let x = value.interpolate(&[0.0, 1.0], &[0.0, x]);
            let y = value.interpolate(&[0.0, 1.0], &[0.0, y]);
            glyph.bind_translate_x(&x).bind_translate_y(&y)
        }
        Motion::Swing(degrees) => {
            let angle = value.interpolate(&[0.0, 1.0], &[0.0, degrees]);
            glyph.bind_rotate(&angle)
        }
        Motion::Spin(degrees) => {
            let angle = value.interpolate(&[0.0, 1.0], &[0.0, degrees]);
            glyph.bind_rotate(&angle)
        }
        Motion::Pop => {
            let scale = value.interpolate(&[0.0, 1.0], &[1.0, 1.14]);
            glyph.bind_scale(&scale)
        }
        Motion::Blink => {
            let scale = value.interpolate(&[0.0, 1.0], &[1.0, 0.18]);
            glyph.bind_transform(TransformKind::ScaleY, &scale)
        }
    }
}
