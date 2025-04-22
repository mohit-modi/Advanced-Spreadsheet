use spreadsheet_backend::cycle_check::{
    bfs_restore, check_for_cycle, extract_parents, extract_range, extract_sleep_arg,
    is_valid_formula,
};
use spreadsheet_backend::formula::{evaluate_assignment, evaluate_function};
use spreadsheet_backend::sheet::Sheet;

#[test]
fn test_cycle_detection() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up a cycle: A1 -> B1 -> C1 -> A1
    evaluate_assignment(&mut sheet, "A1=B1", false);
    evaluate_assignment(&mut sheet, "B1=C1", false);

    // This creates a cycle
    let result = check_for_cycle(&mut sheet, 0, 2, 0, 0, 0, 0, false);
    assert!(result); // Should detect cycle

    // Test with non-cyclic dependencies
    let mut sheet = Sheet::new(10, 10).unwrap();
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    let result = check_for_cycle(&mut sheet, 1, 1, 0, 0, 0, 0, false);
    assert!(!result); // No cycle

    // Test with range
    let result = check_for_cycle(&mut sheet, 2, 2, 0, 0, 1, 1, true);
    assert!(!result); // No cycle in range
}

#[test]
fn test_complex_cycle_detection() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up a complex dependency chain: A1 -> B1 -> C1 -> D1 -> A2
    evaluate_assignment(&mut sheet, "A1=B1", false);
    evaluate_assignment(&mut sheet, "B1=C1", false);
    evaluate_assignment(&mut sheet, "C1=D1", false);
    evaluate_assignment(&mut sheet, "D1=A2", false);

    let result = check_for_cycle(&mut sheet, 1, 0, 0, 0, 0, 0, false);
    assert!(result); // Should detect cycle

    // Test cycle detection with ranges
    let mut sheet = Sheet::new(10, 10).unwrap();
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_function(&mut sheet, "B1=SUM(A1:A3)", false);
    evaluate_assignment(&mut sheet, "A2=B1", false);

    // This should detect a cycle because A2 is part of the range that B1 depends on
    let result = check_for_cycle(&mut sheet, 1, 0, 0, 1, 0, 1, true);
    assert!(result);
}

#[test]
fn test_bfs_restore() {
    let mut sheet = Sheet::new(5, 5).unwrap();

    // Mark cells as visited
    for i in 0..3 {
        for j in 0..3 {
            if let Some(cell) = sheet.get_cell_mut(i, j) {
                cell.is_visited = 1;
            }
        }
    }

    // Create dependency relationships - only create diagonal path
    for i in 0..2 {
        for j in 0..2 {
            if let Some(cell) = sheet.get_cell_mut(i, j) {
                cell.child_list.push((i + 1, j + 1));
            }
        }
    }

    // Restore visited flags using BFS
    bfs_restore(&mut sheet, 0, 0);

    // Check that cells along the diagonal are restored (reachable from 0,0)
    assert_eq!(sheet.get_cell(0, 0).unwrap().is_visited, 0);
    assert_eq!(sheet.get_cell(1, 1).unwrap().is_visited, 0);
    assert_eq!(sheet.get_cell(2, 2).unwrap().is_visited, 0);

    // Check that other cells are still marked as visited (not reached by BFS)
    assert_eq!(sheet.get_cell(0, 1).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(0, 2).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(1, 0).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(1, 2).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(2, 0).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(2, 1).unwrap().is_visited, 1);
}

