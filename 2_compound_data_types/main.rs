// Compound Data Types

// Arrays, tuples, slices and strings (slice string)
// Arrays are fixed size, ordered, and homogeneous (all elements must be of the same type)
// Tuples are fixed size, ordered, and heterogeneous (elements can be of different types)
// Slices are views into a contiguous sequence of elements
// Strings are growable and mutable

// Which ones are stored on the stack and which ones are stored on the heap?
// Arrays are stored on the stack
// Tuples are stored on the stack
// Slices are stored on the stack
// Strings are stored on the heap

fn main() {
    // Arrays
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array of numbers: {:?}", numbers);
    // &str is a string slice 
    // it's a pointer to a string in the heap
    let fruits: [&str; 2] = ["Apple", "Orange"];
    println!("Array of fruits: {:?}", fruits);
    // {:?} is a placeholder for the array

    // Tuples
    let bio_data: (String, i32, bool) = ("Alice".to_string(), 30, false);
    println!("Bio data Tuple: {:?}", bio_data);
    // .to.string() is a method that converts a string literal to a string

    let mixed_tuples = ("Joe", 23, true, [1, 2, 3, 4, 5]);
    println!("Mixed Tuple: {:?} \n", mixed_tuples);

    // Slices
    let number_slices: &[i32] = &[1, 2, 3, 4, 5, 6];
    println!("-----Slices------\nNumber slices: {:?}", number_slices);

    let animal_slices: &[&str] = &["Lion", "Hyena", "crocodile"];
    println!("Animal slices: {:?}", animal_slices);

    let name_slices: &[&String] = &[&"Abike".to_string(), &"Serah".to_string()];
    println!("Name slices: {:?}", name_slices);

    // Strings
    // Strings are growable and mutable
    // They are owned string types -- they are not borrowed
    // Stored in a heap

    // immutable string
    let name: String = String::from("John");
    println!("Name is {}", name);
    // String::from is a method that converts a string literal to a string
    // what is the difference between to_string() and String::from()?
    // to_string() is a method that converts a string literal to a string
    // String::from() is a function that converts a string literal to a string
    // String::from() is more efficient than to_string() because it does not allocate memory on the heap

    // Mutable string
    let mut full_name: String = String::from("Joe");
    full_name.push_str(" Schmoe");
    println!("Name is {}", full_name);

    // &str (string slice)
    // Stored in the stack

    let city: String = String::from("Paris");
    let city_slice: &str = &city[0..3];
    println!("City slice: {}", city_slice);

}
