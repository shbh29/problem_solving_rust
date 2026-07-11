use std::io;
use std::error::Error;
use std::fs::File;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct Book {
    id: u32,
    title: String,
    author: String,
    no_of_pages: u32,
    no_of_copies: u32,
}

impl Book {
    fn print(&self) {
        let Book { id, title, author, no_of_pages, no_of_copies } = self;
        println!("Id: {id}, Name: {title}, Author: {author}, Pages: {no_of_pages}, copies: {no_of_copies}");
    }
}

struct Library {
    stock: Vec<Book>,
}

impl Library {
    fn load(books_location: &str) -> Result<Self, Box<dyn Error>> {
        let file = File::open(books_location)?;
        let mut rdr = csv::Reader::from_reader(file);
        let mut stock = Vec::new();

        for result in rdr.deserialize() {
            let book: Book = result?;
            stock.push(book);
        }

        Ok(Library { stock })
    }

    fn list(&self) {
        println!("Books Stock:\n");
        for book in &self.stock {
            book.print();
        }
    }

    fn find(&mut self) -> Option<&mut Book> {
        println!("\nSearch by Name, Id, Or Author: ");

        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);
        let input = input.trim().to_string();

        self.stock.iter_mut().find(|book| {
            input == book.id.to_string() || input == book.title || input == book.author
        })
    }

    fn borrow_book(&mut self) {
        match self.find() {
            Some(book) => {
                if book.no_of_copies > 0 {
                    book.no_of_copies -= 1;
                    println!("Book borrowed! Copies remaining: {}", book.no_of_copies);
                } else {
                    println!("No copies available to borrow!");
                }
            }
            None => println!("Cannot borrow, book not found!"),
        }
    }
}

fn main() {
    let mut library = match Library::load("books.csv") {
        Ok(lib) => lib,
        Err(e) => {
            println!("Error initializing library stock: {e}");
            return;
        }
    };

    loop {
        println!("\nWelcome to the Library:");
        println!("0. Exit");
        println!("1. List the available books.");
        println!("2. Check if a book is available.");
        println!("3. Borrow a book.");

        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);

        let number: i32 = match input.trim().parse() {
            Ok(num) => num,
            Err(e) => {
                println!("Error: {e}");
                continue;
            }
        };

        match number {
            0 => break,
            1 => library.list(),
            2 => match library.find() {
                Some(book) => {
                    println!("Book found:");
                    book.print();
                }
                None => println!("Book not available!"),
            },
            3 => library.borrow_book(),
            _ => continue,
        }
    }
}
