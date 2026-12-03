//! The floating glass window the picker lives in, placed like Spotlight's.

use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSEventModifierFlags, NSGlassEffectView, NSPanel,
    NSScreen, NSStatusWindowLevel, NSView, NSWindowSharingType, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::cell::RefCell;

/// What to do when ⌘1 to ⌘9 is pressed, given the number.
type ShortcutHandler = Box<dyn Fn(usize)>;

pub const WIDTH: f64 = 600.0;
const CORNER_RADIUS: f64 = 26.0;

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
            match (shortcut_number(event), &*self.ivars().borrow()) {
                (Some(number), Some(on_shortcut)) => {
                    on_shortcut(number);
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

    /// Call `handler` with the number when ⌘1 to ⌘9 is pressed.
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

    /// Size the panel to `content` and keep its top edge where Spotlight's
    /// is, on the screen under the pointer.
    pub fn fit_and_place(&self, content: &NSView) {
        let height = content.fittingSize().height;
        let screen = screen_under_pointer(self.mtm()).visibleFrame();
        let x = screen.origin.x + (screen.size.width - WIDTH) / 2.0;
        let top = screen.origin.y + screen.size.height * 0.78;
        let frame = NSRect::new(NSPoint::new(x, top - height), NSSize::new(WIDTH, height));
        self.setFrame_display(frame, true);
    }
}

fn glass_around(content: &NSView, mtm: MainThreadMarker) -> Retained<NSGlassEffectView> {
    let glass = NSGlassEffectView::new(mtm);
    glass.setCornerRadius(CORNER_RADIUS);
    glass.setContentView(Some(content));
    glass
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

fn shortcut_number(event: &NSEvent) -> Option<usize> {
    let modifiers = event.modifierFlags() & NSEventModifierFlags::DeviceIndependentFlagsMask;
    let key = event.charactersIgnoringModifiers()?.to_string();
    command_number(modifiers == NSEventModifierFlags::Command, &key)
}

/// 1 to 9 for ⌘1 to ⌘9 with no other modifier held.
fn command_number(command_only: bool, key: &str) -> Option<usize> {
    let number = key.parse().ok().filter(|n| (1..=9).contains(n));
    number.filter(|_| command_only)
}

#[cfg(test)]
mod tests {
    use super::command_number;

    #[test]
    fn reads_command_and_a_digit_from_one_to_nine() {
        assert_eq!(command_number(true, "3"), Some(3));
        assert_eq!(command_number(true, "0"), None);
        assert_eq!(command_number(true, "c"), None);
        assert_eq!(command_number(false, "3"), None);
    }
}
