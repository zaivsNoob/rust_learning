// =============================================================
// Exercise 1: Moves
// =============================================================
// Run:   cargo run --bin ex01_move
//
// This file does NOT compile yet. Your job: make it compile.
//
// Rules:
//   - Do NOT use .clone() anywhere.
//   - Do NOT delete any println! line.
//
// Expected output when you're done:
//   'Rust in Action' has 450 pages
//   'Rust in Action' has 450 pages
//   Still have: Rust in Action
//   a = hello, b = hello
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

// Hint: does `describe` need to OWN the book, or just look at it?
fn describe(book: Book) {
    println!("'{}' has {} pages", book.title, book.pages);
}

fn main() {
    // --- Part A ---
    let book = Book {
        title: String::from("Rust in Action"),
        pages: 450,
    };
    describe(book);
    // describe(book);
    // println!("Still have: {}", book.title);

    // --- Part B ---
    // A String is NOT Copy, so `let b = a;` moves it.
    // Fix this so both a and b can be printed (still no .clone()).
    let a = String::from("hello");
    let b: &String = &a;
    println!("a = {}, b = {}", a, b);
}
