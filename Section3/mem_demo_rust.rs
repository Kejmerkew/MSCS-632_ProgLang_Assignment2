fn main() {
    // Allocate a vector on the heap
    let numbers = vec![1, 2, 3];

    // Ownership is passed into the function (numbers is moved)
    print_owned(numbers);

    // This line will not compile because `numbers` was moved
    println!("Numbers: {:?}", numbers);

    // Instead, create a new vector
    let more_numbers = vec![4, 5, 6];

    // Borrowing: pass a reference instead of ownership
    print_borrowed(&more_numbers);

    // Still valid to use more_numbers after borrowing
    println!("Back in main: {:?}", more_numbers);
}

// Takes ownership (numbers is consumed here)
fn print_owned(v: Vec<i32>) {
    println!("Owned vector: {:?}", v);
} // v is dropped (freed) here

// Borrows a reference (v is not consumed)
fn print_borrowed(v: &Vec<i32>) {
    println!("Borrowed vector: {:?}", v);
}
