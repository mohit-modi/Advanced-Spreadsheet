use spreadsheet_backend::formula::{
    avg_range, evaluate_arithmetic, evaluate_assignment, evaluate_function, max_range, min_range,
    stdev_range, sum_range,
};
use spreadsheet_backend::sheet::Sheet;

#[test]
fn test_cell_assignment() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Test numeric assignment
    let result = evaluate_assignment(&mut sheet, "A1=42", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 42);

    // Test cell reference assignment
    let result = evaluate_assignment(&mut sheet, "B1=A1", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 42);

    // Test invalid cell reference
    let result = evaluate_assignment(&mut sheet, "C1=-5", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, -5);
}

#[test]
fn test_arithmetic_operations() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up initial values
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "A2=5", false);

    // Test addition
    let result = evaluate_arithmetic(&mut sheet, "B1=A1+A2", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 15);

    // Test subtraction
    let result = evaluate_arithmetic(&mut sheet, "B2=A1-A2", false);
    assert!(result);
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 5);

    // Test multiplication
    let result = evaluate_arithmetic(&mut sheet, "B3=A1*A2", false);
    assert!(result);
    assert_eq!(sheet.get_cell(2, 1).unwrap().value, 50);

    // Test division
    let result = evaluate_arithmetic(&mut sheet, "B4=A1/A2", false);
    assert!(result);
    assert_eq!(sheet.get_cell(3, 1).unwrap().value, 2);

    // Test with constants
    let result = evaluate_arithmetic(&mut sheet, "C1=A1+20", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 30);
}

#[test]
fn test_function_evaluation() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up test data
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "A2=20", false);
    evaluate_assignment(&mut sheet, "A3=30", false);
    evaluate_assignment(&mut sheet, "A4=40", false);

    // Test MIN function
    let result = evaluate_function(&mut sheet, "B1=MIN(A1:A4)", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 10);

    // Test MAX function
    let result = evaluate_function(&mut sheet, "B2=MAX(A1:A4)", false);
    assert!(result);
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 40);

    // Test SUM function
    let result = evaluate_function(&mut sheet, "B3=SUM(A1:A4)", false);
    assert!(result);
    assert_eq!(sheet.get_cell(2, 1).unwrap().value, 100);

    // Test AVG function
    let result = evaluate_function(&mut sheet, "B4=AVG(A1:A4)", false);
    assert!(result);
    assert_eq!(sheet.get_cell(3, 1).unwrap().value, 25);

    // Test STDEV function
    let result = evaluate_function(&mut sheet, "B5=STDEV(A1:A4)", false);
    assert!(result);
    // The standard deviation of [10,20,30,40] is ~11.18, rounded to 11
    assert_eq!(sheet.get_cell(4, 1).unwrap().value, 11);

    // Test single value functions
    let result = evaluate_function(&mut sheet, "C1=MIN(A1)", false);
    assert!(result);
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 10);
}

#[test]
fn test_range_functions_directly() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up test data
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "A2=10", false);
    evaluate_assignment(&mut sheet, "A3=15", false);

    // Test min_range
    let result = min_range(&mut sheet, 5, 5, 0, 0, 2, 0, false);
    assert!(result);
    assert_eq!(sheet.get_cell(5, 5).unwrap().value, 5);

    // Test max_range
    let result = max_range(&mut sheet, 6, 5, 0, 0, 2, 0, false);
    assert!(result);
    assert_eq!(sheet.get_cell(6, 5).unwrap().value, 15);

    // Test sum_range
    let result = sum_range(&mut sheet, 7, 5, 0, 0, 2, 0, false);
    assert!(result);
    assert_eq!(sheet.get_cell(7, 5).unwrap().value, 30);

    // Test avg_range
    let result = avg_range(&mut sheet, 8, 5, 0, 0, 2, 0, false);
    assert!(result);
    assert_eq!(sheet.get_cell(8, 5).unwrap().value, 10);

    // Test with invalid cell
    evaluate_assignment(&mut sheet, "A4=X", false); // Invalid value
    let cell = sheet.get_cell_mut(3, 0).unwrap();
    cell.is_valid_value = false;

    // Test range with invalid data
    let result = min_range(&mut sheet, 9, 5, 0, 0, 3, 0, false);
    assert!(result);
    assert!(!sheet.get_cell(9, 5).unwrap().is_valid_value);
}

