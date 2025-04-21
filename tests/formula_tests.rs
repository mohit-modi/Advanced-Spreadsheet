use spreadsheet_backend::formula::{
    evaluate_assignment, evaluate_arithmetic, evaluate_function,
    min_range, max_range, sum_range, avg_range
    // Removed 'stdev_range' as it's unused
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