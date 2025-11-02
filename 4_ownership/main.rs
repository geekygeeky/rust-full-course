/*
Ownership
Solves the issue created by garbage collection and manual memory handling
OWNERSHIP introduced by Rust solves memory safety issues and high performance at the same time.
What is Ownership ?
Every value has a single owner [every variable has one value, and it is its sole owner].
*/

/*
Ownership Rules
1- Each value has a variable that is its owner.
2- There can be only one owner at a time.
3— When the owner goes out of scope, the value will be dropped.
*/

fn main(){
    // s1 is the owner of this string value
    let s1: String = String::from("Hello");
    // String::from is a function that creates a String from a string literal and a string literal is a fixed size
    // String is a heap allocated data structure that is growable and mutable

    // Borrow reference to s1
    let len = calculate_str_length(&s1);
    println!("Length of '{}' is {}", s1, len);

    let s2 = s1;
    println!("Value of s2: {}", s2);

    /*
    * There can only be one owner at a time
    * This will throw an error
    * println!("Value: {}", s1);
    */
}

fn calculate_str_length(s: &String) -> usize {
    s.len()
    // s.len() is a method that returns the length of the string
    // -> usize is the return type of the function
}