#[test]
fn test_complex_arithmetic_evaluation() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up initial values
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "A2=5", false);
    evaluate_assignment(&mut sheet, "A3=2", false);

    // Test division with zero
    evaluate_assignment(&mut sheet, "A4=0", false);
    let result = evaluate_arithmetic(&mut sheet, "B3=A1/A4", false);
    assert!(result);
    assert!(!sheet.get_cell(2, 1).unwrap().is_valid_value); // Division by zero should be invalid

    // Test expression with direct formula reference
    evaluate_arithmetic(&mut sheet, "C1=A1+A2", false);
    let result = evaluate_arithmetic(&mut sheet, "C2=C1+A3", false);
    assert!(result);
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 17); // (10+5) + 2 = 17
}

#[test]
fn test_nested_formula_references() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a chain of references
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "A2=10", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_arithmetic(&mut sheet, "B2=B1+A2", false);
    evaluate_function(&mut sheet, "C1=SUM(B1:B2)", false);
    evaluate_function(&mut sheet, "C2=AVG(A1:C1)", false);

    // Check each step
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 5); // A1
    assert_eq!(sheet.get_cell(1, 0).unwrap().value, 10); // A2
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 5); // B1
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 15); // B2
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 20); // C1

    // C2 = AVG of A1(5), B1(5), C1(20)
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 10); // C2 = (5+5+20)/3 = 10

    // Now update A1 and verify entire chain updates
    evaluate_assignment(&mut sheet, "A1=20", false);

    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 20); // A1
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 20); // B1
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 30); // B2
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 50); // C1
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 30); // C2 = (20+20+50)/3 = 30
}

#[test]
fn test_stdev_range_directly() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up test data
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "A2=10", false);
    evaluate_assignment(&mut sheet, "A3=10", false);
    evaluate_assignment(&mut sheet, "A4=10", false);

    // Test stdev with identical values (should be 0)
    let result = stdev_range(&mut sheet, 5, 5, 0, 0, 3, 0, false);
    assert!(result);
    assert_eq!(sheet.get_cell(5, 5).unwrap().value, 0);

    let result = stdev_range(&mut sheet, 6, 5, 0, 0, 0, 0, false);
    assert!(result);
    assert_eq!(sheet.get_cell(6, 5).unwrap().value, 0);

    // Test stdev with varied values
    evaluate_assignment(&mut sheet, "B1=5", false);
    evaluate_assignment(&mut sheet, "B2=15", false);
    evaluate_assignment(&mut sheet, "B3=10", false);
    evaluate_assignment(&mut sheet, "B4=20", false);

    let result = stdev_range(&mut sheet, 7, 5, 0, 1, 3, 1, false);
    assert!(result);
    assert_eq!(sheet.get_cell(7, 5).unwrap().value, 6); // Std dev of [5,15,10,20] ≈ 6.45

    // Test stdev with one invalid value in range
    let cell = sheet.get_cell_mut(0, 1).unwrap();
    cell.is_valid_value = false;

    let result = stdev_range(&mut sheet, 8, 5, 0, 1, 3, 1, false);
    assert!(result);
    assert!(!sheet.get_cell(8, 5).unwrap().is_valid_value);

    // Test recalculation flow
    let result = stdev_range(&mut sheet, 8, 5, 0, 1, 3, 1, true);
    assert!(result);
}

#[test]
fn test_cleanup_old_formula() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up a formula
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);

    // Verify A1 has B1 as child
    let parent_cell = sheet.get_cell(0, 0).unwrap();
    assert_eq!(parent_cell.child_list.len(), 1);
    assert_eq!(parent_cell.child_list[0], (0, 1));

    // Change B1 to a different formula, which should clean up the old formula
    evaluate_assignment(&mut sheet, "B1=20", false);

    // Check that A1 no longer has B1 as child
    let parent_cell = sheet.get_cell(0, 0).unwrap();
    assert_eq!(parent_cell.child_list.len(), 0);
}

#[test]
fn test_reevaluate_cell() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up dependencies
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_arithmetic(&mut sheet, "C1=B1+5", false);

    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 15);

    // Directly modify A1 without going through evaluation
    if let Some(cell) = sheet.get_cell_mut(0, 0) {
        cell.value = 20;
    }

    // Reevaluate B1 - should read updated A1
    spreadsheet_backend::formula::reevaluate_cell(&mut sheet, 0, 1);
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 20);

    // Reevaluate C1 - should read updated B1
    spreadsheet_backend::formula::reevaluate_cell(&mut sheet, 0, 2);
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 25);
}

