/*
 * Collection Module - Manages Books in a Collection
 * --------------------------------------------------
 * Functionality:
 * - Store books in a personal collection.
 * - View all books in the collection.
 * - Export the collection to a file.
 *
 * Structures:
 * - Book            Represents a book with title and author.
 * - Collection      Manages the collection of books.
 */

use std::io;
use std::io::Write;
use std::fs::File;

pub struct Book {
    pub title: String,
    pub author: String,
}

pub struct Collection {
    pub books: Vec<Book>,
}

impl Collection {

    /*
     * Function: new
     * -------------
     * Creates a new empty book collection
     *
     * Returns:
     * - Collection  Instance containing an empty vector of books
     */
    pub fn new() -> Self {
        Collection { books: Vec::new() }
    }

    /*
     * Function: add_book
     * ------------------
     * Adds a book to the collection
     *
     * Parameters:
     * - book       A book containing title and author
     */
    pub fn add_book(&mut self, book: Book) {
        self.books.push(book);
    }

    /*
     * Function: view
     * --------------
     * Displays all books in the collection
     * If the collection is empty, a message is printed instead
     */
    pub fn view(&self) {
        if self.books.is_empty() {
            println!("\n🙄 Your collection is empty");
        } else {
            println!("\n📚 Your Book Collection: ");
            for book in &self.books {
                println!("------------------------------------");
                println!("Title: {}", book.title);
                println!("By: {}", book.author);
            }
            println!("------------------------------------\n");
        }
    }

    /*
     * Function: export_to_file
     * ------------------------
     * Exports the book collection to a specified file
     *
     * Parameters:
     * - file_path          The destination path for the exported collection.
     *
     * Returns:
     * - io::Result<()>: Ok(())         success!
     * - Err(error)                     failure?
     */
    pub fn export_to_file(&self, file_path: &str) -> io::Result<()> {
        let mut file = File::create(file_path)?;
        writeln!(file, "{}", "📚 Your Book Collection: ")?;
        writeln!(file, "------------------------------")?;
        for book in &self.books {
            writeln!(file, "Title: {}", book.title)?;
            writeln!(file, "Author: {}", book.author)?;
            writeln!(file, "--------------------------")?;
        }
        Ok(())
    }
}
