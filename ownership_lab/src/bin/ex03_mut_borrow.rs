// =============================================================
// Exercise 3: Mutable borrows (&mut T)
// =============================================================
// Run:   cargo run  --bin ex03_mut_borrow
// Test:  cargo test --bin ex03_mut_borrow
//
// Part A: implement the two functions (replace todo!()).
// Part B: main does NOT compile. Fix it.
//         Rules: don't delete lines and don't use .clone().
//         You may add `mut` and you may MOVE lines around.
//
// Remember the rule: many &  OR  one &mut, never both at once.
//
// Expected output when you're done:
//   Before: Dune (412 pages)
//   After:  Dune Messiah (462 pages)
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

/// Part A: increase the book's page count by `extra`.
fn add_pages(book: &mut Book, extra: u32) {
    todo!()
}

/// Part A: replace the book's title with `new_title`.
/// Hint: `new_title` is a &str, but the field is a String.
fn rename(book: &mut Book, new_title: &str) {
    todo!()
}

fn main() {
    // --- Part B ---
    let book = Book { title: String::from("Dune"), pages: 412 };

    let old_title = &book.title;
    let old_pages = book.pages; // u32 is Copy, so this is a copy, not a borrow

    add_pages(&mut book, 50);
    rename(&mut book, "Dune Messiah");

    println!("Before: {} ({} pages)", old_title, old_pages);
    println!("After:  {} ({} pages)", book.title, book.pages);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_pages() {
        let mut b = Book { title: String::from("X"), pages: 10 };
        add_pages(&mut b, 5);
        add_pages(&mut b, 5);
        assert_eq!(b.pages, 20);
    }

    #[test]
    fn renames() {
        let mut b = Book { title: String::from("Old"), pages: 1 };
        rename(&mut b, "New");
        assert_eq!(b.title, "New");
    }
}