#[test]
fn test_error_propagation() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Setup chain: A1 -> B1 -> C1 -> D1
    evaluate_assignment(&mut sheet, "A1=0", false);
    evaluate_arithmetic(&mut sheet, "B1=10/A1", false); // Division by zero
    evaluate_arithmetic(&mut sheet, "C1=B1+5", false); // Should be invalid
    evaluate_function(&mut sheet, "D1=SUM(B1:C1)", false); // Should be invalid

    // Check that errors propagate
    assert!(!sheet.get_cell(0, 1).unwrap().is_valid_value); // B1
    assert!(!sheet.get_cell(0, 2).unwrap().is_valid_value); // C1
    assert!(!sheet.get_cell(0, 3).unwrap().is_valid_value); // D1

    // Fix the error and see if values propagate correctly
    evaluate_assignment(&mut sheet, "A1=2", false);

    // Check that everything updates properly
    assert!(sheet.get_cell(0, 1).unwrap().is_valid_value);
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 5); // B1 = 10/2 = 5
    assert!(sheet.get_cell(0, 2).unwrap().is_valid_value);
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 10); // C1 = 5+5 = 10
    assert!(sheet.get_cell(0, 3).unwrap().is_valid_value);
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 15); // D1 = 5+10 = 15
}

#[test]
fn test_dependency_chain_updates() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a dependency chain
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_arithmetic(&mut sheet, "C1=B1+5", false);
    evaluate_arithmetic(&mut sheet, "D1=C1*2", false);
    evaluate_function(&mut sheet, "E1=SUM(A1:D1)", false);

    // Verify initial values
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 5); // A1 = 5
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 5); // B1 = 5
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 10); // C1 = 10
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 20); // D1 = 20
    assert_eq!(sheet.get_cell(0, 4).unwrap().value, 40); // E1 = 5+5+10+20 = 40

    // Update the root value
    evaluate_assignment(&mut sheet, "A1=10", false);

    // Verify all values updated
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 10); // A1 = 10
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 10); // B1 = 10
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 15); // C1 = 15
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 30); // D1 = 30
    assert_eq!(sheet.get_cell(0, 4).unwrap().value, 65); // E1 = 10+10+15+30 = 65
}

#[test]
fn test_complex_formulas() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Set up cells with values
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "A2=20", false);
    evaluate_assignment(&mut sheet, "A3=30", false);
    evaluate_assignment(&mut sheet, "A4=40", false);

    // Test various formula combinations
    evaluate_function(&mut sheet, "B1=SUM(A1:A4)", false);
    evaluate_arithmetic(&mut sheet, "B2=B1/4", false);
    evaluate_function(&mut sheet, "B3=MIN(A1:A4)", false);
    evaluate_function(&mut sheet, "B4=MAX(A1:A4)", false);
    evaluate_arithmetic(&mut sheet, "C1=B4-B3", false);
    evaluate_function(&mut sheet, "C2=AVG(B1:B4)", false);

    // Verify results
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 100); // B1 = 10+20+30+40 = 100
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 25); // B2 = 100/4 = 25
    assert_eq!(sheet.get_cell(2, 1).unwrap().value, 10); // B3 = 10
    assert_eq!(sheet.get_cell(3, 1).unwrap().value, 40); // B4 = 40
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 30); // C1 = 40-10 = 30
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 43); // C2 = (100+25+10+40)/4 = 43.75 ≈ 43
}

#[test]
fn test_dfs_toposort() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a simple dependency graph:
    // A1 → B1 → C1
    //  ↘ → B2 → C2
    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_arithmetic(&mut sheet, "C1=B1+5", false);
    evaluate_assignment(&mut sheet, "B2=A1", false);
    evaluate_arithmetic(&mut sheet, "C2=B2*2", false);

    // Verify setup
    assert_eq!(sheet.get_cell(0, 0).unwrap().child_list.len(), 2); // A1 has two children
    assert_eq!(sheet.get_cell(0, 1).unwrap().child_list.len(), 1); // B1 has one child
    assert_eq!(sheet.get_cell(1, 1).unwrap().child_list.len(), 1); // B2 has one child

    // Create a stack for topological sort
    let mut stack = spreadsheet_backend::utils::create_stack();

    // Run DFS toposort from A1
    spreadsheet_backend::formula::dfs_toposort(&mut sheet, &mut stack, 0, 0);

    // After toposort, the stack should have cells in reverse dependency order
    // The order should be: A1, B1/B2, C1/C2 (last to first)

    // Check the order of cells in the stack by popping (order may vary between B1/B2 and C1/C2)
    let mut popped_cells = Vec::new();
    while let Some(cell) = spreadsheet_backend::utils::pop(&mut stack) {
        popped_cells.push(cell);
    }

    // The first cell popped should be A1
    assert_eq!(popped_cells[0], (0, 0));

    // Verify visited flags are set for all involved cells
    assert_eq!(sheet.get_cell(0, 0).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(0, 1).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(0, 2).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(1, 1).unwrap().is_visited, 1);
    assert_eq!(sheet.get_cell(1, 2).unwrap().is_visited, 1);

    // Restore visited flags using BFS
    spreadsheet_backend::cycle_check::bfs_restore(&mut sheet, 0, 0);

    // Verify visited flags are reset
    assert_eq!(sheet.get_cell(0, 0).unwrap().is_visited, 0);
    assert_eq!(sheet.get_cell(0, 1).unwrap().is_visited, 0);
    assert_eq!(sheet.get_cell(0, 2).unwrap().is_visited, 0);
    assert_eq!(sheet.get_cell(1, 1).unwrap().is_visited, 0);
    assert_eq!(sheet.get_cell(1, 2).unwrap().is_visited, 0);
}

