// Primitive data types are the basic building blocks of the language
// integers, floats, booleans, characters:

// Integers are used to store whole numbers
// Floats are used to store decimal numbers
// Booleans are used to store true or false values
// Characters are used to store single characters

fn main() {
    println!("Hello, world!");

    // Integers
    // Rust has signed (+ & -) and unsigned integers (only '+') types of different sizes
    // i8, i16, i32, i64, i128: Signed integers
    // u8, u16, u32, u64, u128: Unsigned integers
    
    let x = -42;
    let y: u8 = 100;
    let z = -123_i16; 
    println!("Signed Integer: {}", x);
    println!("Unsigned Integer: {}", y);
    println!("Signed Integer: {}", z);
    
    // Floats [floating point types]
    // f32, f64
    let pi: f64 = 3.14;
    println!("Value of pi: {}", pi);

    // Boolean values: true , false
    let is_rust: bool = true;
    println!("Is this a rust crash course? {}", is_rust);

    // Character Type - char (represents a unicode scalar value)
    let letter: char = 'a';
    println!("First letter of the alphabet: {}", letter);
}