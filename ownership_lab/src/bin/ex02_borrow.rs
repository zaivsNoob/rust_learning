// =============================================================
// Exercise 2: Shared borrows (&T)
// =============================================================
// Run:   cargo run  --bin ex02_borrow
// Test:  cargo test --bin ex02_borrow
//
// This file compiles, but the functions are unfinished (todo!()).
// Replace every todo!() with real code until all tests pass.
//
// Notice: every function only BORROWS the books, so main can keep
// using `books` after each call.
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

/// Add up the pages of all books.
fn total_pages(books: &Vec<Book>) -> u32 {
    let mut total:u32 = 0;
    for book in books {
        total += book.pages;
    }
    total
}

/// Return true if any book has exactly this title.
/// Question: this takes TWO references but needs no lifetime 'a. Why?
/// (Answer at the bottom of the file.)
fn has_title(books: &Vec<Book>, title: &str) -> bool {
    for book in books {
        if book.title == title {
            return true;
        }
    }
    false
}

/// Count how many books have more than `min_pages` pages.
fn count_longer_than(books: &Vec<Book>, min_pages: u32) -> usize {
    let mut count = 0;
    for book in books {
        if book.pages > min_pages {
            count += 1;
        }
    }
    count
}

fn main() {
    let books = vec![
        Book { title: String::from("Dune"), pages: 412 },
        Book { title: String::from("Hobbit"), pages: 310 },
        Book { title: String::from("Gatsby"), pages: 180 },
    ];

    println!("Total pages: {}", total_pages(&books));
    println!("Has Dune? {}", has_title(&books, "Dune"));
    println!("Books over 300 pages: {}", count_longer_than(&books, 300));

    // Still ours! None of the calls above took ownership.
    println!("We still own {} books", books.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Book> {
        vec![
            Book { title: String::from("A"), pages: 100 },
            Book { title: String::from("B"), pages: 250 },
            Book { title: String::from("C"), pages: 400 },
        ]
    }

    #[test]
    fn total() {
        assert_eq!(total_pages(&sample()), 750);
        assert_eq!(total_pages(&vec![]), 0);
    }

    #[test]
    fn title_lookup() {
        let books = sample();
        assert!(has_title(&books, "B"));
        assert!(!has_title(&books, "Z"));
    }

    #[test]
    fn longer_than() {
        let books = sample();
        assert_eq!(count_longer_than(&books, 200), 2);
        assert_eq!(count_longer_than(&books, 1000), 0);
    }
}

// Answer: a lifetime is only needed when a function RETURNS a reference.
// has_title returns a bool (owned value), so there's nothing to track.
