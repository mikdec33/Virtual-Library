/*
 * Personal Collection Manager - Main Entry Point
 * ----------------------------------------------
 * Functionality:
 * - User interactions via the terminal
 * - Adding books (manual entry or OCR scan)
 * - Viewing the collection
 * - Exporting the collection to a file
 *
 * Modules Used:
 * - collection.rs   Manages storing and exporting books.
 * - ocr.rs          Handles Optical Character Recognition (OCR) for scanning book details from images
 */

mod collection;
mod ocr;
use collection::{Book, Collection};
use ocr::OCR;
use std::io;


fn main() {
    let mut collection = Collection::new();
    println!("Welcome to the Personal Collection Manager!");

    loop {
        println!("\n Library Options");
        println!("------------------------------------");
        println!("1. Add new book 📕");
        println!("2. View collection 📚");
        println!("3. Export collection to file 🗂️");
        println!("4. Exit ❌");
        println!("------------------------------------");

        let choice = get_user_input("Enter an option:");

        match choice.trim() {
            "1" => add_new_book(&mut collection),
            "2" => collection.view(),
            "3" => {
                let file_path = get_user_input("Enter the file path to export the collection:");
                match collection.export_to_file(&file_path) {
                    Ok(_) => println!("\n🗂️ Collection exported successfully."),
                    Err(e) => println!("Failed to export collection: {}", e),
                }
            }
            "4" => break,
            _ => println!("Invalid option. Please try again."),
        }
    }
}

/*
 * Function: get_user_input
 * ------------------------
 * Reads user input from the terminal, trims whitespace, and returns a sanitized string
 *
 * Parameters:
 * - prompt          Message displayed before getting input
 *
 * Returns:
 * - String          Trimmed user input
 */
 fn get_user_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error reading input");
    input.trim().to_string()
}

/*
 * Function: add_new_book
 * ----------------------
 * Allows the user to add a new book, either manually or via OCR scanning.
 * - Prompts the user for input method
 * - Uses OCR to extract book details from an image (if selected)
 * - Allows manual entry of title and author
 *
 * Parameters:
 * - collection     Reference to the Collection instance to store the new book
 */
fn add_new_book(collection: &mut Collection) {
    println!("\nDo you want to scan the book or enter the attributes manually?");
    println!("-------------------------------------------------------------------");
    println!("1. Scan Image 📸");
    println!("2. Enter Manually 📝");
    println!("-------------------------------------------------------------------");

    let input_method = get_user_input("Choose an option:");

    match input_method.trim().to_lowercase().as_str() {
        "1" => {

            let image_path = get_user_input("\nEnter the path to the image file:");
            
            match OCR::scan_image(&image_path) {
                Ok(text) => {
                    println!("Scanned text:\n {}", text);

                    let (title, author) = OCR::parse_scanned_text(&text);

                    let book = Book {
                        title,
                        author,
                    };

                    collection.add_book(book);
                    println!("\n📕 Book added to the collection.... \n");
                }
                Err(e) => println!("Failed to scan image: {}", e),
            }
        }
        "2" => {
            let title = get_user_input("\nEnter book title:");
            let author = get_user_input("\nEnter book author:");

            collection.add_book(Book {
                title: title.trim().to_string(),
                author: author.trim().to_string(),
            });
        }
        _ => println!("Invalid option. Please enter '1' to scan or '2' for manual."),
    }
}






