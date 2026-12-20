// =============================================================
// Exercise 6: Taking ownership in and giving it back
// =============================================================
// Run:   cargo run  --bin ex06_ownership_out
// Test:  cargo test --bin ex06_ownership_out
//
// These functions take ownership (no &), so they can do anything
// with the value, including tearing it apart, and they hand
// something back through the return value.
//
// Replace every todo!() until the tests pass.
// =============================================================
#![allow(dead_code, unused_variables)]

#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

/// Take a book, append " (2nd edition)" to its title, add 30 pages,
/// and give the same book back.
/// Hint: the parameter can be declared `mut book: Book`.
fn new_edition(book: Book) -> Book {
    todo!()
}

/// Take a whole list, keep only books with at least `min_pages` pages,
/// and return the kept ones. The short ones are dropped (destroyed).
/// Hint: a `for` loop over `books` (not `&books`) gives you each Book by value.
fn keep_long(books: Vec<Book>, min_pages: u32) -> Vec<Book> {
    todo!()
}

/// Break a book apart into its fields.
/// Hint: `let Book { title, pages } = book;` moves the fields out.
fn into_parts(book: Book) -> (String, u32) {
    todo!()
}

fn main() {
    let b = Book { title: String::from("Dune"), pages: 412 };
    let b = new_edition(b); // shadowing: the new `b` owns the returned book
    println!("{:?}", b);

    let (title, pages) = into_parts(b);
    println!("title = {}, pages = {}", title, pages);

    let shelf = vec![
        Book { title: String::from("Short"), pages: 50 },
        Book { title: String::from("Long"), pages: 500 },
        Book { title: String::from("Medium"), pages: 200 },
    ];
    let shelf = keep_long(shelf, 150);
    println!("Kept: {:?}", shelf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edition() {
        let b = new_edition(Book { title: String::from("X"), pages: 100 });
        assert_eq!(b.title, "X (2nd edition)");
        assert_eq!(b.pages, 130);
    }

    #[test]
    fn filtering() {
        let books = vec![
            Book { title: String::from("a"), pages: 10 },
            Book { title: String::from("b"), pages: 300 },
            Book { title: String::from("c"), pages: 150 },
        ];
        let kept = keep_long(books, 150);
        let titles: Vec<&str> = kept.iter().map(|b| b.title.as_str()).collect();
        assert_eq!(titles, vec!["b", "c"]);
    }

    #[test]
    fn parts() {
        let (t, p) = into_parts(Book { title: String::from("Y"), pages: 7 });
        assert_eq!(t, "Y");
        assert_eq!(p, 7);
    }
}
