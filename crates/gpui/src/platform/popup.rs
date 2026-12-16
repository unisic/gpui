use bitflags::bitflags;
use thiserror::Error;

use crate::{AnyWindowHandle, Bounds, Pixels, Point, Size};

/// Options for a parent-anchored popup window such as a menu, dropdown, context menu or tooltip.
///
/// A popup is placed relative to an anchor rectangle on its parent window rather than at an
/// absolute screen position. The platform resolves the final position, so this works both on
/// systems where the compositor owns window placement (Wayland) and on platforms with absolute
/// coordinates.
///
/// The popup's size comes from [`WindowOptions::window_bounds`](crate::WindowOptions), whose
/// origin is ignored. All coordinates are in logical pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupOptions {
    /// The window the popup is anchored to.
    pub parent: AnyWindowHandle,

    /// The rectangle the popup is positioned relative to, in the parent window's coordinate
    /// space (the same space element bounds are in). For example, a dropdown menu uses the
    /// bounds of the button that opened it.
    pub anchor_rect: Bounds<Pixels>,

    /// Which point of [`Self::anchor_rect`] the popup is anchored to.
    pub anchor: PopupAnchor,

    /// The direction in which the popup extends away from the anchor point. A dropdown that
    /// drops below its button anchors to [`PopupAnchor::BottomLeft`] with a gravity of
    /// [`PopupGravity::BottomRight`] so it grows down and to the right.
    pub gravity: PopupGravity,

    /// How the platform may adjust the popup if the requested placement would put it off-screen.
    pub constraint_adjustment: PopupConstraintAdjustment,

    /// An additional offset applied to the popup after anchoring.
    pub offset: Point<Pixels>,

    /// Whether the popup should take an explicit input grab.
    ///
    /// Grabbing popups behave like menus: they take keyboard focus and are dismissed when the
    /// user clicks outside of them or presses a dismissing key. Use it for menus and comboboxes,
    /// not for tooltips or other passive popups.
    ///
    /// A grab must be requested while the triggering input is still active, in practice the
    /// press of the mouse button that opens the popup. Open grabbing popups from a mouse-down
    /// handler rather than a click handler, otherwise the grab is refused.
    ///
    /// Automatic dismissal only covers input aimed at other applications. A click elsewhere in
    /// your own application still reaches it as usual, so closing the popup in that case is up
    /// to you. Nested grabbing popups must be closed in the reverse order they were opened.
    pub grab: bool,
}

/// The point of the anchor rectangle that a popup is anchored to.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PopupAnchor {
    /// Anchor to the center of the anchor rectangle.
    #[default]
    Center,
    /// Anchor to the center of the top edge.
    Top,
    /// Anchor to the center of the bottom edge.
    Bottom,
    /// Anchor to the center of the left edge.
    Left,
    /// Anchor to the center of the right edge.
    Right,
    /// Anchor to the top-left corner.
    TopLeft,
    /// Anchor to the bottom-left corner.
    BottomLeft,
    /// Anchor to the top-right corner.
    TopRight,
    /// Anchor to the bottom-right corner.
    BottomRight,
}

/// The direction in which a popup extends away from its anchor point.
///
/// For instance, a gravity of [`PopupGravity::BottomRight`] places the popup below and to the
/// right of the anchor point.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PopupGravity {
    /// The popup is centered over the anchor point.
    #[default]
    Center,
    /// The popup extends upwards from the anchor point.
    Top,
    /// The popup extends downwards from the anchor point.
    Bottom,
    /// The popup extends to the left of the anchor point.
    Left,
    /// The popup extends to the right of the anchor point.
    Right,
    /// The popup extends up and to the left of the anchor point.
    TopLeft,
    /// The popup extends down and to the left of the anchor point.
    BottomLeft,
    /// The popup extends up and to the right of the anchor point.
    TopRight,
    /// The popup extends down and to the right of the anchor point.
    BottomRight,
}

