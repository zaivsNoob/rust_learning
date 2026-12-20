// =============================================================
// Exercise 7: Lifetimes in functions
// =============================================================
// Run:   cargo run  --bin ex07_lifetimes_fn
// Test:  cargo test --bin ex07_lifetimes_fn
//
// This file does NOT compile.
//
// Part A: `longer_title` needs lifetime annotations. Add them.
// Part B: implement `first_long` (replace todo!()). Notice it needs
//         no 'a. Why? (One input reference: lifetime elision.)
// Part C: `title_of_first` needs annotations too, but if you give
//         BOTH parameters the same 'a, main won't compile. Annotate it
//         so the result is tied ONLY to `a`.
// =============================================================
#![allow(dead_code, unused_variables)]

struct Book {
    title: String,
    pages: u32,
}

/// Part A: return the longer of the two titles (first one wins a tie).
fn longer_title(a: &Book, b: &Book) -> &str {
    if a.title.len() >= b.title.len() {
        &a.title
    } else {
        &b.title
    }
}

/// Part B: return the first book with more than `min` pages, or None.
/// Hint: loop with `for book in books { ... return Some(book); }`
fn first_long(books: &[Book], min: u32) -> Option<&Book> {
    todo!()
}

/// Part C: always returns a's title; b is only printed.
fn title_of_first(a: &Book, b: &Book) -> &str {
    println!("(comparing with '{}')", b.title);
    &a.title
}

fn main() {
    let dune = Book { title: String::from("Dune"), pages: 412 };
    let hobbit = Book { title: String::from("The Hobbit"), pages: 310 };

    println!("Longer title: {}", longer_title(&dune, &hobbit));

    let shelf = vec![
        Book { title: String::from("Thin"), pages: 90 },
        Book { title: String::from("Thick"), pages: 900 },
    ];
    match first_long(&shelf, 500) {
        Some(b) => println!("First long book: {}", b.title),
        None => println!("No long books"),
    }

    // Part C: `temp` dies before `t` is used. This must compile.
    let t;
    {
        let temp = Book { title: String::from("Temporary"), pages: 1 };
        t = title_of_first(&dune, &temp);
    }
    println!("Title of first: {}", t);

    // THINK: why would this NOT be allowed with longer_title?
    // let t2;
    // {
    //     let temp = Book { title: String::from("Temporary"), pages: 1 };
    //     t2 = longer_title(&dune, &temp);
    // }
    // println!("{}", t2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(title: &str, pages: u32) -> Book {
        Book { title: String::from(title), pages }
    }

    #[test]
    fn longer() {
        assert_eq!(longer_title(&book("ab", 1), &book("abc", 1)), "abc");
        assert_eq!(longer_title(&book("xy", 1), &book("zw", 1)), "xy");
    }

    #[test]
    fn first_long_book() {
        let shelf = vec![book("a", 10), book("b", 600), book("c", 700)];
        assert_eq!(first_long(&shelf, 500).unwrap().title, "b");
        assert!(first_long(&shelf, 1000).is_none());
    }
}
