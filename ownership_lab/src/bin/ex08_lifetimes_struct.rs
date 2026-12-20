// =============================================================
// Exercise 8: Lifetimes in structs
// =============================================================
// Run:   cargo run  --bin ex08_lifetimes_struct
// Test:  cargo test --bin ex08_lifetimes_struct
//
// A Bookmark doesn't own a book. It BORROWS one, so it must never
// outlive the book it points into.
//
// Part A: add the lifetime parameter to the struct and the impl so
//         it compiles. (Follow the compiler's suggestions.)
// Part B: implement `progress` and `next_page`.
// Part C: main still won't compile after Part A. Fix it by moving
//         exactly ONE line. Don't change anything else.
//
// Expected output when you're done:
//   On page 100 of Dune: 25%
//   On page 101 of Dune: 25.25%
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

struct Bookmark {
    book: &Book,
    page: u32,
}

impl Bookmark {
    fn new(book: &Book, page: u32) -> Bookmark {
        Bookmark { book, page }
    }

    /// Part B: percentage read, e.g. page 100 of 400 -> 25.0
    /// Hint: convert to f64 with `as f64`.
    fn progress(&self) -> f64 {
        todo!()
    }

    /// Part B: move to the next page, but never past the last page.
    fn next_page(&mut self) {
        todo!()
    }
}

fn main() {
    let mut mark;
    {
        let book = Book { title: String::from("Dune"), pages: 400 };
        mark = Bookmark::new(&book, 100);
    }
    println!("On page {} of {}: {}%", mark.page, mark.book.title, mark.progress());
    mark.next_page();
    println!("On page {} of {}: {}%", mark.page, mark.book.title, mark.progress());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_percent() {
        let b = Book { title: String::from("X"), pages: 200 };
        let m = Bookmark::new(&b, 50);
        assert_eq!(m.progress(), 25.0);
    }

    #[test]
    fn stops_at_last_page() {
        let b = Book { title: String::from("X"), pages: 3 };
        let mut m = Bookmark::new(&b, 2);
        m.next_page();
        m.next_page();
        m.next_page();
        assert_eq!(m.page, 3);
        assert_eq!(m.progress(), 100.0);
    }
}
