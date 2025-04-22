use spreadsheet_backend::cell::{make_child, delete_child, Cell};
use spreadsheet_backend::sheet::Sheet;

#[test]
fn test_cell_creation() {
    let cell = Cell::new(5, 10);
    assert_eq!(cell.value, 0);
    assert_eq!(cell.row, 5);
    assert_eq!(cell.col, 10);
    assert_eq!(cell.is_valid_value, true);
    assert_eq!(cell.has_formula, false);
    assert_eq!(cell.formula_type, -1);
    assert_eq!(cell.child_list.len(), 0);
    assert_eq!(cell.is_visited, 0);
}

#[test]
fn test_add_child() {
    let mut cell = Cell::new(1, 1);
    cell.add_child(2, 2);
    assert_eq!(cell.child_list.len(), 1);
    assert_eq!(cell.child_list[0], (2, 2));
    
    // Test duplicate prevention
    cell.add_child(2, 2);
    assert_eq!(cell.child_list.len(), 1);
    
    // Add another child
    cell.add_child(3, 3);
    assert_eq!(cell.child_list.len(), 2);
    assert_eq!(cell.child_list[1], (3, 3));
}

#[test]
fn test_remove_child() {
    let mut cell = Cell::new(1, 1);
    cell.add_child(2, 2);
    cell.add_child(3, 3);
    
    // Remove existing child
    cell.remove_child(2, 2);
    assert_eq!(cell.child_list.len(), 1);
    assert_eq!(cell.child_list[0], (3, 3));
    
    // Remove non-existent child (should do nothing)
    cell.remove_child(4, 4);
    assert_eq!(cell.child_list.len(), 1);
    
    // Remove last child
    cell.remove_child(3, 3);
    assert_eq!(cell.child_list.len(), 0);
}

#[test]
fn test_make_child() {
    let mut sheet = Sheet::new(5, 5).unwrap();
    make_child(&mut sheet, 1, 1, 2, 2);
    
    // Check that the parent cell now has the child reference
    if let Some(parent) = sheet.get_cell(1, 1) {
        assert_eq!(parent.child_list.len(), 1);
        assert_eq!(parent.child_list[0], (2, 2));
    } else {
        panic!("Parent cell not found");
    }
}

#[test]
fn test_delete_child() {
    let mut sheet = Sheet::new(5, 5).unwrap();
    make_child(&mut sheet, 1, 1, 2, 2);
    delete_child(&mut sheet, 1, 1, 2, 2);
    
    // Check that the child reference was removed
    if let Some(parent) = sheet.get_cell(1, 1) {
        assert_eq!(parent.child_list.len(), 0);
    } else {
        panic!("Parent cell not found");
    }
    
    // Test deleting non-existent relationship
    delete_child(&mut sheet, 3, 3, 4, 4); // Should not panic
}