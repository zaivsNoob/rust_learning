fn main() {
    println!("Ownership Lab: exercises live in src/bin/\n");
    println!("  ex01_move              moves                      (fix compile errors)");
    println!("  ex02_borrow            shared borrows &T          (fill in todo!())");
    println!("  ex03_mut_borrow        mutable borrows &mut T     (both)");
    println!("  ex04_copy_clone        Copy vs Clone              (fix compile errors)");
    println!("  ex05_methods           self / &self / &mut self   (both)");
    println!("  ex06_ownership_out     taking & returning owned   (fill in todo!())");
    println!("  ex07_lifetimes_fn      lifetimes in functions     (both)");
    println!("  ex08_lifetimes_struct  lifetimes in structs       (both)");
    println!("  ex09_library           challenge: everything      (fill in todo!())");
    println!();
    println!("Run one:   cargo run  --bin ex01_move");
    println!("Test one:  cargo test --bin ex02_borrow");
}
