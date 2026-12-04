//! The picker for one link: type to filter, arrows to move, Return or a
//! click to open, Escape or a click elsewhere to cancel.

use super::{
    drag::{self, Drag},
    row,
    rows::Rows,
    views::PickerViews,
};
use doorman::{choice::Choice, launch, order, timing};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{ProtocolObject, Sel},
    sel,
};
use objc2_app_kit::{
    NSApplication, NSBox, NSClickGestureRecognizer, NSControl, NSControlTextEditingDelegate,
    NSPanGestureRecognizer, NSTextFieldDelegate, NSTextView, NSWindowDelegate,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol};
use std::cell::{Cell, RefCell};

pub struct State {
    url: String,
    choices: RefCell<Vec<Choice>>,
    views: PickerViews,
    rows: Rows,
    drag: Drag,
    finished: Cell<bool>,
    on_finish: Box<dyn Fn()>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DoormanController"]
    #[ivars = State]
    pub struct Picker;

    unsafe impl NSObjectProtocol for Picker {}

    unsafe impl NSControlTextEditingDelegate for Picker {
        #[unsafe(method(controlTextDidChange:))]
        fn search_changed(&self, _notification: &NSNotification) {
            self.show_matching_rows();
        }

        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn key_pressed(&self, _control: &NSControl, _text: &NSTextView, command: Sel) -> bool {
            self.handle_key(command)
        }
    }

    unsafe impl NSTextFieldDelegate for Picker {}

    unsafe impl NSWindowDelegate for Picker {
        #[unsafe(method(windowDidResignKey:))]
        fn lost_focus(&self, _notification: &NSNotification) {
            self.finish(None);
        }
    }

    impl Picker {
        #[unsafe(method(rowClicked:))]
        fn row_clicked(&self, click: &NSClickGestureRecognizer) {
            let Some(row) = click.view() else { return };
            // A click on the handle is a drag that went nowhere.
            if !row::is_on_handle(click.locationInView(Some(&row)).x) {
                self.finish(self.ivars().rows.choice_of(&row));
            }
        }

        #[unsafe(method(rowsDragged:))]
        fn rows_dragged(&self, pan: &NSPanGestureRecognizer) {
            let state = self.ivars();
            let move_row = |from, to| self.move_row(from, to);
            let drop = || doorman::save_order(&state.choices.borrow());
            state.drag.follow(pan, &state.rows, move_row, drop);
        }
    }
);

impl Picker {
    /// Show the picker for `url`; `on_finish` runs once it is gone, picked
    /// or not.
    pub fn show(
        url: &str,
        choices: Vec<Choice>,
        on_finish: Box<dyn Fn()>,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let views = PickerViews::new(url, mtm);
        timing::mark("views built");
        let rows = Rows::new(views.rows.clone());
        let (url, finished) = (url.into(), Cell::new(false));
        let choices = RefCell::new(choices);
        let state = State {
            url,
            choices,
            views,
            rows,
            drag: Drag::default(),
            finished,
            on_finish,
        };
        let this: Retained<Self> =
            unsafe { msg_send![super(Self::alloc(mtm).set_ivars(state)), init] };
        this.listen_to_views();
        this.show_matching_rows();
        timing::mark("rows built");
        this.bring_to_front();
        this
    }

    fn listen_to_views(&self) {
        let views = &self.ivars().views;
        unsafe {
            views
                .search
                .setDelegate(Some(ProtocolObject::from_ref(self)))
        };
        views
            .panel
            .setDelegate(Some(ProtocolObject::from_ref(self)));
        let picker = self.retain();
        let open_row = move |number: usize| picker.open_row(number - 1);
        views.panel.on_shortcut(Box::new(open_row));
        // On the stack, which stays while rows are rebuilt under the pointer.
        unsafe { drag::listen(&views.rows, self, sel!(rowsDragged:), self.mtm()) };
    }

    /// Put the choice at `from` where `to` is, and show it highlighted.
    fn move_row(&self, from: usize, to: usize) {
        order::move_choice(&mut self.ivars().choices.borrow_mut(), from, to);
        self.show_matching_rows();
        self.ivars().rows.highlight_choice(to);
        self.ivars().views.rows.layoutSubtreeIfNeeded();
    }

    /// Open the row at `position`, if the filter left that many.
    fn open_row(&self, position: usize) {
        if let Some(choice) = self.ivars().rows.choice_at(position) {
            self.finish(Some(choice));
        }
    }

    fn bring_to_front(&self) {
        let views = &self.ivars().views;
        // Since macOS 14 activate() is only a request, which a background
        // app gets refused, and then the panel gets no keyboard.
        #[allow(deprecated)]
        NSApplication::sharedApplication(self.mtm()).activateIgnoringOtherApps(true);
        views.panel.makeKeyAndOrderFront(None);
        views.panel.makeFirstResponder(Some(&views.search));
    }

    fn handle_key(&self, command: Sel) -> bool {
        let rows = &self.ivars().rows;
        match command {
            c if c == sel!(moveDown:) => rows.move_highlight(true),
            c if c == sel!(moveUp:) => rows.move_highlight(false),
            // Return with nothing matching leaves the picker up to search again.
            c if c == sel!(insertNewline:) => rows
                .highlighted_choice()
                .map_or((), |c| self.finish(Some(c))),
            c if c == sel!(cancelOperation:) => self.finish(None),
            _ => return false,
        }
        true
    }

    fn show_matching_rows(&self) {
        let query = self.ivars().views.search.stringValue().to_string();
        let choices = self.ivars().choices.borrow();
        let matching = (0..choices.len()).filter(|&i| choices[i].matches(&query));
        let rows = matching
            .enumerate()
            .map(|(position, i)| (self.clickable_row(&choices[i], position), i));
        self.ivars().rows.replace(rows.collect());
        let views = &self.ivars().views;
        views.panel.fit_and_place(&views.content);
    }

    /// The row at `position`, answering clicks and, among the first nine,
    /// to ⌘ and its number.
    fn clickable_row(&self, choice: &Choice, position: usize) -> Retained<NSBox> {
        let shortcut = (position < 9).then_some(position + 1);
        let row = row::choice_row(choice, shortcut, self.mtm());
        let click = NSClickGestureRecognizer::alloc(self.mtm());
        let action = Some(sel!(rowClicked:));
        let click =
            unsafe { NSClickGestureRecognizer::initWithTarget_action(click, Some(self), action) };
        row.addGestureRecognizer(&click);
        row
    }

    /// Open the chosen choice, if any, then go away; only the first call
    /// counts, since hiding the panel also reports it lost focus.
    fn finish(&self, choice: Option<usize>) {
        if self.ivars().finished.replace(true) {
            return;
        }
        if let Some(i) = choice {
            self.launch(i);
        }
        self.ivars().views.panel.orderOut(None);
        (self.ivars().on_finish)();
    }

    fn launch(&self, choice: usize) {
        let choice = &self.ivars().choices.borrow()[choice];
        if let Err(error) = launch::open(&choice.target, &self.ivars().url) {
            eprintln!("doorman: could not open {}: {error}", choice.title());
        }
    }
}
