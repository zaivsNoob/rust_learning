// =============================================================
// Exercise 5: Methods: self, &self, &mut self
// =============================================================
// Run:   cargo run  --bin ex05_methods
// Test:  cargo test --bin ex05_methods
//
// Every method below takes `self` (ownership). That's wrong for most
// of them, so main and the tests don't compile.
//
// Step 1: change each receiver to the right kind:
//           &self      -> only reads the book
//           &mut self  -> changes the book
//           self       -> consumes the book (it's gone afterwards)
// Step 2: replace every todo!() with real code.
//
// Done when: `cargo run` works and `cargo test` passes.
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

impl Book {
    /// Create a new book. (No receiver: this is a constructor.)
    fn new(title: &str, pages: u32) -> Book {
        todo!()
    }

    /// How many pages?
    fn pages(self) -> u32 {
        todo!()
    }

    /// Is it longer than 300 pages?
    fn is_long(self) -> bool {
        todo!()
    }

    /// Add a chapter: increase pages by `chapter_pages`.
    fn add_chapter(self, chapter_pages: u32) {
        todo!()
    }

    /// Give away the book and return just its title.
    /// After calling this, the book should be unusable.
    fn into_title(self) -> String {
        todo!()
    }
}

fn main() {
    let mut book = Book::new("Hobbit", 290);
    println!("{} pages, long? {}", book.pages(), book.is_long());

    book.add_chapter(20);
    println!("{} pages, long? {}", book.pages(), book.is_long());

    let title = book.into_title();
    println!("The book became just a title: {}", title);

    // TRY: uncomment. It should fail with "borrow of moved value".
    // println!("{}", book.pages());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_does_not_consume() {
        let b = Book::new("A", 100);
        assert_eq!(b.pages(), 100);
        assert_eq!(b.pages(), 100); // called twice: must be a borrow
        assert!(!b.is_long());
    }

    #[test]
    fn adding_chapters() {
        let mut b = Book::new("A", 290);
        b.add_chapter(5);
        b.add_chapter(10);
        assert_eq!(b.pages(), 305);
        assert!(b.is_long());
    }

    #[test]
    fn consuming() {
        let b = Book::new("Moby Dick", 600);
        assert_eq!(b.into_title(), "Moby Dick");
    }
}
