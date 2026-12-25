//! The picker for one link: type to filter, arrows to move, Return or a
//! click to open, Escape or a click elsewhere to cancel.

use super::{
    drag::{self, Drag},
    main_thread, row,
    rows::Rows,
    shortcut,
    views::PickerViews,
};
use doorman::{choice::Choice, timing};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{ProtocolObject, Sel},
    sel,
};
use objc2_app_kit::{
    NSBox, NSClickGestureRecognizer, NSControl, NSControlTextEditingDelegate, NSGestureRecognizer,
    NSGestureRecognizerDelegate, NSPanGestureRecognizer, NSTextFieldDelegate, NSTextView,
    NSWindowDelegate,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol};
use std::cell::{Cell, RefCell};

mod reorder;

pub struct State {
    choices: RefCell<Vec<Choice>>,
    views: PickerViews,
    rows: Rows,
    drag: Drag,
    finished: Cell<bool>,
    answers: Answers,
}

/// What the picker asks of the app, and tells it.
pub struct Answers {
    /// Open the link with what was picked.
    pub on_pick: Box<dyn Fn(&Choice)>,
    /// The picker is gone, picked or not.
    pub on_finish: Box<dyn Fn()>,
    /// Whether a browser may come forward by itself now. The keyboard is then
    /// no sign that the user left the picker.
    pub browser_may_come: Box<dyn Fn() -> bool>,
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
            self.ivars().views.scrolled_rows.scroll_to_top();
        }

        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn key_pressed(&self, _control: &NSControl, _text: &NSTextView, command: Sel) -> bool {
            self.handle_key(command)
        }
    }

    unsafe impl NSTextFieldDelegate for Picker {}

    unsafe impl NSGestureRecognizerDelegate for Picker {
        #[unsafe(method(gestureRecognizerShouldBegin:))]
        fn drag_may_begin(&self, gesture: &NSGestureRecognizer) -> bool {
            let pan = gesture.downcast_ref::<NSPanGestureRecognizer>();
            pan.is_some_and(|pan| drag::grabbed(pan, &self.ivars().rows).is_some())
        }
    }

    unsafe impl NSWindowDelegate for Picker {
        #[unsafe(method(windowDidResignKey:))]
        fn lost_focus(&self, _notification: &NSNotification) {
            if (self.ivars().answers.browser_may_come)() {
                self.take_keyboard_back();
            } else {
                self.finish(None);
            }
        }
    }

    impl Picker {
        #[unsafe(method(rowClicked:))]
        fn row_clicked(&self, click: &NSClickGestureRecognizer) {
            let Some(row) = click.view() else { return };
            // A click on the handle is a drag that went nowhere.
            if !row::is_on_handle(&row, click.locationInView(Some(&row)), &row) {
                self.finish(self.ivars().rows.choice_of(&row));
            }
        }

        #[unsafe(method(rowsDragged:))]
        fn rows_dragged(&self, pan: &NSPanGestureRecognizer) {
            let state = self.ivars();
            state.drag.follow(pan, &state.rows, self);
        }
    }
);

impl Picker {
    /// Show the picker for `url`.
    pub fn show(
        url: &str,
        choices: Vec<Choice>,
        answers: Answers,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let views = PickerViews::new(url, mtm);
        timing::mark("views built");
        let rows = Rows::new(views.rows.clone());
        let finished = Cell::new(false);
        let choices = RefCell::new(choices);
        let state = State {
            choices,
            views,
            rows,
            drag: Drag::default(),
            finished,
            answers,
        };
        let this: Retained<Self> =
            unsafe { msg_send![super(Self::alloc(mtm).set_ivars(state)), init] };
        this.listen_to_views();
        this.show_matching_rows();
        this.ivars().views.scrolled_rows.scroll_to_top();
        timing::mark("rows built");
        this.ivars().views.bring_to_front();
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
        let open_row = move |position| picker.open_row(position);
        views.panel.on_shortcut(Box::new(open_row));
        // On the stack, which stays while rows are rebuilt under the pointer.
        let (dragged, delegate) = (
            (self.as_ref(), sel!(rowsDragged:)),
            ProtocolObject::from_ref(self),
        );
        unsafe { drag::listen(&views.rows, dragged, delegate, self.mtm()) };
    }

    /// Open the row at `position`, if the filter left that many.
    fn open_row(&self, position: usize) {
        if let Some(choice) = self.ivars().rows.choice_at(position) {
            self.finish(Some(choice));
        }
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
        self.ivars().views.fit();
    }

    /// The row at `position`, answering clicks and showing the digit
    /// that opens it with ⌘, if one does.
    fn clickable_row(&self, choice: &Choice, position: usize) -> Retained<NSBox> {
        let row = row::choice_row(choice, shortcut::digit(position), self.mtm());
        let click = NSClickGestureRecognizer::alloc(self.mtm());
        let action = Some(sel!(rowClicked:));
        let click =
            unsafe { NSClickGestureRecognizer::initWithTarget_action(click, Some(self), action) };
        row.addGestureRecognizer(&click);
        row
    }

    /// Bring the panel forward again, unless it is gone by then: at the next
    /// turn, once the browser that took the keyboard has it.
    fn take_keyboard_back(&self) {
        let picker = self.retain();
        let bring_back = move |()| {
            let state = picker.ivars();
            if !state.finished.get() {
                state.views.bring_to_front();
            }
        };
        main_thread::relay(bring_back, self.mtm())(());
    }

    /// Hand over the chosen choice, if any, then go away; only the first call
    /// counts, since hiding the panel also reports it lost focus.
    fn finish(&self, choice: Option<usize>) {
        if self.ivars().finished.replace(true) {
            return;
        }
        if let Some(i) = choice {
            (self.ivars().answers.on_pick)(&self.ivars().choices.borrow()[i]);
        }
        // A row still held stays where it was dragged to.
        self.ivars().drag.put_down(&self.ivars().rows, self);
        self.ivars().views.panel.orderOut(None);
        (self.ivars().answers.on_finish)();
    }
}
