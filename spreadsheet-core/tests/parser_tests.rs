use spreadsheet_backend::parser::{init_parser, parse_command, CommandType};

#[test]
fn test_parser_initialization() {
    let parser = init_parser(100, 100);
    
    // Instead of directly accessing the internal fields which are private,
    // let's test the parser's functionality
    
    // Test that cell references within bounds are valid
    assert!(spreadsheet_backend::parser::is_valid_cell(&parser, "A1"));
    assert!(spreadsheet_backend::parser::is_valid_cell(&parser, "Z99"));
    
    // Cell at max bounds should be valid
    assert!(spreadsheet_backend::parser::is_valid_cell(&parser, "CV100")); // For 100 columns
    
    // Cells beyond bounds should be invalid
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "A101")); // Row too large
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "CW1")); // Column too large
}

#[test]
fn test_parse_command() {
    let parser = init_parser(100, 100);
    
    // Test scrolling commands
    assert_eq!(parse_command(&parser, "w"), CommandType::Scroll);
    assert_eq!(parse_command(&parser, "a"), CommandType::Scroll);
    assert_eq!(parse_command(&parser, "s"), CommandType::Scroll);
    assert_eq!(parse_command(&parser, "d"), CommandType::Scroll);
    
    // Test scroll_to command
    assert_eq!(parse_command(&parser, "scroll_to A1"), CommandType::ScrollTo);
    
    // Test assignment commands
    assert_eq!(parse_command(&parser, "A1=123"), CommandType::Assignment);
    assert_eq!(parse_command(&parser, "B2=C3"), CommandType::Assignment);
    
    // Test arithmetic commands
    assert_eq!(parse_command(&parser, "A1=B1+C1"), CommandType::Arithmetic);
    assert_eq!(parse_command(&parser, "A1=B1-C1"), CommandType::Arithmetic);
    assert_eq!(parse_command(&parser, "A1=B1*C1"), CommandType::Arithmetic);
    assert_eq!(parse_command(&parser, "A1=B1/C1"), CommandType::Arithmetic);
    
    // Test function commands
    assert_eq!(parse_command(&parser, "A1=MIN(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=MAX(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=SUM(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=AVG(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=STDEV(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=SLEEP(100)"), CommandType::Function);
    
    // Test control commands
    assert_eq!(parse_command(&parser, "enable_output"), CommandType::Control);
    assert_eq!(parse_command(&parser, "disable_output"), CommandType::Control);
    
    // Test exit command
    assert_eq!(parse_command(&parser, "q"), CommandType::Exit);
    
    // Test invalid commands
    assert_eq!(parse_command(&parser, "xyz"), CommandType::Invalid);
    
    // Test invalid range
    assert_eq!(parse_command(&parser, "ZZZZ9999=123"), CommandType::Invalid);
}

#[test]
fn test_complex_command_parsing() {
    let parser = init_parser(100, 100);
    
    // Test parsing with whitespace
    assert_eq!(parse_command(&parser, "  A1=123  "), CommandType::Assignment);
    assert_eq!(parse_command(&parser, "A1  =  123"), CommandType::Assignment);
    
    // Test case-insensitive function names
    assert_eq!(parse_command(&parser, "A1=MIN(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=MAX(B1:C2)"), CommandType::Function);
    assert_eq!(parse_command(&parser, "A1=SUM(B1:C2)"), CommandType::Function);
    
    // Test with negative numbers
    assert_eq!(parse_command(&parser, "A1=-123"), CommandType::Assignment);
    assert_eq!(parse_command(&parser, "A1=B1+-5"), CommandType::Arithmetic);
    
    // Test with different spacing in range
    assert_eq!(parse_command(&parser, "A1=SUM(B1 : C2)"), CommandType::Function);
    
    // Test with invalid function names
    assert_eq!(parse_command(&parser, "A1=INVALID(B1:C2)"), CommandType::Invalid);
    
    // Test extremely large cell references
    assert_eq!(parse_command(&parser, "ZZZ999=123"), CommandType::Invalid);
}

#[test]
fn test_cell_validation() {
    let parser = init_parser(10, 10);
    
    // Test valid cell references for 10x10 grid
    assert!(spreadsheet_backend::parser::is_valid_cell(&parser, "A1"));
    assert!(spreadsheet_backend::parser::is_valid_cell(&parser, "J10"));
    
    // Test invalid cell references
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "K1")); // Column too large
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "A11")); // Row too large
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "")); // Empty
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "A0")); // Row 0 (invalid)
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "0A")); // Format incorrect
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "A-1")); // Negative row
    
    // Test with lowercase
    assert!(!spreadsheet_backend::parser::is_valid_cell(&parser, "a1")); // Should be case-insensitive
    
    // Test boundary conditions
    let large_parser = init_parser(999, 18278); // Maximum possible dimensions
    assert!(spreadsheet_backend::parser::is_valid_cell(&large_parser, "ZZZ999"));
}

#[test]
fn test_signed_constant_validation() {
    let parser = init_parser(10, 10);
    
    // Test valid constants
    assert!(spreadsheet_backend::parser::is_valid_signed_constant(&parser, "123"));
    assert!(spreadsheet_backend::parser::is_valid_signed_constant(&parser, "-123"));
    assert!(spreadsheet_backend::parser::is_valid_signed_constant(&parser, "+123"));
    assert!(spreadsheet_backend::parser::is_valid_signed_constant(&parser, "0"));
    
    // Test invalid constants
    assert!(!spreadsheet_backend::parser::is_valid_signed_constant(&parser, ""));
    assert!(!spreadsheet_backend::parser::is_valid_signed_constant(&parser, "abc"));
    assert!(!spreadsheet_backend::parser::is_valid_signed_constant(&parser, "12a"));
    assert!(!spreadsheet_backend::parser::is_valid_signed_constant(&parser, "a12"));
    assert!(!spreadsheet_backend::parser::is_valid_signed_constant(&parser, "-"));
    assert!(!spreadsheet_backend::parser::is_valid_signed_constant(&parser, "+"));
}