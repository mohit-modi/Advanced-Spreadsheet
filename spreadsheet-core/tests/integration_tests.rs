use spreadsheet_backend::formula::{evaluate_assignment, evaluate_arithmetic, evaluate_function};
use spreadsheet_backend::sheet::Sheet;

#[test]
fn test_complex_dependencies() {
    let mut sheet = Sheet::new(10, 10).unwrap();
    
    // Set up a chain of dependencies
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "A2=10", false);
    evaluate_assignment(&mut sheet, "B1=A1", false);
    evaluate_arithmetic(&mut sheet, "B2=B1+A2", false);
    evaluate_function(&mut sheet, "C1=SUM(A1:B2)", false);
    
    // Check the results
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 5);    // A1
    assert_eq!(sheet.get_cell(1, 0).unwrap().value, 10);   // A2
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 5);    // B1
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 15);   // B2
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 35);   // C1 = sum of all
    
    // Now update A1 and verify propagation
    evaluate_assignment(&mut sheet, "A1=20", false);
    
    // B1 should update to A1's new value
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 20);
    
    // B2 should update based on B1's new value
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 30);
    
    // C1 should update to the new sum
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 80);
}

#[test]
fn test_circular_reference_detection() {
    let mut sheet = Sheet::new(10, 10).unwrap();
    
    // Create a simple circular reference: A1 = B1, then B1 = A1
    evaluate_assignment(&mut sheet, "A1=B1", false);
    let result = evaluate_assignment(&mut sheet, "B1=A1", false);
    
    // The second assignment should fail
    assert!(!result);
    
    // Test a more complex circular reference
    let mut sheet = Sheet::new(10, 10).unwrap();
    evaluate_assignment(&mut sheet, "A1=B1", false);
    evaluate_assignment(&mut sheet, "B1=C1", false);
    let result = evaluate_assignment(&mut sheet, "C1=A1", false);
    
    // Should detect the cycle
    assert!(!result);
    
    // Test with function
    let mut sheet = Sheet::new(10, 10).unwrap();
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_function(&mut sheet, "B1=SUM(A1:C1)", false);
    let result = evaluate_assignment(&mut sheet, "C1=B1", false);
    
    assert!(result);
}

#[test]
fn test_formula_evaluation_order() {
    let mut sheet = Sheet::new(10, 10).unwrap();
    
    // Set up a chain where evaluation order matters
    evaluate_assignment(&mut sheet, "C1=10", false);
    evaluate_assignment(&mut sheet, "B1=C1", false);
    evaluate_assignment(&mut sheet, "A1=B1", false);
    
    // The values should propagate in reverse order
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 10);   // C1
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 10);   // B1
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 10);   // A1
    
    // Update the root value
    evaluate_assignment(&mut sheet, "C1=20", false);
    
    // Check that changes propagated correctly
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 20);   // C1
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 20);   // B1
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 20);   // A1
}