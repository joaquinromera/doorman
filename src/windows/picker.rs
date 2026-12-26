//! The picker for one link: arrows to move, Return or a click to open,
//! Escape or another window to cancel.

use super::{
    fonts::Fonts,
    layout::Layout,
    paint::Scene,
    screen,
    view::View,
    window::{TAKE_KEYBOARD, Window},
};
use doorman::{choice::Choice, timing};
use std::cell::Cell;
use windows_sys::Win32::{
    Foundation::{LPARAM, POINT, WPARAM},
    UI::{
        Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP},
        WindowsAndMessaging::{
            WA_INACTIVE, WM_ACTIVATE, WM_CLOSE, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN,
            WM_LBUTTONUP, WM_PAINT,
        },
    },
};

/// Set in a key message when the key was down already.
const HELD_ON: LPARAM = 1 << 30;

pub struct Picker<'a> {
    url: &'a str,
    choices: &'a [Choice],
    /// Whether the window now in front is a browser's, there for an earlier
    /// link.
    browser_came: &'a dyn Fn() -> bool,
    window: Window,
    layout: Layout,
    fonts: Fonts,
    view: Cell<View>,
    /// Whether it was painted, so that the user has seen it.
    seen: Cell<bool>,
    /// The row a click started on.
    pressed: Cell<Option<usize>>,
    /// Once it is over, the row picked, if any was.
    answer: Cell<Option<Option<usize>>>,
}

/// Show the picker for `url`, over the window of the one `before`, and wait.
/// Which of `choices` was picked, if any, with the window, still up and in
/// front until dropped.
///
/// Another window that gets the keyboard cancels, unless `browser_came` says
/// it is a browser's, there for an earlier link.
pub fn ask(
    url: &str,
    choices: &[Choice],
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
    fn new(url: &'a str, choices: &'a [Choice], browser_came: &'a dyn Fn() -> bool) -> Self {
        let screen = screen::with_pointer();
        let height = screen.area.bottom - screen.area.top;
        let view = View::new(choices.len(), Layout::rows_fitting(screen.dpi, height));
        let layout = Layout::new(screen.dpi, view.shown());
        Self {
            url,
            choices,
            browser_came,
            window: Window::new(&layout.centered_in(&screen.area)),
            layout,
            fonts: Fonts::new(&layout),
            view: Cell::new(view),
            seen: Cell::default(),
            pressed: Cell::default(),
            answer: Cell::default(),
        }
    }

    /// Act on what Windows tells the window; whether that settles it.
    pub fn handle(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
        match message {
            WM_KEYDOWN => return self.press(wparam as VIRTUAL_KEY, lparam & HELD_ON != 0),
            WM_LBUTTONDOWN => self.pressed.set(self.row_under(lparam)),
            WM_LBUTTONUP => self.release(self.row_under(lparam)),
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

    fn press(&self, key: VIRTUAL_KEY, held_on: bool) -> bool {
        match key {
            // Still down from what opened the link, or closed a message.
            VK_RETURN | VK_ESCAPE if held_on => (),
            VK_UP => self.show(self.view.get().up()),
            VK_DOWN => self.show(self.view.get().down()),
            VK_RETURN => self.pick(self.view.get().highlighted()),
            VK_ESCAPE => self.finish(None),
            _ => return false,
        }
        true
    }

    /// A click opens the row it both started and ended on.
    fn release(&self, row: Option<usize>) {
        if self.pressed.take() == row {
            self.pick(row);
        }
    }

    /// The row under the pointer, whose place in the window a message packs
    /// into `lparam`.
    fn row_under(&self, lparam: LPARAM) -> Option<usize> {
        let [x, y] = [lparam, lparam >> 16].map(|packed| i32::from(packed as i16));
        let position = self.layout.row_at(POINT { x, y })?;
        self.view.get().row_at(position)
    }

    fn show(&self, view: View) {
        self.view.set(view);
        self.window.redraw();
    }

    fn pick(&self, row: Option<usize>) {
        if row.is_some() {
            self.finish(row);
        }
    }

    /// Another window was chosen, which cancels. Not before this one
    /// was seen: Windows itself then gave another one the keyboard, as it can
    /// when one just closed, and the link would be lost unasked. Nor when a
    /// browser took it, which gives it back.
    fn lose_keyboard(&self) {
        if !self.seen.get() {
            return;
        }
        if (self.browser_came)() {
            self.window.take_keyboard_next();
        } else {
            self.finish(None);
        }
    }

    /// End with `answer`, unless it ended before: closing also makes another
    /// window the active one.
    fn finish(&self, answer: Option<usize>) {
        if self.answer.get().is_none() {
            self.answer.set(Some(answer));
            self.window.wake();
        }
    }

    fn paint(&self) {
        let scene = Scene {
            url: self.url,
            choices: self.choices,
            view: self.view.get(),
            layout: &self.layout,
            fonts: &self.fonts,
        };
        self.window.paint(|canvas, area| scene.draw(canvas, area));
        timing::mark("panel painted");
        if !self.seen.replace(true) {
            // Again, in case it was taken meanwhile.
            self.window.take_keyboard();
        }
    }
}

#[cfg(test)]
mod tests;
