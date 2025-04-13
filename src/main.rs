extern crate rust_lab;  // Changed from Rust_Lab to rust_lab (lowercase)
use rust_lab::Sheet;  // Changed from Rust_Lab to rust_lab (lowercase)
use rust_lab::Cell;

fn main() {
    // Example usage of your spreadsheet
    if let Some(mut sheet) = Sheet::new(30, 30) {
        println!("Created a new spreadsheet");
        sheet.view();
        
        // Add more functionality here based on your C project's main function
    } else {
        println!("Failed to create spreadsheet");
    }
}