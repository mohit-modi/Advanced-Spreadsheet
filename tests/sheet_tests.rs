use spreadsheet_backend::sheet::{create_sheet, view_sheet, scroll_viewport, scroll_to_cell, parse_cell_ref, col_ref_to_index};

#[test]
fn test_sheet_creation() {
    // Valid sheet creation
    let sheet = create_sheet(10, 10);
    assert!(sheet.is_some());
    
    // Invalid dimensions
    let invalid_sheet1 = create_sheet(0, 10);
    assert!(invalid_sheet1.is_none());
    
    let invalid_sheet2 = create_sheet(10, 0);
    assert!(invalid_sheet2.is_none());
    
    let invalid_sheet3 = create_sheet(1000, 10); // Exceeds MAX_ROW
    assert!(invalid_sheet3.is_none());
    
    let invalid_sheet4 = create_sheet(10, 20000); // Exceeds MAX_COL
    assert!(invalid_sheet4.is_none());
}

#[test]
fn test_cell_access() {
    let mut sheet = create_sheet(5, 5).unwrap();
    
    // Get non-mutable reference
    let cell = sheet.get_cell(1, 1);
    assert!(cell.is_some());
    assert_eq!(cell.unwrap().row, 1);
    assert_eq!(cell.unwrap().col, 1);
    
    // Get mutable reference and modify
    if let Some(cell) = sheet.get_cell_mut(2, 2) {
        cell.value = 42;
    }
    
    // Verify modification
    assert_eq!(sheet.get_cell(2, 2).unwrap().value, 42);
    
    // Out of bounds access
    assert!(sheet.get_cell(10, 10).is_none());
    assert!(sheet.get_cell_mut(10, 10).is_none());
}

#[test]
fn test_viewport_scrolling() {
    let mut sheet = create_sheet(20, 20).unwrap();
    
    // Test horizontal scrolling
    scroll_viewport(&mut sheet, 'd'); // Right
    scroll_viewport(&mut sheet, 'a'); // Left
    
    // Test vertical scrolling
    scroll_viewport(&mut sheet, 'w'); // Up
    scroll_viewport(&mut sheet, 's'); // Down
    
    // Scroll to specific cell
    let result = scroll_to_cell(&mut sheet, "B10");
    assert!(result);
    
    // Scroll to invalid cell
    let result = scroll_to_cell(&mut sheet, "ZZ999");
    assert!(!result);
}

#[test]
fn test_cell_reference_parsing() {
    // Test simple cell references
    let cell_ref = parse_cell_ref("A1");
    assert_eq!(cell_ref, Some((0, 0)));
    
    // Test double letter column
    let cell_ref = parse_cell_ref("AA10");
    assert_eq!(cell_ref, Some((9, 26)));
    
    // Test triple letter column
    let cell_ref = parse_cell_ref("AAA1");
    assert_eq!(cell_ref, Some((0, 26*26 + 26)));
    
    // Test invalid references
    assert_eq!(parse_cell_ref("1A"), None);
    assert_eq!(parse_cell_ref(""), None);
    
    // Test column reference parsing
    assert_eq!(col_ref_to_index("A"), Some(0));
    assert_eq!(col_ref_to_index("Z"), Some(25));
    assert_eq!(col_ref_to_index("AA"), Some(26));
    assert_eq!(col_ref_to_index("123"), None);
}

#[test]
fn test_view_sheet() {
    let sheet = create_sheet(5, 5).unwrap();
    
    // Test with output enabled and disabled
    view_sheet(&sheet, true);
    view_sheet(&sheet, false);
}