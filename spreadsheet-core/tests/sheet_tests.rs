use spreadsheet_backend::sheet::{
    col_ref_to_index, create_sheet, parse_cell_ref, scroll_to_cell, scroll_viewport, view_sheet,
};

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
fn test_viewport_handling() {
    let mut sheet = create_sheet(100, 100).unwrap();

    // Test scrolling to boundaries
    // First, scroll to 0,0
    // sheet.set_view_position(0, 0);
    assert_eq!(sheet.get_view_row(), 0);
    assert_eq!(sheet.get_view_col(), 0);

    // Scroll past top-left (should stay at 0,0)
    scroll_viewport(&mut sheet, 'w');
    scroll_viewport(&mut sheet, 'a');
    assert_eq!(sheet.get_view_row(), 0);
    assert_eq!(sheet.get_view_col(), 0);

    // Scroll to bottom-right
    for _ in 0..20 {
        scroll_viewport(&mut sheet, 's');
        scroll_viewport(&mut sheet, 'd');
    }

    assert_eq!(sheet.get_view_row(), 90);
    assert_eq!(sheet.get_view_col(), 90);

    // Test direct scrolling to a cell
    scroll_to_cell(&mut sheet, "A1");
    assert_eq!(sheet.get_view_row(), 0);
    assert_eq!(sheet.get_view_col(), 0);

    scroll_to_cell(&mut sheet, "Z100");
    // Should scroll to put this cell in view
    assert!(sheet.get_view_row() > 0);
    assert!(sheet.get_view_col() > 0);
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
    assert_eq!(cell_ref, Some((0, 26 * 26 + 26)));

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

#[test]
fn test_sheet_manipulation() {
    let mut sheet = create_sheet(10, 10).unwrap();

    // Test setting and getting cell values
    if let Some(cell) = sheet.get_cell_mut(0, 0) {
        cell.value = 42;
        cell.is_valid_value = true;
    }
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 42);

    // Test boundary conditions
    assert!(sheet.get_cell(9, 9).is_some()); // Last valid cell
    assert!(sheet.get_cell(10, 9).is_none()); // Just beyond rows
    assert!(sheet.get_cell(9, 10).is_none()); // Just beyond columns

    // Test create_sheet with invalid dimensions
    assert!(create_sheet(0, 10).is_none()); // Invalid rows
    assert!(create_sheet(10, 0).is_none()); // Invalid columns
    assert!(create_sheet(1000, 10).is_none()); // Rows too large
    assert!(create_sheet(10, 20000).is_none()); // Columns too large

    // Test viewport edge cases
    let mut sheet = create_sheet(5, 5).unwrap();
    // Set initial viewport to 0,0
    scroll_viewport(&mut sheet, 'h'); // Invalid direction - should do nothing

    // Try to scroll beyond edges
    for _ in 0..20 {
        scroll_viewport(&mut sheet, 'w'); // Scroll up 20 times
    }
    // Viewport should be at top
    assert_eq!(sheet.get_view_row(), 0);

    for _ in 0..20 {
        scroll_viewport(&mut sheet, 'a'); // Scroll left 20 times
    }
    // Viewport should be at left edge
    assert_eq!(sheet.get_view_col(), 0);

    // Scroll down and right to edge
    for _ in 0..20 {
        scroll_viewport(&mut sheet, 's'); // Scroll down
        scroll_viewport(&mut sheet, 'd'); // Scroll right
    }

    // Test output toggling
    sheet.set_output(false);
    assert!(!sheet.is_output_enabled());
    sheet.set_output(true);
    assert!(sheet.is_output_enabled());
}
