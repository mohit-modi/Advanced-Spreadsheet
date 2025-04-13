extern crate rust_lab;

use rust_lab::{Sheet, Cell};
use rust_lab::parser::{Parser, CommandType, init_parser, parse_command};

fn test_parser() {
    println!("Testing parser implementation...");
    
    // Create a new parser with reasonable dimensions
    let parser = init_parser(30, 26);
    println!("Parser initialized with 30 rows and 26 columns");
    
    // Test command parsing
    let test_cases = [
        ("q", CommandType::Exit),
        ("enable_output", CommandType::Control),
        ("disable_output", CommandType::Control),
        ("w", CommandType::Scroll),
        ("a", CommandType::Scroll),
        ("s", CommandType::Scroll),
        ("d", CommandType::Scroll),
        ("scroll_to A1", CommandType::ScrollTo),
        ("A1=123", CommandType::Assignment),
        ("A1=-123", CommandType::Assignment),
        ("A1=B1", CommandType::Assignment),
        ("A1=B1+C1", CommandType::Arithmetic),
        ("A1=10*D5", CommandType::Arithmetic),
        ("A1=SUM(A1:B5)", CommandType::Function),
        ("A1=MIN(A1:Z9)", CommandType::Function),
        ("A1=MAX(A1:Z9)", CommandType::Function),
        ("A1=AVG(A1:Z9)", CommandType::Function),
        ("A1=STDEV(A1:Z9)", CommandType::Function),
        ("A1=SLEEP(5)", CommandType::Function),
        ("A1=INVALID", CommandType::Invalid),
        ("A1=SUM(Z999:A1)", CommandType::InvalidRange),
    ];
    
    let mut passed = 0;
    for (i, (input, expected)) in test_cases.iter().enumerate() {
        let result = parse_command(&parser, input);
        let success = result == *expected;
        
        println!("Test {}: {:?} => {:?} ({})", 
            i+1, input, result, 
            if success { "PASSED" } else { "FAILED, expected {expected:?}" }
        );
        
        if success {
            passed += 1;
        }
    }
    
    println!("{} of {} parser tests passed", passed, test_cases.len());
    
    // Test validation functions
    println!("\nTesting cell validation:");
    let cell_tests = [
        ("A1", true),
        ("Z9", true),
        ("AA1", false),
        ("Z999", false),
        ("A0", false),
        ("A1000", false),
        ("1A", false),
        ("AAA1", false),
        ("AAAA1", false),
    ];
    
    for (cell, expected) in cell_tests {
        let valid = parser.is_valid_cell(cell);
        println!("Cell '{}': {} ({})", 
            cell, valid, 
            if valid == expected { "PASSED" } else { "FAILED" }
        );
    }
    
    println!("\nTesting range validation:");
    let range_tests = [
        ("A1:B2", true),
        ("A1:A10", true),
        ("A1:Z1", true),
        ("B2:A1", false),
        ("A10:A1", false),
        ("Z1:A1", false),
        ("A0:A1", false),
        ("A1:Z1000", false),
    ];
    
    for (range, expected) in range_tests {
        let valid = parser.is_valid_range(range);
        println!("Range '{}': {} ({})", 
            range, valid, 
            if valid == expected { "PASSED" } else { "FAILED" }
        );
    }
}

fn main() {
    // Test the parser implementation
    test_parser();
    
    // Example usage of your spreadsheet
    if let Some(mut sheet) = Sheet::new(30, 30) {
        println!("\nCreated a new spreadsheet");
        sheet.view();
        
        // Now you could make the spreadsheet interactive
        // by getting user input and using the parser
        // to execute commands
    } else {
        println!("Failed to create spreadsheet");
    }
}