bitflags! {
    /// How a popup may be adjusted by the platform if the requested placement would put it
    /// off-screen. If no flags are set, the popup is placed exactly as requested and may be
    /// clipped.
    #[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
    pub struct PopupConstraintAdjustment: u32 {
        /// The popup may be slid horizontally to stay on-screen.
        const SLIDE_X = 1;
        /// The popup may be slid vertically to stay on-screen.
        const SLIDE_Y = 2;
        /// The popup's anchor and gravity may be flipped horizontally to stay on-screen.
        const FLIP_X = 4;
        /// The popup's anchor and gravity may be flipped vertically to stay on-screen.
        const FLIP_Y = 8;
        /// The popup may be shrunk horizontally to stay on-screen.
        const RESIZE_X = 16;
        /// The popup may be shrunk vertically to stay on-screen.
        const RESIZE_Y = 32;
    }
}

/// Returned when the current platform has no native popup implementation yet.
///
/// Native popups are separate from gpui's in-window popovers, which are drawn as elements inside
/// an existing window. A caller that wants a popup on every platform should treat this error as
/// a cue to fall back to that in-window rendering.
#[derive(Debug, Error)]
#[error("popups are not supported on this platform")]
pub struct PopupNotSupportedError;

impl PopupAnchor {
    /// The anchor point as a share of the anchor rectangle's width and height.
    fn share(self) -> (f32, f32) {
        match self {
            Self::Center => (0.5, 0.5),
            Self::Top => (0.5, 0.),
            Self::Bottom => (0.5, 1.),
            Self::Left => (0., 0.5),
            Self::Right => (1., 0.5),
            Self::TopLeft => (0., 0.),
            Self::BottomLeft => (0., 1.),
            Self::TopRight => (1., 0.),
            Self::BottomRight => (1., 1.),
        }
    }
}

impl PopupGravity {
    /// The share of the popup's width and height that lies before the anchor point.
    fn share(self) -> (f32, f32) {
        match self {
            Self::Center => (0.5, 0.5),
            Self::Top => (0.5, 1.),
            Self::Bottom => (0.5, 0.),
            Self::Left => (1., 0.5),
            Self::Right => (0., 0.5),
            Self::TopLeft => (1., 1.),
            Self::BottomLeft => (1., 0.),
            Self::TopRight => (0., 1.),
            Self::BottomRight => (0., 0.),
        }
    }
}

impl PopupOptions {
    /// Where a popup of `size` goes on a platform that places windows itself. `parent` is the
    /// origin of the parent window's content and `area` what the popup has to stay in, both in
    /// one coordinate space. A flip is tried first, then a slide, then a resize, as xdg-shell
    /// has it.
    pub fn place(
        &self,
        parent: Point<Pixels>,
        size: Size<Pixels>,
        area: Bounds<Pixels>,
    ) -> Bounds<Pixels> {
        use PopupConstraintAdjustment as Adjust;
        let (anchor, gravity) = (self.anchor.share(), self.gravity.share());
        let rect = self.anchor_rect;
        let may = |flag| self.constraint_adjustment.contains(flag);
        let (x, width) = place_axis(
            (parent.x.0 + rect.origin.x.0, rect.size.width.0),
            (anchor.0, gravity.0, self.offset.x.0),
            size.width.0,
            (area.origin.x.0, area.origin.x.0 + area.size.width.0),
            (
                may(Adjust::FLIP_X),
                may(Adjust::SLIDE_X),
                may(Adjust::RESIZE_X),
            ),
        );
        let (y, height) = place_axis(
            (parent.y.0 + rect.origin.y.0, rect.size.height.0),
            (anchor.1, gravity.1, self.offset.y.0),
            size.height.0,
            (area.origin.y.0, area.origin.y.0 + area.size.height.0),
            (
                may(Adjust::FLIP_Y),
                may(Adjust::SLIDE_Y),
                may(Adjust::RESIZE_Y),
            ),
        );
        Bounds::new(
            Point::new(Pixels(x), Pixels(y)),
            Size::new(Pixels(width), Pixels(height)),
        )
    }
}

