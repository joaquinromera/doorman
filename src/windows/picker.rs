//! The picker for one link: type to filter, arrows or the wheel to move,
//! Return, Ctrl and a digit or a click to open, Escape or another window to
//! cancel.

mod input;
mod reorder;

use super::{
    colors::Colors,
    fonts::Fonts,
    layout::Layout,
    paint::Scene,
    pictures::Pictures,
    pointer::{self, Pointer},
    registry::Registry,
    rows::Rows,
    screen,
    search::Search,
    window::{TAKE_KEYBOARD, Window},
};
use doorman::{choice::Choice, timing};
use reorder::Carried;
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{
    Foundation::{LPARAM, WPARAM},
    Graphics::Gdi::{HBRUSH, HDC},
    UI::{
        Input::KeyboardAndMouse::VIRTUAL_KEY,
        WindowsAndMessaging::{
            EN_CHANGE, WA_INACTIVE, WM_ACTIVATE, WM_CAPTURECHANGED, WM_CLOSE, WM_COMMAND,
            WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
            WM_PAINT, WM_SETFOCUS, WM_TIMER,
        },
    },
};

/// Set in a key message when the key was down already.
const HELD_ON: LPARAM = 1 << 30;

pub struct Picker<'a> {
    url: &'a str,
    /// Whether the window now in front is a browser's, there for an earlier
    /// link.
    browser_came: &'a dyn Fn() -> bool,
    window: Window,
    layout: Cell<Layout>,
    fonts: Fonts,
    colors: Colors,
    pictures: Pictures,
    rows: RefCell<Rows<'a>>,
    pointer: Pointer,
    /// The row being dragged, if any.
    carried: RefCell<Option<Carried>>,
    /// What saves the order of the rows; tests put in their own.
    keep_order: Cell<fn(&[Choice])>,
    /// Whether it was painted, so that the user has seen it.
    seen: Cell<bool>,
    /// Once it is over, the choice picked, if any was.
    answer: Cell<Option<Option<usize>>>,
}

/// Show the picker for `url`, over the window of the one `before`, and wait.
/// Which of `choices` was picked, if any, with the window, still up and in
/// front until dropped. The user can put them in another order meanwhile.
///
/// Another window that gets the keyboard cancels, unless `browser_came` says
/// it is a browser's, there for an earlier link.
pub fn ask(
    url: &str,
    choices: &mut [Choice],
    before: Option<Window>,
    browser_came: &dyn Fn() -> bool,
) -> Option<(usize, Window)> {
    let picker = Picker::new(url, choices, browser_came);
    let is_over = || picker.answer.get().is_some();
    picker.window.run(&picker, before, is_over);
    let row = picker.answer.get().flatten()?;
    Some((row, picker.window))
}

impl<'a> Picker<'a> {
    fn new(url: &'a str, choices: &'a mut [Choice], browser_came: &'a dyn Fn() -> bool) -> Self {
        let colors = Colors::as_set(&Registry::of_this_user());
        Self::in_colors(colors, url, choices, browser_came)
    }

    fn in_colors(
        colors: Colors,
        url: &'a str,
        choices: &'a mut [Choice],
        browser_came: &'a dyn Fn() -> bool,
    ) -> Self {
        let screen = screen::with_pointer();
        let height = screen.area.bottom - screen.area.top;
        let rows = Rows::new(choices, Layout::rows_fitting(screen.dpi, height));
        let layout = Layout::new(screen.dpi, rows.view.shown());
        let window = Window::new(&layout, &screen.area);
        if colors.is_dark {
            window.darken(&colors);
        }
        Self {
            url,
            browser_came,
            window,
            layout: Cell::new(layout),
            fonts: Fonts::new(&layout),
            colors,
            pictures: Pictures::default(),
            rows: RefCell::new(rows),
            pointer: Pointer::default(),
            carried: RefCell::default(),
            keep_order: Cell::new(doorman::save_order),
            seen: Cell::default(),
            answer: Cell::default(),
        }
    }

    /// Act on what Windows tells the window; whether that settles it.
    pub fn handle(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
        match message {
            WM_KEYDOWN => return self.press(wparam as VIRTUAL_KEY, lparam & HELD_ON != 0),
            WM_LBUTTONDOWN => self.press_button(pointer::place(lparam)),
            WM_MOUSEMOVE => self.carry_to(pointer::place(lparam)),
            WM_TIMER => self.carry_on(),
            WM_LBUTTONUP => self.release_button(pointer::place(lparam)),
            // Another window took the pointer.
            WM_CAPTURECHANGED => _ = self.put_down(),
            WM_MOUSEWHEEL => self.scroll(self.pointer.turn_wheel(wparam)),
            WM_COMMAND if (wparam >> 16) as u32 == EN_CHANGE => self.show_matching_rows(),
            WM_SETFOCUS => self.window.search.take_keys(),
            WM_PAINT => self.paint(),
            // All of it is painted at once, so nothing needs clearing before.
            WM_ERASEBKGND => (),
            WM_ACTIVATE if wparam as u32 & 0xFFFF == WA_INACTIVE => self.lose_keyboard(),
            TAKE_KEYBOARD => self.window.take_keyboard(),
            WM_CLOSE => self.finish(None),
            _ => return false,
        }
        true
    }

    /// Have the search field draw on `canvas` in the picker's colors; what
    /// fills it.
    pub fn color_search(&self, canvas: HDC) -> HBRUSH {
        Search::color(canvas, &self.colors)
    }

    /// Another window was chosen, which cancels. Not before this one
    /// was seen: Windows itself then gave another one the keyboard, as it can
    /// when one just closed, and the link would be lost unasked. Nor when a
    /// browser took it, which gives it back.
    fn lose_keyboard(&self) {
        if !self.seen.get() {
            return;
        }
        // Who has the keyboard may also hear of the button going up.
        self.put_down();
        if (self.browser_came)() {
            self.window.take_keyboard_next();
        } else {
            self.finish(None);
        }
    }

    /// End with `answer`, unless it ended before: closing also makes another
    /// window the active one.
    fn finish(&self, answer: Option<usize>) {
        // A row still held stays where it was dragged to.
        self.put_down();
        if self.answer.get().is_none() {
            self.answer.set(Some(answer));
            self.window.wake();
        }
    }

    fn paint(&self) {
        self.draw();
        timing::mark("panel painted");
        if !self.seen.replace(true) {
            // Again, in case it was taken meanwhile.
            self.window.take_keyboard();
        }
    }

    fn draw(&self) {
        let scene = Scene {
            url: self.url,
            rows: &self.rows.borrow(),
            layout: &self.layout.get(),
            fonts: &self.fonts,
            colors: &self.colors,
            pictures: &self.pictures,
        };
        self.window.paint(|canvas, area| scene.draw(canvas, area));
    }
}

#[cfg(test)]
mod tests;