#[test]
fn test_extract_range() {
    let mut r1 = -1;
    let mut c1 = -1;
    let mut r2 = -1;
    let mut c2 = -1;

    // Test simple range
    extract_range("A1:B2", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert_eq!(r2, 1);
    assert_eq!(c2, 1);

    // Test single cell
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("C3", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 2);
    assert_eq!(c1, 2);
    assert_eq!(r2, 2);
    assert_eq!(c2, 2);

    // Test with whitespace
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("  D4  :  E5  ", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 3);
    assert_eq!(c1, 3);
    assert_eq!(r2, 4);
    assert_eq!(c2, 4);

    // Test invalid reference
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("invalid", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, -1);
    assert_eq!(c1, -1);
    assert_eq!(r2, -1);
    assert_eq!(c2, -1);
}

#[test]
fn test_extract_range_edge_cases() {
    let mut r1 = -1;
    let mut c1 = -1;
    let mut r2 = -1;
    let mut c2 = -1;

    // Test valid formats
    extract_range("A1:B2", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert_eq!(r2, 1);
    assert_eq!(c2, 1);

    // Test with spaces
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range(" A2 : B1 ", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 1);
    assert_eq!(c1, 0);
    assert_eq!(r2, 0);
    assert_eq!(c2, 1);

    // Test single cell (no colon)
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("A1:A1", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert_eq!(r2, 0);
    assert_eq!(c2, 0);
}

#[test]
fn test_extract_range_advanced() {
    let mut r1 = -1;
    let mut c1 = -1;
    let mut r2 = -1;
    let mut c2 = -1;

    // Test with extra spaces
    extract_range("  A1  :  B2  ", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert_eq!(r2, 1);
    assert_eq!(c2, 1);

    // Test with lowercase
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("a1:b2", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert_eq!(r2, 1);
    assert_eq!(c2, 1);

    // Test multi-character column references
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("AA1:AB2", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 26);
    assert_eq!(r2, 1);
    assert_eq!(c2, 27);

    // Test max column references
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_range("ZZ1:ZZ2", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 701); // ZZ is 26*26+25 = 701
    assert_eq!(r2, 1);
    assert_eq!(c2, 701);
}

#[test]
fn test_extract_sleep_arg() {
    let mut r1 = -1;
    let mut c1 = -1;
    let mut r2 = -1;
    let mut c2 = -1;

    // Test numeric sleep argument
    extract_sleep_arg("500)", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, -1); // No cell reference, so -1

    // Test cell reference sleep argument
    extract_sleep_arg("A1)", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);

    // Test invalid argument
    r1 = 0;
    extract_sleep_arg(")", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, -1);
}

#[test]
fn test_extract_sleep_arg_advanced() {
    let mut r1 = -1;
    let mut c1 = -1;
    let mut r2 = -1;
    let mut c2 = -1;

    // Test with spaces
    extract_sleep_arg("  500  )", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, -1); // Numeric constant doesn't set cell coords

    // Test with cell reference and spaces
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_sleep_arg("  A1  )", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);

    // Test with lowercase cell reference
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_sleep_arg("a1)", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);

    // Test with multi-character column
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    extract_sleep_arg("AB10)", &mut r1, &mut c1, &mut r2, &mut c2);
    assert_eq!(r1, 9);
    assert_eq!(c1, 27); // AB is 26+1 = 27
}

#[test]
fn test_is_valid_formula() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Test valid formula - no cycles
    let result = is_valid_formula(&mut sheet, 5, 5, "A1+B1", 1);
    assert!(result);

    // Test range function formula
    let result = is_valid_formula(&mut sheet, 5, 5, "MIN(A1:B2)", 2);
    assert!(result);

    // Setup potential cycle
    evaluate_assignment(&mut sheet, "A1=B1", false);
    evaluate_assignment(&mut sheet, "B1=C1", false);

    // Test with potential cycle
    let result = is_valid_formula(&mut sheet, 0, 2, "A1", 0);
    assert!(!result); // Should detect cycle

    // Test sleep function
    let result = is_valid_formula(&mut sheet, 5, 5, "SLEEP(100)", 2);
    assert!(result);
}

#[test]
fn test_extract_parents() {
    let sheet = Sheet::new(10, 10).unwrap();
    let mut r1 = -1;
    let mut c1 = -1;
    let mut r2 = -1;
    let mut c2 = -1;
    let mut is_range = false;

    // Test MIN function
    extract_parents(
        &sheet,
        "MIN(A1:B2)",
        &mut r1,
        &mut c1,
        &mut r2,
        &mut c2,
        &mut is_range,
        2,
    );
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert_eq!(r2, 1);
    assert_eq!(c2, 1);
    assert!(is_range);

    // Test MAX function
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    is_range = false;
    extract_parents(
        &sheet,
        "MAX(C3:D4)",
        &mut r1,
        &mut c1,
        &mut r2,
        &mut c2,
        &mut is_range,
        2,
    );
    assert_eq!(r1, 2);
    assert_eq!(c1, 2);
    assert_eq!(r2, 3);
    assert_eq!(c2, 3);
    assert!(is_range);

    // Test SLEEP function
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    is_range = false;
    extract_parents(
        &sheet,
        "SLEEP(A1)",
        &mut r1,
        &mut c1,
        &mut r2,
        &mut c2,
        &mut is_range,
        2,
    );
    assert_eq!(r1, 0);
    assert_eq!(c1, 0);
    assert!(!is_range);

    // Test cell reference in arithmetic
    r1 = -1;
    c1 = -1;
    r2 = -1;
    c2 = -1;
    is_range = false;
    extract_parents(
        &sheet,
        "B1",
        &mut r1,
        &mut c1,
        &mut r2,
        &mut c2,
        &mut is_range,
        1,
    );
    assert_eq!(r1, 0);
    assert_eq!(c1, 1);
    assert!(!is_range);
}

#[test]
fn test_nested_cycles() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a nested dependency structure
    // A1 -> B1 -> C1
    //       B1 -> C2
    //       B1 -> C3 -> D1 -> A1 (cycle)
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_assignment(&mut sheet, "C1=B1", false);
    evaluate_assignment(&mut sheet, "C2=B1", false);
    evaluate_assignment(&mut sheet, "C3=B1", false);
    evaluate_assignment(&mut sheet, "D1=C3", false);

    // Trying to make A1 depend on D1 should detect a cycle
    let result = check_for_cycle(&mut sheet, 0, 0, 2, 2, 2, 2, false);
    assert!(result); // Should detect cycle

    // Making other cells depend on each other should be fine
    let result = check_for_cycle(&mut sheet, 0, 0, 2, 0, 2, 0, false);
    assert!(!result); // No cycle here
}