/// One axis of [`PopupOptions::place`]: the popup's start and length.
fn place_axis(
    (rect, rect_len): (f32, f32),
    (anchor, gravity, offset): (f32, f32, f32),
    len: f32,
    (low, high): (f32, f32),
    (flip, slide, resize): (bool, bool, bool),
) -> (f32, f32) {
    let at =
        |anchor: f32, gravity: f32, offset: f32| rect + anchor * rect_len - gravity * len + offset;
    let fits = |start: f32| start >= low && start + len <= high;
    let mut start = at(anchor, gravity, offset);
    if flip && !fits(start) {
        let flipped = at(1. - anchor, 1. - gravity, -offset);
        if fits(flipped) {
            start = flipped;
        }
    }
    if slide && !fits(start) {
        start = start.min(high - len).max(low);
    }
    if resize && !fits(start) {
        let end = (start + len).min(high);
        start = start.max(low);
        return (start, (end - start).max(1.));
    }
    (start, len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Empty, WindowHandle, WindowId, bounds, point, px, size};

    fn menu(adjust: PopupConstraintAdjustment) -> PopupOptions {
        PopupOptions {
            parent: WindowHandle::<Empty>::new(WindowId::from(1)).into(),
            anchor_rect: bounds(point(px(30.), px(40.)), size(px(10.), px(20.))),
            anchor: PopupAnchor::BottomLeft,
            gravity: PopupGravity::BottomRight,
            constraint_adjustment: adjust,
            offset: point(px(0.), px(2.)),
            grab: true,
        }
    }

    #[test]
    fn a_popup_is_placed_from_its_anchor_then_flipped_slid_and_shrunk_into_the_area() {
        use PopupConstraintAdjustment as Adjust;
        let area = bounds(point(px(0.), px(0.)), size(px(1000.), px(500.)));
        let popup = size(px(200.), px(100.));
        let at = |options: &PopupOptions, x: f32, y: f32, size| {
            options.place(point(px(x), px(y)), size, area)
        };

        // Below the anchor's bottom left corner, the offset added.
        let free = menu(Adjust::empty());
        assert_eq!(
            at(&free, 100., 100., popup),
            bounds(point(px(130.), px(162.)), popup)
        );
        // Nothing allowed: it hangs past the area.
        assert_eq!(
            at(&free, 900., 400., popup).origin,
            point(px(930.), px(462.))
        );
        // Flipped above the anchor and to its left, the offset turned round.
        let flip = menu(Adjust::FLIP_X | Adjust::FLIP_Y);
        assert_eq!(
            at(&flip, 900., 400., popup).origin,
            point(px(740.), px(338.))
        );
        // Slid back in where a flip is not allowed.
        let slide = menu(Adjust::SLIDE_X | Adjust::SLIDE_Y);
        assert_eq!(
            at(&slide, 900., 400., popup).origin,
            point(px(800.), px(400.))
        );
        // A flip that does not fit either is not taken, the slide is.
        let tall = size(px(200.), px(480.));
        let both = menu(Adjust::FLIP_Y | Adjust::SLIDE_Y);
        assert_eq!(at(&both, 100., 100., tall).origin.y, px(20.));
        // Too tall for the area: cut to what is left of it.
        let shrink = menu(Adjust::RESIZE_Y);
        assert_eq!(
            at(&shrink, 100., 100., tall),
            bounds(point(px(130.), px(162.)), size(px(200.), px(338.)))
        );
        let centred = PopupOptions {
            anchor: PopupAnchor::Center,
            gravity: PopupGravity::Center,
            offset: point(px(0.), px(0.)),
            ..free
        };
        assert_eq!(
            at(&centred, 100., 100., popup).origin,
            point(px(35.), px(100.))
        );
    }
}
