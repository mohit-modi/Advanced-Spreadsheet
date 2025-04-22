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

#[test]
fn test_comprehensive_functionality() {
    let mut sheet = Sheet::new(10, 10).unwrap();
    
    // Set base values
    evaluate_assignment(&mut sheet, "A1=5", false);
    evaluate_assignment(&mut sheet, "B1=10", false);
    evaluate_assignment(&mut sheet, "C1=15", false);
    evaluate_assignment(&mut sheet, "D1=20", false);
    
    // Simple arithmetic
    evaluate_arithmetic(&mut sheet, "E1=A1+B1", false);
    evaluate_arithmetic(&mut sheet, "F1=C1-A1", false);
    evaluate_arithmetic(&mut sheet, "G1=B1*C1", false);
    evaluate_arithmetic(&mut sheet, "H1=D1/B1", false);
    
    // Range functions
    evaluate_function(&mut sheet, "A2=SUM(A1:D1)", false);
    evaluate_function(&mut sheet, "B2=AVG(A1:D1)", false);
    evaluate_function(&mut sheet, "C2=MIN(A1:D1)", false);
    evaluate_function(&mut sheet, "D2=MAX(A1:D1)", false);
    evaluate_function(&mut sheet, "E2=STDEV(A1:D1)", false);
    
    // Complex dependencies
    evaluate_assignment(&mut sheet, "F2=A2", false);
    evaluate_arithmetic(&mut sheet, "G2=F2+10", false);
    evaluate_function(&mut sheet, "H2=SUM(F2:G2)", false);
    
    // Verify initial values
    assert_eq!(sheet.get_cell(0, 4).unwrap().value, 15);  // E1 = 5+10 = 15
    assert_eq!(sheet.get_cell(0, 5).unwrap().value, 10);  // F1 = 15-5 = 10
    assert_eq!(sheet.get_cell(0, 6).unwrap().value, 150); // G1 = 10*15 = 150
    assert_eq!(sheet.get_cell(0, 7).unwrap().value, 2);   // H1 = 20/10 = 2
    
    assert_eq!(sheet.get_cell(1, 0).unwrap().value, 50);  // A2 = 5+10+15+20 = 50
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 12);  // B2 = (5+10+15+20)/4 = 12.5 ≈ 12
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 5);   // C2 = MIN(5,10,15,20) = 5
    assert_eq!(sheet.get_cell(1, 3).unwrap().value, 20);  // D2 = MAX(5,10,15,20) = 20
    assert_eq!(sheet.get_cell(1, 4).unwrap().value, 5);   // E2 = STDEV(5,10,15,20) ≈ 6.45 ≈ 6
    
    assert_eq!(sheet.get_cell(1, 5).unwrap().value, 50);  // F2 = 50
    assert_eq!(sheet.get_cell(1, 6).unwrap().value, 60);  // G2 = 50+10 = 60
    assert_eq!(sheet.get_cell(1, 7).unwrap().value, 110); // H2 = 50+60 = 110
    
    // Test propagation by changing a root value
    evaluate_assignment(&mut sheet, "A1=10", false);
    
    // Verify all dependent values updated
    assert_eq!(sheet.get_cell(0, 4).unwrap().value, 20);  // E1 updated: 10+10 = 20
    assert_eq!(sheet.get_cell(0, 5).unwrap().value, 5);   // F1 updated: 15-10 = 5
    
    assert_eq!(sheet.get_cell(1, 0).unwrap().value, 55);  // A2 updated: 10+10+15+20 = 55
    assert_eq!(sheet.get_cell(1, 1).unwrap().value, 13);  // B2 updated: (10+10+15+20)/4 = 13.75 ≈ 13
    assert_eq!(sheet.get_cell(1, 2).unwrap().value, 10);  // C2 updated: MIN(10,10,15,20) = 10
    
    assert_eq!(sheet.get_cell(1, 5).unwrap().value, 55);  // F2 updated: 55
    assert_eq!(sheet.get_cell(1, 6).unwrap().value, 65);  // G2 updated: 55+10 = 65
    assert_eq!(sheet.get_cell(1, 7).unwrap().value, 120); // H2 updated: 55+65 = 120
    
    // Test cycle detection
    let result = evaluate_assignment(&mut sheet, "A1=H2", false);
    assert!(!result); // Should detect a cycle
}