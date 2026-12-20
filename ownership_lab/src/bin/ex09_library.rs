// =============================================================
// Exercise 9: CHALLENGE: a Library
// =============================================================
// Run:   cargo run  --bin ex09_library
// Test:  cargo test --bin ex09_library
//
// Everything together. The library OWNS its books (Vec<Book>).
//   - find()       lends you a look:          returns Option<&Book>
//   - lend()       gives a book away:         returns Option<Book> (moved OUT)
//   - give_back()  takes ownership back in:   takes Book
//
// Book has a Drop impl, so you'll SEE in the output exactly when
// each book is destroyed. Before running, predict where each
// "destroyed" line will appear.
//
// The signatures are done. Replace every todo!().
// Useful Vec methods: push, iter, iter().position(...), remove(index), len
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

impl Drop for Book {
    fn drop(&mut self) {
        println!("  [book '{}' destroyed]", self.title);
    }
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Library {
        todo!()
    }

    /// The library takes ownership of the book.
    fn add(&mut self, book: Book) {
        todo!()
    }

    /// Look at a book without taking it out.
    /// Question: this returns a reference but has no 'a. Why does it compile?
    fn find(&self, title: &str) -> Option<&Book> {
        todo!()
    }

    /// Take a book OUT of the library. The caller becomes the owner.
    /// Return None if there's no book with that title.
    fn lend(&mut self, title: &str) -> Option<Book> {
        todo!()
    }

    /// Return a lent book: the library owns it again.
    fn give_back(&mut self, book: Book) {
        todo!()
    }

    fn total_pages(&self) -> u32 {
        todo!()
    }

    /// All titles, borrowed from the library's books.
    fn titles(&self) -> Vec<&str> {
        todo!()
    }
}

fn main() {
    let mut lib = Library::new();
    lib.add(Book { title: String::from("Dune"), pages: 412 });
    lib.add(Book { title: String::from("Hobbit"), pages: 310 });
    lib.add(Book { title: String::from("Gatsby"), pages: 180 });
    println!("Titles: {:?}, total pages: {}", lib.titles(), lib.total_pages());

    if let Some(b) = lib.find("Hobbit") {
        println!("Found {} with {} pages (still in the library)", b.title, b.pages);
    }

    println!("Lending Dune...");
    let borrowed = lib.lend("Dune").expect("Dune should be there");
    println!("I now own '{}'. Library has: {:?}", borrowed.title, lib.titles());

    println!("Giving Dune back...");
    lib.give_back(borrowed);
    println!("Library has: {:?}", lib.titles());

    println!("Lending Gatsby and NOT giving it back...");
    {
        let lost = lib.lend("Gatsby").unwrap();
        println!("Reading '{}'...", lost.title);
    } // <- what happens here?

    println!("Library has: {:?}", lib.titles());
    println!("end of main");
} // <- and here?

#[cfg(test)]
mod tests {
    use super::*;

    fn lib() -> Library {
        let mut l = Library::new();
        l.add(Book { title: String::from("A"), pages: 100 });
        l.add(Book { title: String::from("B"), pages: 200 });
        l
    }

    #[test]
    fn add_and_titles() {
        let l = lib();
        assert_eq!(l.titles(), vec!["A", "B"]);
        assert_eq!(l.total_pages(), 300);
    }

    #[test]
    fn find_does_not_remove() {
        let l = lib();
        assert_eq!(l.find("B").unwrap().pages, 200);
        assert!(l.find("Z").is_none());
        assert_eq!(l.titles().len(), 2);
    }

    #[test]
    fn lend_and_give_back() {
        let mut l = lib();
        let b = l.lend("A").unwrap();
        assert_eq!(b.title, "A");
        assert_eq!(l.titles(), vec!["B"]);
        assert!(l.lend("A").is_none());
        l.give_back(b);
        assert_eq!(l.titles().len(), 2);
        assert!(l.find("A").is_some());
    }
}
