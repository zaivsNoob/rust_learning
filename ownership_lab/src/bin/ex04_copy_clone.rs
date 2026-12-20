// =============================================================
// Exercise 4: Copy vs Clone
// =============================================================
// Run:   cargo run --bin ex04_copy_clone
//
// This file does NOT compile. Fix it by changing only the
// #[derive(...)] lines and adding ONE .clone() call.
//
//   Point only holds numbers, so it can be Copy (implicit, cheap copy).
//   Book holds a String (heap memory), so it can only be Clone
//   (an explicit, possibly expensive copy you have to ask for).
//
// Expected output when you're done:
//   p1 = Point { x: 1, y: 2 }, p2 = Point { x: 1, y: 2 }
//   b1 = Book { title: "Dune", pages: 412 }, b2 = Book { title: "Dune", pages: 412 }
//
// Bonus questions (try them after it compiles):
//   1. Add Copy to Book's derive. Read the error. Why is it refused?
//   2. After b2 is a clone, change b2.title. Does b1 change too?
// =============================================================
#![allow(dead_code, unused_variables)]

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1;
    println!("p1 = {:?}, p2 = {:?}", p1, p2);

    let b1 = Book { title: String::from("Dune"), pages: 412 };
    let b2 = b1;
    println!("b1 = {:?}, b2 = {:?}", b1, b2);
}
