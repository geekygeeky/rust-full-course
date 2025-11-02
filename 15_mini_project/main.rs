// A Rust mini-project demonstrating all core concepts from this crash course!
// We will write a Bookstore Inventory CLI as our mini project.
// This makes use of variables, constants, structs, enums, ownership, borrowing, functions, conditionals, loops, vectors, hashmaps, error handling, and more.

use std::collections::HashMap;
//std::collections::HashMap is a module that provides a hashmap data structure
use std::io;
//std::io is a module that provides input and output operations

// Constants
const MAX_STOCK: u32 = 100; // 100 books in the inventory

// Enum (for Book genre)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Genre {
    Fiction,
    NonFiction,
    Science,
    Fantasy,
}

// Struct (for Book)
#[derive(Debug)]
struct Book {
    title: String,
    author: String,
    genre: Genre,
    pages: u32,
}

// Ownership, Borrowing, Compound Types, Collections
struct Inventory {
    stock: HashMap<Genre, Vec<Book>>,
}

impl Inventory {
    fn new() -> Self {
        Inventory {
            stock: HashMap::new(),
        }
    }

    fn add_book(&mut self, book: Book) -> Result<(), String> {
        let entry = self.stock.entry(book.genre).or_insert(Vec::new());
        if entry.len() >= MAX_STOCK as usize {
            return Err(format!("Cannot add more books to genre {:?} (stock limit reached)", book.genre));
        }
        entry.push(book);
        Ok(())
    }

    fn list_books(&self, genre: Option<Genre>) {
        println!("--- INVENTORY ---");
        for (g, books) in &self.stock {
            if let Some(target) = genre {
                if *g != target { continue; }
            }
            println!("\nGenre: {:?}", g);
            for (i, b) in books.iter().enumerate() {
                println!("{}. '{}' by {}, {} pages", i+1, b.title, b.author, b.pages);
            }
        }
    }
}

fn parse_genre(input: &str) -> Option<Genre> {
    match input.trim().to_lowercase().as_str() {
        "fiction" => Some(Genre::Fiction),
        "nonfiction" => Some(Genre::NonFiction),
        "science" => Some(Genre::Science),
        "fantasy" => Some(Genre::Fantasy),
        _ => None,
    }
}

fn main() {
    let mut inventory = Inventory::new();
    println!("Welcome to the Rust Bookstore Inventory CLI!");

    loop {
        // Demonstrate shadowing
        let mut action = String::new();
        println!("\nChoose action: [add/list/quit]: ");
        io::stdin().read_line(&mut action).expect("Failed to read");
        let action = action.trim(); // shadowing action

        if action == "quit" {
            println!("Goodbye!");
            break;
        } else if action == "add" {
            // Adding a book (Ownership, references/borrowing for input)
            let mut title = String::new();
            let mut author = String::new();
            let mut genre_str = String::new();
            let mut pages_str = String::new();

            println!("Title: "); io::stdin().read_line(&mut title).unwrap();
            println!("Author: "); io::stdin().read_line(&mut author).unwrap();
            println!("Genre (fiction/nonfiction/science/fantasy): "); io::stdin().read_line(&mut genre_str).unwrap();
            println!("Pages: "); io::stdin().read_line(&mut pages_str).unwrap();

            let genre = match parse_genre(&genre_str) {
                Some(g) => g,
                None => {
                    println!("Invalid genre!");
                    continue;
                }
            };
            let pages: u32 = match pages_str.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    println!("Pages must be a number!");
                    continue;
                }
            };
            let book = Book {
                title: title.trim().to_string(),
                author: author.trim().to_string(),
                genre,
                pages,
            };
            // Error handling with Result
            match inventory.add_book(book) {
                Ok(_) => println!("Book added to inventory!"),
                Err(e) => println!("Error: {}", e),
            }
        } else if action == "list" {
            let mut filter = String::new();
            println!("Filter by genre (press Enter to show all): ");
            io::stdin().read_line(&mut filter).unwrap();
            let genre = parse_genre(&filter);
            inventory.list_books(genre);
        } else {
            println!("Invalid action! Try again.");
        }
    }
}
