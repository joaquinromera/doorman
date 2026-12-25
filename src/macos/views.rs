//! The views of one picker, laid out like Spotlight: a search field, the
//! link being opened, a divider, then the rows.

use super::{
    panel::{self, Panel},
    row,
    scrolled_rows::ScrolledRows,
};
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSApplication, NSBox, NSBoxType, NSColor, NSFocusRingType, NSFont, NSImageView,
    NSLayoutAttribute, NSLineBreakMode, NSStackView, NSTextField, NSUserInterfaceLayoutOrientation,
};
use objc2_foundation::{NSEdgeInsets, NSString};

pub struct PickerViews {
    pub panel: Retained<Panel>,
    pub search: Retained<NSTextField>,
    /// Holds the rows; the picker swaps them as the search changes.
    pub rows: Retained<NSStackView>,
    /// Shows as many of the rows as may show at once.
    pub scrolled_rows: ScrolledRows,
    /// Everything inside the glass, which the panel sizes itself to.
    content: Retained<NSStackView>,
}

impl PickerViews {
    pub fn new(url: &str, mtm: MainThreadMarker) -> Self {
        let search = search_field(mtm);
        let rows = vertical_stack(2.0, mtm);
        // As wide as the rows and the margin after them, where the scroller goes.
        let scrolled_rows = ScrolledRows::new(rows.clone(), panel::WIDTH - 12.0, mtm);
        let content = vertical_stack(10.0, mtm);
        content.setEdgeInsets(NSEdgeInsets {
            top: 18.0,
            left: 12.0,
            bottom: 12.0,
            right: 0.0,
        });
        content.addArrangedSubview(&search_bar(&search, mtm));
        content.addArrangedSubview(&link_label(url, mtm));
        content.addArrangedSubview(&divider(mtm));
        content.addArrangedSubview(scrolled_rows.view());
        let panel = Panel::new(&content, mtm);
        Self {
            panel,
            search,
            rows,
            scrolled_rows,
            content,
        }
    }

    /// Size the panel to what is in it, on the screen under the pointer,
    /// with no more rows showing than the screen has room for.
    pub fn fit(&self) {
        let screen = panel::visible_under_pointer(self.panel.mtm());
        let others = self.content.fittingSize().height - self.scrolled_rows.height();
        self.scrolled_rows
            .fit(panel::room_below_top(screen) - others);
        self.panel
            .place(others + self.scrolled_rows.height(), screen);
    }

    /// Show the panel over every app, with the keyboard in the search field,
    /// and hint at rows below the ones that show.
    pub fn bring_to_front(&self) {
        let app = NSApplication::sharedApplication(self.panel.mtm());
        // Hidden since an earlier picker, maybe.
        app.unhideWithoutActivation();
        // Since macOS 14 activate() is only a request, which a background
        // app gets refused, and then the panel gets no keyboard.
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
        self.panel.makeKeyAndOrderFront(None);
        self.panel.makeFirstResponder(Some(&self.search));
        self.scrolled_rows.flash_scroller();
    }
}

fn vertical_stack(spacing: f64, mtm: MainThreadMarker) -> Retained<NSStackView> {
    let stack = NSStackView::new(mtm);
    stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    stack.setAlignment(NSLayoutAttribute::Leading);
    stack.setSpacing(spacing);
    stack
}

fn search_bar(search: &NSTextField, mtm: MainThreadMarker) -> Retained<NSStackView> {
    let bar = NSStackView::new(mtm);
    bar.setSpacing(10.0);
    bar.setEdgeInsets(NSEdgeInsets {
        top: 0.0,
        left: 12.0,
        bottom: 0.0,
        right: 12.0,
    });
    let magnifier = NSString::from_str("magnifyingglass");
    let symbol = objc2_app_kit::NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &magnifier, None,
    );
    if let Some(symbol) = symbol {
        bar.addArrangedSubview(&NSImageView::imageViewWithImage(&symbol, mtm));
    }
    bar.addArrangedSubview(search);
    bar
}

fn search_field(mtm: MainThreadMarker) -> Retained<NSTextField> {
    let search = NSTextField::new(mtm);
    search.setBordered(false);
    search.setDrawsBackground(false);
    search.setFocusRingType(NSFocusRingType::None);
    search.setFont(Some(&NSFont::systemFontOfSize(24.0)));
    search.setPlaceholderString(Some(&NSString::from_str("Open with…")));
    search
        .widthAnchor()
        .constraintEqualToConstant(500.0)
        .setActive(true);
    search
}

/// The link, shortened in the middle so both its site and its end show.
fn link_label(url: &str, mtm: MainThreadMarker) -> Retained<NSStackView> {
    let link = row::label(url, 12.0, &NSColor::secondaryLabelColor(), mtm);
    link.setLineBreakMode(NSLineBreakMode::ByTruncatingMiddle);
    link.widthAnchor()
        .constraintLessThanOrEqualToConstant(540.0)
        .setActive(true);
    let line = NSStackView::new(mtm);
    line.setEdgeInsets(NSEdgeInsets {
        top: 0.0,
        left: 14.0,
        bottom: 0.0,
        right: 14.0,
    });
    line.addArrangedSubview(&link);
    line
}

fn divider(mtm: MainThreadMarker) -> Retained<NSBox> {
    let divider = NSBox::new(mtm);
    divider.setBoxType(NSBoxType::Separator);
    divider
        .widthAnchor()
        .constraintEqualToConstant(super::panel::WIDTH - 24.0)
        .setActive(true);
    divider
}
