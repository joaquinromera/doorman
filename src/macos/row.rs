//! One Spotlight-style row: the profile's picture or the browser's icon, the
//! profile in big type and the browser in small type under it.

use super::{avatar, panel};
use doorman::choice::Choice;
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{
    NSBox, NSBoxType, NSColor, NSFont, NSImage, NSImageView, NSLayoutAttribute, NSStackView,
    NSStackViewGravity, NSTextField, NSTitlePosition, NSUserInterfaceLayoutOrientation, NSView,
};
use objc2_foundation::{NSEdgeInsets, NSPoint, NSSize, NSString};

const HEIGHT: f64 = 56.0;
const INSET: f64 = 12.0;
/// Marks a row's handle, to find it among the row's views.
const HANDLE_TAG: isize = 0x68616e64;
/// The handle's size, roomier than its symbol to make it easy to grab.
const HANDLE_SIZE: NSSize = NSSize::new(28.0, 40.0);

/// A row for `choice`, not highlighted, showing its ⌘ shortcut if it has one.
pub fn choice_row(
    choice: &Choice,
    shortcut: Option<usize>,
    mtm: MainThreadMarker,
) -> Retained<NSBox> {
    let content = NSStackView::new(mtm);
    content.setSpacing(12.0);
    content.setEdgeInsets(NSEdgeInsets {
        top: 0.0,
        left: 10.0,
        bottom: 0.0,
        right: 10.0,
    });
    let icon = avatar::choice_icon(choice, mtm);
    fix_size(&icon, avatar::SIZE, avatar::SIZE);
    content.addView_inGravity(&icon, NSStackViewGravity::Leading);
    content.addView_inGravity(&titles(choice, mtm), NSStackViewGravity::Leading);
    if let Some(number) = shortcut {
        let hint = label(
            &format!("⌘{number}"),
            13.0,
            &NSColor::tertiaryLabelColor(),
            mtm,
        );
        content.addView_inGravity(&hint, NSStackViewGravity::Trailing);
    }
    if let Some(handle) = handle(mtm) {
        content.addView_inGravity(&handle, NSStackViewGravity::Trailing);
    }
    let row = rounded_box(&content, mtm);
    fix_size(&row, panel::WIDTH - 2.0 * INSET, HEIGHT);
    row
}

/// Whether `point`, in `view`'s coordinates, is on `row`'s handle.
pub fn is_on_handle(row: &NSView, point: NSPoint, view: &NSView) -> bool {
    let Some(handle) = row.viewWithTag(HANDLE_TAG) else {
        return false;
    };
    let point = handle.convertPoint_fromView(point, Some(view));
    handle.mouse_inRect(point, handle.bounds())
}

fn handle(mtm: MainThreadMarker) -> Option<Retained<NSImageView>> {
    let name = NSString::from_str("line.3.horizontal");
    let label = NSString::from_str("Drag to reorder");
    let symbol = NSImage::imageWithSystemSymbolName_accessibilityDescription(&name, Some(&label))?;
    let handle = NSImageView::imageViewWithImage(&symbol, mtm);
    handle.setContentTintColor(Some(&NSColor::tertiaryLabelColor()));
    handle.setTag(HANDLE_TAG);
    fix_size(&handle, HANDLE_SIZE.width, HANDLE_SIZE.height);
    Some(handle)
}

/// Show `row` as the one Return would open, like Spotlight's grey pill.
pub fn set_highlighted(row: &NSBox, highlighted: bool) {
    let fill = if highlighted {
        NSColor::quaternaryLabelColor()
    } else {
        NSColor::clearColor()
    };
    row.setFillColor(&fill);
}

fn rounded_box(content: &NSView, mtm: MainThreadMarker) -> Retained<NSBox> {
    let row = NSBox::new(mtm);
    row.setBoxType(NSBoxType::Custom);
    row.setTitlePosition(NSTitlePosition::NoTitle);
    row.setBorderWidth(0.0);
    row.setCornerRadius(14.0);
    row.setContentViewMargins(NSSize::new(0.0, 0.0));
    row.setContentView(Some(content));
    set_highlighted(&row, false);
    row
}

fn titles(choice: &Choice, mtm: MainThreadMarker) -> Retained<NSStackView> {
    let stack = NSStackView::new(mtm);
    stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    stack.setAlignment(NSLayoutAttribute::Leading);
    stack.setSpacing(1.0);
    stack.addArrangedSubview(&label(choice.title(), 16.0, &NSColor::labelColor(), mtm));
    if !choice.subtitle().is_empty() {
        let grey = NSColor::secondaryLabelColor();
        stack.addArrangedSubview(&label(choice.subtitle(), 12.0, &grey, mtm));
    }
    stack
}

pub fn label(
    text: &str,
    size: f64,
    color: &NSColor,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(&NSFont::systemFontOfSize(size)));
    label.setTextColor(Some(color));
    label
}

fn fix_size(view: &NSView, width: f64, height: f64) {
    view.widthAnchor()
        .constraintEqualToConstant(width)
        .setActive(true);
    view.heightAnchor()
        .constraintEqualToConstant(height)
        .setActive(true);
}
