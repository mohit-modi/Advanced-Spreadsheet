use spreadsheet_backend::formula::{evaluate_arithmetic, evaluate_assignment, evaluate_function};
use spreadsheet_backend::sheet::Sheet;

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