#[test]
fn test_update_cell_children() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a multi-level dependency graph
    // A1 → B1 → C1 → D1
    //  ↘ → B2 ⟶ ↗
    //  ↘ → → → D2
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_assignment(&mut sheet, "B2=A1", false);
    evaluate_arithmetic(&mut sheet, "C1=B1+B2", false);
    evaluate_arithmetic(&mut sheet, "D1=C1*2", false);
    evaluate_arithmetic(&mut sheet, "D2=A1+B2", false);

    // Verify initial values
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 5); // A1 = 5
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 5); // B1 = 5
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 5); // B2 = 5
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 10); // C1 = 5+5 = 10
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 20); // D1 = 10*2 = 20
    assert_eq!(sheet.get_cell(1, 3).unwrap().value, 10); // D2 = 5+5 = 10

    // Modify A1 directly without using evaluate_assignment
    if let Some(cell) = sheet.get_cell_mut(0, 0) {
        cell.value = 10;
    }

    // Update all dependent cells
    spreadsheet_backend::formula::update_cell_children(&mut sheet, 0, 0);

    // Verify all values were properly updated
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 10); // A1 = 10
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 10); // B1 = 10
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 10); // B2 = 10
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 20); // C1 = 10+10 = 20
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 40); // D1 = 20*2 = 40
    assert_eq!(sheet.get_cell(1, 3).unwrap().value, 20); // D2 = 10+10 = 20

    // Test error propagation
    if let Some(cell) = sheet.get_cell_mut(0, 0) {
        cell.is_valid_value = false;
    }

    // Update all dependent cells
    spreadsheet_backend::formula::update_cell_children(&mut sheet, 0, 0);

    // Verify error propagated through the entire chain
    assert!(!sheet.get_cell(0, 0).unwrap().is_valid_value); // A1
    assert!(!sheet.get_cell(0, 1).unwrap().is_valid_value); // B1
    assert!(!sheet.get_cell(1, 1).unwrap().is_valid_value); // B2
    assert!(!sheet.get_cell(0, 2).unwrap().is_valid_value); // C1
    assert!(!sheet.get_cell(0, 3).unwrap().is_valid_value); // D1
    assert!(!sheet.get_cell(1, 3).unwrap().is_valid_value); // D2

    // Test with a cell that has no dependencies
    let mut isolated_sheet = Sheet::new(5, 5).unwrap();
    evaluate_assignment(&mut isolated_sheet, "A1=42", false);

    // This should do nothing but not crash
    spreadsheet_backend::formula::update_cell_children(&mut isolated_sheet, 0, 0);
    assert_eq!(isolated_sheet.get_cell(0, 0).unwrap().value, 42);
}

