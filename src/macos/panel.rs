//! The floating glass window the picker lives in, placed like Spotlight's.

use super::shortcut;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSGlassEffectView, NSPanel, NSScreen,
    NSStatusWindowLevel, NSView, NSWindowSharingType, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::cell::RefCell;

/// What to do when ⌘ and a digit are pressed, given the position of the row
/// they open, counting from 0.
type ShortcutHandler = Box<dyn Fn(usize)>;

pub const WIDTH: f64 = 600.0;
const CORNER_RADIUS: f64 = 26.0;
/// How far up a screen the panel's top edge is, as a part of its height.
const TOP: f64 = 0.78;

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "DoormanPanel"]
    #[ivars = RefCell<Option<ShortcutHandler>>]
    pub struct Panel;

    impl Panel {
        // Borderless windows refuse keyboard focus unless they say otherwise.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            match (shortcut_position(event), &*self.ivars().borrow()) {
                (Some(position), Some(on_shortcut)) => {
                    on_shortcut(position);
                    true
                }
                _ => unsafe { msg_send![super(self), performKeyEquivalent: event] },
            }
        }
    }
);

impl Panel {
    /// A borderless, shadowed panel whose whole surface is glass behind
    /// `content`.
    pub fn new(content: &NSView, mtm: MainThreadMarker) -> Retained<Self> {
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, 100.0));
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let backing = NSBackingStoreType::Buffered;
        let panel: Retained<Self> = unsafe {
            msg_send![super(Self::alloc(mtm).set_ivars(RefCell::new(None))), initWithContentRect: rect, styleMask: style, backing: backing, defer: false]
        };
        panel.float_over_everything();
        panel.setContentView(Some(&glass_around(content, mtm)));
        panel
    }

    /// Call `handler` with the position of the row to open when ⌘ and its
    /// digit are pressed.
    pub fn on_shortcut(&self, handler: ShortcutHandler) {
        *self.ivars().borrow_mut() = Some(handler);
    }

    fn float_over_everything(&self) {
        // Retained owns the panel, so closing it must not free it as well.
        unsafe { self.setReleasedWhenClosed(false) };
        self.setOpaque(false);
        self.setBackgroundColor(Some(&NSColor::clearColor()));
        self.setHasShadow(true);
        self.setLevel(NSStatusWindowLevel);
        // Keeps it out of screen sharing. Apps calling ScreenCaptureKit
        // themselves reportedly still capture it since macOS 15.
        self.setSharingType(NSWindowSharingType::None);
    }

    /// Make the panel `height` tall, centered in `screen` with its top edge
    /// where Spotlight's is.
    pub fn place(&self, height: f64, screen: NSRect) {
        let x = screen.origin.x + (screen.size.width - WIDTH) / 2.0;
        let bottom = screen.origin.y + room_below_top(screen) - height;
        let frame = NSRect::new(NSPoint::new(x, bottom), NSSize::new(WIDTH, height));
        self.setFrame_display(frame, true);
    }
}

/// How tall a panel can be before it runs off the bottom of `screen`.
pub fn room_below_top(screen: NSRect) -> f64 {
    screen.size.height * TOP
}

/// The part of the screen under the pointer that the menu bar and the Dock
/// leave free.
pub fn visible_under_pointer(mtm: MainThreadMarker) -> NSRect {
    screen_under_pointer(mtm).visibleFrame()
}

fn glass_around(content: &NSView, mtm: MainThreadMarker) -> Retained<NSGlassEffectView> {
    let glass = NSGlassEffectView::new(mtm);
    glass.setCornerRadius(CORNER_RADIUS);
    glass.setContentView(Some(content));
    clip_to_corners(&glass);
    glass
}

/// Keep `glass` from drawing outside its curve. While its window is active it
/// casts a faint shadow there, and macOS would outline the window around that:
/// a square behind the rounded corners.
fn clip_to_corners(glass: &NSGlassEffectView) {
    glass.setWantsLayer(true);
    let layer = glass.layer().expect("a view that wants a layer has one");
    layer.setCornerRadius(CORNER_RADIUS);
    layer.setMasksToBounds(true);
}

fn screen_under_pointer(mtm: MainThreadMarker) -> Retained<NSScreen> {
    let pointer = NSEvent::mouseLocation();
    let screens = NSScreen::screens(mtm);
    let under_pointer = |screen: &Retained<NSScreen>| contains(screen.frame(), pointer);
    let found = screens.iter().find(under_pointer);
    found.unwrap_or_else(|| screens.objectAtIndex(0))
}

fn contains(rect: NSRect, point: NSPoint) -> bool {
    let (x, y) = (point.x - rect.origin.x, point.y - rect.origin.y);
    (0.0..rect.size.width).contains(&x) && (0.0..rect.size.height).contains(&y)
}

fn shortcut_position(event: &NSEvent) -> Option<usize> {
    // Shift still counts here, whatever the name says.
    let typed = event.charactersIgnoringModifiers()?.to_string();
    shortcut::position(&typed, event.keyCode(), event.modifierFlags())
}
