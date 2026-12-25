//! The links of the macOS app: those waiting for their turn, the one a picker
//! is up for, and those handed to a program that may still fail.

/// A link and its place in the order they arrived in, which it keeps when it
/// has to wait again.
#[derive(Debug, Clone, PartialEq)]
pub struct Queued<L> {
    place: usize,
    pub link: L,
}

impl<L> Queued<L> {
    /// Its place in the order of arrival, which no other link has.
    pub fn place(&self) -> usize {
        self.place
    }
}

pub struct LinkQueue<L> {
    /// In the order they arrived.
    waiting: Vec<Queued<L>>,
    arrived: usize,
    picking: bool,
    /// How many links are with a program, with no word yet of how it ended.
    opening: usize,
}

impl<L> Default for LinkQueue<L> {
    fn default() -> Self {
        Self {
            waiting: vec![],
            arrived: 0,
            picking: false,
            opening: 0,
        }
    }
}

impl<L> LinkQueue<L> {
    pub fn arrive(&mut self, link: L) {
        let place = self.arrived;
        self.arrived += 1;
        self.waiting.push(Queued { place, link });
    }

    /// The link whose turn it is: the first to have arrived of those waiting.
    /// None while a picker is up, which the others wait behind.
    pub fn take_next(&mut self) -> Option<Queued<L>> {
        self.has_next().then(|| self.waiting.remove(0))
    }

    /// A picker is up for the link taken last.
    pub fn picker_shown(&mut self) {
        self.picking = true;
    }

    pub fn picker_gone(&mut self) {
        self.picking = false;
    }

    pub fn is_picking(&self) -> bool {
        self.picking
    }

    /// A program was started for the link taken last. `opened` or `failed`
    /// has to follow.
    pub fn started(&mut self) {
        self.opening += 1;
    }

    /// A program that was started has handed its link over.
    pub fn opened(&mut self) {
        self.opening -= 1;
    }

    /// A program that was started has failed: `again` waits once more, ahead
    /// of the links that arrived after it.
    pub fn failed(&mut self, again: Queued<L>) {
        self.opening -= 1;
        self.waiting.push(again);
        self.waiting.sort_by_key(|queued| queued.place);
    }

    /// Whether a link is waiting for a turn it can have now.
    pub fn has_next(&self) -> bool {
        !self.picking && !self.waiting.is_empty()
    }

    /// Whether nothing is left to do, nor can come back.
    pub fn is_done(&self) -> bool {
        self.waiting.is_empty() && !self.picking && self.opening == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A queue in which `links` have arrived.
    fn queue(links: &[&'static str]) -> LinkQueue<&'static str> {
        let mut queue = LinkQueue::default();
        links.iter().for_each(|link| queue.arrive(*link));
        queue
    }

    /// Take the next link and start a program for it.
    fn start_next(queue: &mut LinkQueue<&'static str>) -> Queued<&'static str> {
        let next = queue.take_next().expect("a link waiting");
        queue.started();
        next
    }

    fn take_all(queue: &mut LinkQueue<&'static str>) -> Vec<&'static str> {
        std::iter::from_fn(|| queue.take_next())
            .map(|queued| queued.link)
            .collect()
    }

    #[test]
    fn gives_the_links_in_the_order_they_arrived() {
        let mut queue = queue(&["a", "b", "c"]);
        assert_eq!(take_all(&mut queue), ["a", "b", "c"]);
    }

    #[test]
    fn asks_again_about_links_that_fail_in_the_order_they_arrived() {
        let mut queue = queue(&["a", "b", "c"]);
        let [a, b, c] = [(); 3].map(|()| start_next(&mut queue));
        queue.arrive("later");
        // However the programs end: here the second first.
        for failed in [b, a, c] {
            queue.failed(failed);
        }
        assert_eq!(take_all(&mut queue), ["a", "b", "c", "later"]);
    }

    #[test]
    fn holds_the_links_back_while_a_picker_is_up() {
        let mut queue = queue(&["a", "b"]);
        assert!(queue.has_next());
        queue.take_next();
        queue.picker_shown();
        assert!(queue.is_picking() && !queue.has_next());
        assert_eq!(queue.take_next(), None);
        queue.picker_gone();
        assert!(!queue.is_picking() && queue.has_next());
        assert_eq!(take_all(&mut queue), ["b"]);
        assert!(!queue.has_next());
    }

    #[test]
    fn is_done_once_nothing_waits_is_picked_for_or_may_fail() {
        let mut queue = queue(&[]);
        assert!(queue.is_done());
        queue.arrive("a");
        assert!(!queue.is_done());
        let a = start_next(&mut queue);
        assert!(!queue.is_done());
        queue.failed(a);
        assert!(!queue.is_done());
        queue.take_next();
        queue.picker_shown();
        assert!(!queue.is_done());
        queue.picker_gone();
        assert!(queue.is_done());
    }

    #[test]
    fn is_done_once_every_program_has_handed_its_link_over() {
        let mut queue = queue(&["a", "b"]);
        start_next(&mut queue);
        start_next(&mut queue);
        queue.opened();
        assert!(!queue.is_done());
        queue.opened();
        assert!(queue.is_done());
    }

    #[test]
    fn a_link_keeps_the_place_it_arrived_in() {
        let mut queue = LinkQueue::default();
        ["a", "b"].into_iter().for_each(|link| queue.arrive(link));
        let first = queue.take_next().unwrap();
        queue.started();
        queue.failed(first);
        let next = || {
            queue
                .take_next()
                .map(|queued| (queued.link, queued.place()))
        };
        let places: Vec<_> = std::iter::from_fn(next).collect();
        assert_eq!(places, [("a", 0), ("b", 1)]);
    }
}