#[test]
fn test_complex_dependency_update() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a complex dependency graph with multiple paths to the same node
    //     A1
    //    /  \
    //   B1   B2
    //  / \   / \
    // C1  C2    C3
    //  \  / \   /
    //   D1   D2
    //    \   /
    //     E1

    evaluate_assignment(&mut sheet, "A1=10", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_assignment(&mut sheet, "B2=A1", false);
    evaluate_arithmetic(&mut sheet, "C1=B1-5", false);
    evaluate_arithmetic(&mut sheet, "C2=B1+B2", false);
    evaluate_arithmetic(&mut sheet, "C3=B2*2", false);
    evaluate_function(&mut sheet, "D1=SUM(C1:C2)", false);
    evaluate_arithmetic(&mut sheet, "D2=C2+C3", false);
    evaluate_function(&mut sheet, "E1=AVG(D1:D2)", false);

    // Verify initial complex structure values
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 10); // A1 = 10
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 10); // B1 = 10
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 10); // B2 = 10
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 5); // C1 = 10-5 = 5
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 20); // C2 = 10+10 = 20
    assert_eq!(sheet.get_cell(2, 2).unwrap().value, 20); // C3 = 10*2 = 20
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 25); // D1 = 5+20 = 25
    assert_eq!(sheet.get_cell(1, 3).unwrap().value, 40); // D2 = 20+20 = 40
    assert_eq!(sheet.get_cell(0, 4).unwrap().value, 32); // E1 = (25+40)/2 = 32.5 ≈ 32

    // Update the root value
    if let Some(cell) = sheet.get_cell_mut(0, 0) {
        cell.value = 20;
    }

    // Update all dependent cells
    spreadsheet_backend::formula::update_cell_children(&mut sheet, 0, 0);

    // Verify all values were correctly updated through complex paths
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 20); // A1 = 20
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 20); // B1 = 20
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 20); // B2 = 20
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 15); // C1 = 20-5 = 15
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 40); // C2 = 20+20 = 40
    assert_eq!(sheet.get_cell(2, 2).unwrap().value, 40); // C3 = 20*2 = 40
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, 55); // D1 = 15+40 = 55
    assert_eq!(sheet.get_cell(1, 3).unwrap().value, 80); // D2 = 40+40 = 80
    assert_eq!(sheet.get_cell(0, 4).unwrap().value, 67); // E1 = (55+80)/2 = 67.5 ≈ 67
}

#[test]
fn test_sleep_function() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Test SLEEP with direct value (using 0 to not slow down tests)
    let result = evaluate_function(&mut sheet, "A1=SLEEP(0)", false);
    assert!(result);
    assert!(sheet.get_cell(0, 0).unwrap().is_valid_value);
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 0);

    // Test SLEEP with reference to another cell
    evaluate_assignment(&mut sheet, "B1=1", false);
    let result = evaluate_function(&mut sheet, "C1=SLEEP(B1)", false);
    assert!(result);
    assert!(sheet.get_cell(0, 2).unwrap().is_valid_value);
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 1);

    // Test with negative value (should set value but not actually sleep)
    let result = evaluate_function(&mut sheet, "D1=SLEEP(-5)", false);
    assert!(result);
    assert!(sheet.get_cell(0, 3).unwrap().is_valid_value);
    assert_eq!(sheet.get_cell(0, 3).unwrap().value, -5);

    // Test with invalid cell reference
    if let Some(cell) = sheet.get_cell_mut(0, 1) {
        cell.is_valid_value = false;
    }
    let result = evaluate_function(&mut sheet, "E1=SLEEP(B1)", false);
    assert!(result);
    assert!(!sheet.get_cell(0, 4).unwrap().is_valid_value);
}

#[test]
fn test_sleep_with_dependencies() {
    let mut sheet = Sheet::new(10, 10).unwrap();

    // Create a dependency chain with SLEEP
    // A1 → B1(=SLEEP(A1)) → C1(=B1+5)
    evaluate_assignment(&mut sheet, "A1=0", false);
    evaluate_function(&mut sheet, "B1=SLEEP(A1)", false);
    evaluate_arithmetic(&mut sheet, "C1=B1+5", false);

    // Verify initial values
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 0); // A1 = 0
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 0); // B1 = SLEEP(0) = 0
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 5); // C1 = 0+5 = 5

    // Update the root value
    evaluate_assignment(&mut sheet, "A1=1", false);

    // Verify dependency chain updates
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 1); // A1 = 1
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 1); // B1 = SLEEP(1) = 1
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 6); // C1 = 1+5 = 6

    // Test error propagation
    if let Some(cell) = sheet.get_cell_mut(0, 0) {
        cell.is_valid_value = false;
    }

    // Update all dependent cells
    spreadsheet_backend::formula::update_cell_children(&mut sheet, 0, 0);

    // Verify error propagation through the chain
    assert!(!sheet.get_cell(0, 0).unwrap().is_valid_value); // A1 invalid
    assert!(!sheet.get_cell(0, 1).unwrap().is_valid_value); // B1 invalid
    assert!(!sheet.get_cell(0, 2).unwrap().is_valid_value); // C1 invalid
}
