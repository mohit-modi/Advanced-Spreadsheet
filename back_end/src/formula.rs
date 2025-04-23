use std::thread::sleep;
use std::time::Duration;
use std::cmp::{min, max};

use crate::sheet::Sheet;
use crate::utils::{create_stack, push, pop, is_stack_empty};
use crate::cycle_check::{extract_parents, is_valid_formula, bfs_restore, extract_range};
use crate::cell::{make_child, delete_child, CellValue, ValidationRule};

// DFS topological sort to find evaluation order
pub fn dfs_toposort(sheet: &mut Sheet, stack: &mut crate::utils::Stack, row: usize, col: usize) {
    // Get the current cell's visit status
    let is_visited = if let Some(cell) = sheet.get_cell(row, col) {
        cell.is_visited == 1
    } else {
        return;
    };
    
    if is_visited {
        return;
    }
    
    // Get child list
    let children = if let Some(cell) = sheet.get_cell(row, col) {
        cell.child_list.clone()
    } else {
        return;
    };
    
    // Mark as visited
    if let Some(cell) = sheet.get_cell_mut(row, col) {
        cell.is_visited = 1;
    }
    
    // Visit all children first
    for (child_row, child_col) in children {
        dfs_toposort(sheet, stack, child_row, child_col);
    }
    
    // Add to stack
    push(stack, (row, col));
}

// Update dependent cells when a cell's value changes
pub fn update_cell_children(sheet: &mut Sheet, r: usize, c: usize) {
    // Check if cell has children
    let has_children = if let Some(cell) = sheet.get_cell(r, c) {
        !cell.child_list.is_empty()
    } else {
        return;
    };
    
    if !has_children {
        return;
    }
    
    // Create stack for topological sort
    let mut stack = create_stack();
    dfs_toposort(sheet, &mut stack, r, c);
    
    // Pop the first cell (current cell) as it's already evaluated
    pop(&mut stack);
    
    // Reevaluate cells in topological order
    while !is_stack_empty(&stack) {
        if let Some((cell_row, cell_col)) = pop(&mut stack) {
            reevaluate_cell(sheet, cell_row, cell_col);
        }
    }
    
    // Reset visited flags
    bfs_restore(sheet, r, c);
}

// Reevaluate a cell based on its formula
pub fn reevaluate_cell(sheet: &mut Sheet, row: usize, col: usize) {
    // Get formula information
    let formula;
    let formula_type;
    let has_formula;
    
    // First scope: read the formula data
    {
        let cell = match sheet.get_cell(row, col) {
            Some(c) => c,
            None => return,
        };
        
        formula = cell.formula.clone();
        formula_type = cell.formula_type;
        has_formula = cell.has_formula;
    }
    
    // Now evaluate without holding the borrow
    if has_formula {
        if let Some(formula_str) = formula {
            match formula_type {
                0 => evaluate_assignment(sheet, &formula_str, true),
                1 => evaluate_arithmetic(sheet, &formula_str, true),
                2 => evaluate_function(sheet, &formula_str, true),
                3 => evaluate_string_assignment(sheet, &formula_str, true), // Add string type
                _ => false,
            };
        }
    }
}

// Evaluate simple assignments like "A1=123" or "A1=B2"
pub fn evaluate_assignment(sheet: &mut Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
    // Split at equals sign
    let parts: Vec<&str> = cell_ref.split('=').collect();
    if parts.len() != 2 {
        return false;
    }
    
    let target_cell = parts[0].trim();
    let expr = parts[1].trim();
    
    // Get target cell coordinates
    let (row, col) = match Sheet::parse_cell_ref(target_cell) {
        Some((r, c)) => (r, c),
        None => return false,
    };
    
    // Handle formula validation and cleanup
    if !is_recalculate {
        if !is_valid_formula(sheet, row, col, expr, 0) {
            return false;
        }
        
        // Clean up previous formula if exists
        cleanup_old_formula(sheet, row, col);
    }
    
    // Process the expression
    if expr.starts_with(|c: char| c.is_ascii_alphabetic()) {
        // Cell reference assignment (A1=B1)
        let (source_row, source_col) = match Sheet::parse_cell_ref(expr) {
            Some(pos) => pos,
            None => return false,
        };
        
        let source_value;
        let source_valid;
        let source_invalid;
        
        // Get source cell information
        if let Some(source_cell) = sheet.get_cell(source_row, source_col) {
            source_value = source_cell.value.clone();
            source_valid = source_cell.is_valid_value;
            source_invalid = source_cell.is_invalid_due_to_validation;
        } else {
            return false;
        }
        
        if !is_recalculate {
            // Set up dependency
            make_child(sheet, source_row, source_col, row, col);
            
            // Update formula info
            if let Some(target) = sheet.get_cell_mut(row, col) {
                target.has_formula = true;
                target.formula = Some(cell_ref.to_string());
                target.formula_type = 0;
            }
        }
        
        // Check validation before setting value
        let validate_ok = if let Some(target) = sheet.get_cell(row, col) {
            target.validate_value(&source_value)
        } else {
            false
        };
        
        // Copy value
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.value = source_value;
            target.is_valid_value = source_valid;
            target.is_invalid_due_to_validation = source_invalid || !validate_ok;
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    } else {
        // Constant assignment (A1=123 or A1=12.5)
        // Check if it's a float
        if expr.contains('.') {
            // Parse as float
            if let Ok(value) = expr.parse::<f64>() {
                let new_value = CellValue::Float(value);
                
                // Check validation
                let validate_ok = if let Some(target) = sheet.get_cell(row, col) {
                    target.validate_value(&new_value)
                } else {
                    false
                };
                
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.has_formula = false;
                    }
                }
                
                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.value = new_value;
                    target.is_valid_value = true;
                    target.is_invalid_due_to_validation = !validate_ok;
                }
                
                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
            }
        } else {
            // Parse as integer
            if let Ok(value) = expr.parse::<i32>() {
                let new_value = CellValue::Integer(value);
                
                // Check validation
                let validate_ok = if let Some(target) = sheet.get_cell(row, col) {
                    target.validate_value(&new_value)
                } else {
                    false
                };
                
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.has_formula = false;
                    }
                }
                
                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.value = new_value;
                    target.is_valid_value = true;
                    target.is_invalid_due_to_validation = !validate_ok;
                }
                
                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
            }
        }
    }
    
    true
}

// Add a new function to evaluate string assignments
pub fn evaluate_string_assignment(sheet: &mut Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
    // Split at equals sign
    let parts: Vec<&str> = cell_ref.split('=').collect();
    if parts.len() != 2 {
        return false;
    }
    
    let target_cell = parts[0].trim();
    let expr = parts[1].trim();
    
    // Get target cell coordinates
    let (row, col) = match Sheet::parse_cell_ref(target_cell) {
        Some((r, c)) => (r, c),
        None => return false,
    };
    
    // Handle formula validation and cleanup
    if !is_recalculate {
        if !is_valid_formula(sheet, row, col, expr, 3) { // Use formula type 3 for strings
            return false;
        }
        
        // Clean up previous formula if exists
        cleanup_old_formula(sheet, row, col);
    }
    
    // Extract string content from quotes
    let string_value = if expr.starts_with('"') && expr.ends_with('"') || 
                         expr.starts_with('\'') && expr.ends_with('\'') {
        expr[1..expr.len()-1].to_string()
    } else {
        // Not a valid string literal
        return false;
    };
    
    // Store the string value and check validation rules
    if let Some(target) = sheet.get_cell_mut(row, col) {
        // Create the string value
        let new_value = CellValue::String(string_value);
        
        // Check if the value passes validation
        let is_valid = target.validate_value(&new_value);
        
        // Update cell metadata
        if !is_recalculate {
            target.has_formula = true;
            target.formula = Some(cell_ref.to_string());
            target.formula_type = 3; // New formula type for strings
        }
        
        // Set the value
        target.value = new_value;
        target.is_valid_value = true;
        target.is_invalid_due_to_validation = !is_valid;
    }
    
    if !is_recalculate {
        update_cell_children(sheet, row, col);
    }
    
    true
}

// Add string concatenation function for future use
pub fn concat_strings(a: &str, b: &str) -> String {
    format!("{}{}", a, b)
}

// Evaluate arithmetic operations like "A1=B1+C1"
pub fn evaluate_arithmetic(sheet: &mut Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
    // Split at equals sign
    let parts: Vec<&str> = cell_ref.split('=').collect();
    if parts.len() != 2 {
        return false;
    }
    
    let target_cell = parts[0].trim();
    let expr = parts[1].trim();
    
    // Get target cell coordinates
    let (row, col) = match Sheet::parse_cell_ref(target_cell) {
        Some((r, c)) => (r, c),
        None => return false,
    };
    
    // Validate formula and clean up old dependencies if not recalculating
    if !is_recalculate {
        if !is_valid_formula(sheet, row, col, expr, 1) {
            return false;
        }
        
        // Clean up old formula data
        cleanup_old_formula(sheet, row, col);
    }

    // Parse first operand
    let mut chars = expr.chars().peekable();
    let mut first_term = String::new();
    
    // Handle sign of first term
    let mut first_sign = 1.0;
    if let Some(c) = chars.peek() {
        if *c == '+' {
            chars.next();
        } else if *c == '-' {
            first_sign = -1.0;
            chars.next();
        }
    }

    // Extract first term
    while let Some(c) = chars.peek() {
        if !(*c == '+' || *c == '-' || *c == '*' || *c == '/' || c.is_whitespace()) {
            first_term.push(*c);
            chars.next();
        } else {
            break;
        }
    }

    // Skip whitespace to get operator
    while let Some(c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }

    // Get operator
    let op = match chars.next() {
        Some(c) => c,
        None => return false,
    };

    // Skip whitespace after operator
    while let Some(c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }

    // Parse second operand
    let mut second_term = String::new();
    
    // Handle sign of second term
    let mut second_sign = 1.0;
    if let Some(c) = chars.peek() {
        if *c == '+' {
            chars.next();
        } else if *c == '-' {
            second_sign = -1.0;
            chars.next();
        }
    }

    // Extract second term
    while let Some(c) = chars.next() {
        if !(c == '+' || c == '-' || c == '*' || c == '/' || c.is_whitespace()) {
            second_term.push(c);
        }
    }

    // Calculate first value
    let mut first_value = 0.0;
    let mut first_valid = true;
    let mut first_invalid = false;
    let mut first_is_float = false;
    let mut first_check_cell = false;
    
    if first_term.chars().next().unwrap_or(' ').is_alphabetic() {
        first_check_cell = true;
        let (r1, c1) = match Sheet::parse_cell_ref(&first_term) {
            Some(pos) => pos,
            None => return false,
        };
        
        if !is_recalculate {
            make_child(sheet, r1, c1, row, col);
        }
        
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(i) => first_value = first_sign * (*i as f64),
                    CellValue::Float(f) => {
                        first_value = first_sign * *f;
                        first_is_float = true;
                    },
                    CellValue::String(_) => {
                        // String in arithmetic operation causes error
                        first_valid = false;
                    }
                }
            } else {
                first_valid = false;
            }
            first_invalid = cell.is_invalid_due_to_validation;
        }
    } else {
        // Check if first term is a float
        if first_term.contains('.') {
            first_is_float = true;
            first_value = first_sign * first_term.parse::<f64>().unwrap_or(0.0);
        } else {
            first_value = first_sign * first_term.parse::<i32>().unwrap_or(0) as f64;
        }
    }

    // Calculate second value
    let mut second_value = 0.0;
    let mut second_valid = true;
    let mut second_invalid = false;
    let mut second_is_float = false;
    let mut second_check_cell = false;
    
    if second_term.chars().next().unwrap_or(' ').is_alphabetic() {
        second_check_cell = true;
        let (r2, c2) = match Sheet::parse_cell_ref(&second_term) {
            Some(pos) => pos,
            None => return false,
        };
        
        if !is_recalculate {
            make_child(sheet, r2, c2, row, col);
        }
        
        if let Some(cell) = sheet.get_cell(r2, c2) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(i) => second_value = second_sign * (*i as f64),
                    CellValue::Float(f) => {
                        second_value = second_sign * *f;
                        second_is_float = true;
                    },
                    CellValue::String(_) => {
                        // String in arithmetic operation causes error
                        second_valid = false;
                    }
                }
            } else {
                second_valid = false;
            }
            second_invalid = cell.is_invalid_due_to_validation;
        }
    } else {
        // Check if second term is a float
        if second_term.contains('.') {
            second_is_float = true;
            second_value = second_sign * second_term.parse::<f64>().unwrap_or(0.0);
        } else {
            second_value = second_sign * second_term.parse::<i32>().unwrap_or(0) as f64;
        }
    }

    // Store formula information if not recalculating
    if !is_recalculate {
        if let Some(target) = sheet.get_cell_mut(row, col) {
            if !first_check_cell && !second_check_cell {
                target.has_formula = false;
            } else {
                target.has_formula = true;
                target.formula = Some(cell_ref.to_string());
                target.formula_type = 1;
            }
        }
    }

    // Determine if division is involved (always returns float)
    let is_division = op == '/';
    
    // Determine if result should be float or int
    let result_is_float = first_is_float || second_is_float || is_division;


    // Perform calculation if both operands are valid
    if first_valid && second_valid {
        let result = match op {
            '+' => first_value + second_value,
            '-' => first_value - second_value,
            '*' => first_value * second_value,
            '/' => {
                if second_value == 0.0 {
                    // Set invalid flag
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.is_valid_value = false;
                    }
                    
                    if !is_recalculate {
                        update_cell_children(sheet, row, col);
                    }
                    return true;
                }
                first_value / second_value
            },
            _ => return false,
        };

        // Store the result according to its determined type
        if let Some(target) = sheet.get_cell(row, col) {
            // Create new value
            let new_value = if result_is_float {
                CellValue::Float(result)
            } else {
                CellValue::Integer(result as i32)
            };
            
            // Check validation
            let validate_ok = target.validate_value(&new_value);
            
            // Apply value and validation status
            if let Some(target) = sheet.get_cell_mut(row, col) {
                target.value = new_value;
                target.is_valid_value = true;
                target.is_invalid_due_to_validation = !validate_ok || first_invalid || second_invalid;
            }
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    } else {
        // Set invalid flag
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.is_invalid_due_to_validation = first_invalid || second_invalid;
            target.is_valid_value = false;
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    }
    
    true
}

// Evaluate functions like SUM, MIN, MAX, etc.
pub fn evaluate_function(sheet: &mut Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
    // Split at equals sign
    let parts: Vec<&str> = cell_ref.split('=').collect();
    if parts.len() != 2 {
        return false;
    }
    
    let target_cell = parts[0].trim();
    let expr = parts[1].trim();
    
    // Get target cell coordinates
    let (row, col) = match Sheet::parse_cell_ref(target_cell) {
        Some((r, c)) => (r, c),
        None => return false,
    };
    
    // Formula validation and cleanup if not recalculating
    if !is_recalculate {
        if !is_valid_formula(sheet, row, col, expr, 2) {
            return false;
        }
        
        cleanup_old_formula(sheet, row, col);
    }

    // Store formula if not recalculating
    if !is_recalculate {
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.has_formula = true;
            target.formula = Some(cell_ref.to_string());
            target.formula_type = 2;
        }
    }
    
    // Look for named ranges in function arguments
    if let Some(open_paren) = expr.find('(') {
        if let Some(close_paren) = expr.rfind(')') {
            let func_name = &expr[..open_paren];
            let arg = &expr[open_paren+1..close_paren].trim();
            
            // Check if the argument is a named range
            if !arg.contains(':') && sheet.has_named_range(arg) {
                if let Some(range) = sheet.get_named_range(arg) {
                    // Convert from indices to cell references for extracting
                    let r1 = range.r1 as i32;
                    let c1 = range.c1 as i32;
                    let r2 = range.r2 as i32;
                    let c2 = range.c2 as i32;
                    
                    // Process according to function type
                    if func_name == "MIN" {
                        return min_range(sheet, row, col, r1, c1, r2, c2, is_recalculate);
                    } else if func_name == "MAX" {
                        return max_range(sheet, row, col, r1, c1, r2, c2, is_recalculate);
                    } else if func_name == "SUM" {
                        return sum_range(sheet, row, col, r1, c1, r2, c2, is_recalculate);
                    } else if func_name == "AVG" {
                        return avg_range(sheet, row, col, r1, c1, r2, c2, is_recalculate);
                    } else if func_name == "STDEV" {
                        return stdev_range(sheet, row, col, r1, c1, r2, c2, is_recalculate);
                    } else if func_name == "SIN" {
                        return sin_function(sheet, row, col, arg, is_recalculate);
                    } else if func_name == "COS" {
                        return cos_function(sheet, row, col, arg, is_recalculate);
                    } else if func_name == "TAN" {
                        return tan_function(sheet, row, col, arg, is_recalculate);
                    } else if func_name == "ASIN" {
                        return asin_function(sheet, row, col, arg, is_recalculate);
                    } else if func_name == "ACOS" {
                        return acos_function(sheet, row, col, arg, is_recalculate);
                    } else if func_name == "ATAN" {
                        return atan_function(sheet, row, col, arg, is_recalculate);
                    }
                }
            }
        }
    }
    
    // Parse the function type
    let mut r1: i32 = 0;
    let mut c1: i32 = 0;
    let mut r2: i32 = 0;
    let mut c2: i32 = 0;
    
    
    // Process each function type
    if expr.starts_with("MIN(") {
        extract_range(&expr[4..], &mut r1, &mut c1, &mut r2, &mut c2);
        min_range(sheet, row, col, r1, c1, r2, c2, is_recalculate)
    } else if expr.starts_with("MAX(") {
        extract_range(&expr[4..], &mut r1, &mut c1, &mut r2, &mut c2);
        max_range(sheet, row, col, r1, c1, r2, c2, is_recalculate)
    } else if expr.starts_with("SUM(") {
        extract_range(&expr[4..], &mut r1, &mut c1, &mut r2, &mut c2);
        sum_range(sheet, row, col, r1, c1, r2, c2, is_recalculate)
    } else if expr.starts_with("AVG(") {
        extract_range(&expr[4..], &mut r1, &mut c1, &mut r2, &mut c2);
        avg_range(sheet, row, col, r1, c1, r2, c2, is_recalculate)
    } else if expr.starts_with("STDEV(") {
        extract_range(&expr[6..], &mut r1, &mut c1, &mut r2, &mut c2);
        stdev_range(sheet, row, col, r1, c1, r2, c2, is_recalculate)
    } else if expr.starts_with("SLEEP(") {
        // Extract the argument (either cell reference or direct value)
        let arg = if let Some(close_pos) = expr.rfind(')') {
            expr[6..close_pos].trim()
        } else {
            return false;  // Invalid syntax
        };
        
        let mut sleep_time: u64 = 0;
        let mut cell_value: Option<CellValue> = None;
        
        // Check if the argument is a cell reference
        if arg.chars().next().unwrap_or(' ').is_ascii_alphabetic() {
            // It's a cell reference
            if let Some((r_ref, c_ref)) = Sheet::parse_cell_ref(arg) {
                if let Some(cell) = sheet.get_cell(r_ref, c_ref) {
                    if cell.is_valid_value {
                        // Extract the value from the referenced cell
                        match &cell.value {
                            CellValue::Integer(i) => {
                                sleep_time = *i as u64;
                                cell_value = Some(cell.value.clone());
                            },
                            CellValue::Float(f) => {
                                sleep_time = *f as u64;
                                cell_value = Some(cell.value.clone());
                            },
                            CellValue::String(_) => {
                                // String in numeric context should make the result invalid
                                cell_value = None;
                            } 

                        }
                    }
                }
                
                if !is_recalculate {
                    make_child(sheet, r_ref, c_ref, row, col);
                }
            } else {
                return false;  // Invalid cell reference
            }
        } else {
            // It's a direct millisecond value
            if let Ok(val) = arg.parse::<u64>() {
                sleep_time = val;
                cell_value = Some(CellValue::Integer(val as i32));
            } else {
                return false;  // Invalid number
            }
        }
        
        // Sleep for the specified time in milliseconds (or seconds if that's your intent)
        sleep(Duration::from_millis(sleep_time * 1000)); // Convert to milliseconds
        
        // Set target cell to the same value as the referenced cell
        if let Some(target) = sheet.get_cell(row, col) {
            if let Some(val) = cell_value {
                // Check validation
                let validate_ok = target.validate_value(&val);
                
                // Apply value and validation status
                if let Some(target_mut) = sheet.get_cell_mut(row, col) {
                    target_mut.value = val;
                    target_mut.is_valid_value = true;
                    target_mut.is_invalid_due_to_validation = !validate_ok;
                }
            } else {
                if let Some(target_mut) = sheet.get_cell_mut(row, col) { 
                    target_mut.is_valid_value = false;
                }
            }
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
        true
    } 
    // Add new trigonometric functions
    else if expr.starts_with("SIN(") {
        if let Some(arg) = extract_trig_arg(&expr) {
            sin_function(sheet, row, col, arg, is_recalculate)
        } else {
            false
        }
    } else if expr.starts_with("COS(") {
        if let Some(arg) = extract_trig_arg(&expr) {
            cos_function(sheet, row, col, arg, is_recalculate)
        } else {
            false
        }
    } else if expr.starts_with("TAN(") {
        if let Some(arg) = extract_trig_arg(&expr) {
            tan_function(sheet, row, col, arg, is_recalculate)
        } else {
            false
        }
    } else if expr.starts_with("ASIN(") {
        if let Some(arg) = extract_trig_arg(&expr) {
            asin_function(sheet, row, col, arg, is_recalculate)
        } else {
            false
        }
    } else if expr.starts_with("ACOS(") {
        if let Some(arg) = extract_trig_arg(&expr) {
            acos_function(sheet, row, col, arg, is_recalculate)
        } else {
            false
        }
    } else if expr.starts_with("ATAN(") {
        if let Some(arg) = extract_trig_arg(&expr) {
            atan_function(sheet, row, col, arg, is_recalculate)
        } else {
            false
        }
    } else {
        false
    }
}

// MIN function over a range
pub fn min_range(sheet: &mut Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut parent_cells = Vec::new();

    // First pass: collect ALL cells in the range (no early breaks)
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(_parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    parent_cells.push((i, j));
                }
            }
        }
    }

    // Second pass: calculate minimum and check validity
    let mut min_val = f64::MAX;
    let mut all_valid = true;
    let mut any_invalid = false;
    let has_float = false;
    let mut found_valid = false;
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match &parent.value {
                        CellValue::Integer(val) => min_val = min_val.min(*val as f64),
                        CellValue::Float(f) => min_val = min_val.min(*f),
                        CellValue::String(_) => {
                            // String in numeric context should make the result invalid
                            all_valid = false;
                            break;
                        }
                    }
                    found_valid = true;
                } else {
                    all_valid = false;
                    break;
                }
                any_invalid = any_invalid || parent.is_invalid_due_to_validation;
            }
        }
        if !all_valid {
            break;
        }
    }

    // Set up parent-child relationships for ALL cells
    if !is_recalculate {
        for (i, j) in parent_cells {
            make_child(sheet, i, j, r, c);
        }
    }

    // Update target cell
    if let Some(target) = sheet.get_cell(r, c) {
        if all_valid && found_valid {
            // Create new value
            let new_value = if has_float {
                CellValue::Float(min_val)
            } else {
                CellValue::Integer(min_val as i32)
            };
            
            // Check validation
            let validate_ok = target.validate_value(&new_value);
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = any_invalid || !validate_ok;
            }
        } else {
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_invalid_due_to_validation = any_invalid;
                target_mut.is_valid_value = false;
            }
        }
    }

    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }

    true
}

// MAX function over a range
pub fn max_range(sheet: &mut Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut parent_cells = Vec::new();

    // First pass: collect ALL cells in the range (no early breaks)
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(_parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    parent_cells.push((i, j));
                }
            }
        }
    }

    // Second pass: calculate maximum and check validity
    let mut max_val = f64::MIN;
    let mut all_valid = true;
    let mut any_invalid = false;
    let mut has_float = false;
    let mut found_valid = false;

    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match &parent.value {
                        CellValue::Integer(val) => max_val = max_val.max(*val as f64),
                        CellValue::Float(val) => {
                            has_float = true;
                            max_val = max_val.max(*val);
                        },
                        CellValue::String(_) => {
                            // String in range causes error
                            all_valid = false;
                            break;
                        }
                    }
                    found_valid = true;
                } else {
                    all_valid = false;
                    break;
                }
                any_invalid = any_invalid || parent.is_invalid_due_to_validation;
            }
        }
        if !all_valid {
            break;
        }
    }

    // Set up parent-child relationships for ALL cells
    if !is_recalculate {
        for (i, j) in parent_cells {
            make_child(sheet, i, j, r, c);
        }
    }

    if let Some(target) = sheet.get_cell(r, c) {
        if all_valid && found_valid {
            // Create new value
            let new_value = if has_float {
                CellValue::Float(max_val)
            } else {
                CellValue::Integer(max_val as i32)
            };
            
            // Check validation
            let validate_ok = target.validate_value(&new_value);
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = any_invalid || !validate_ok;
            }
        } else {
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_invalid_due_to_validation = any_invalid;
                target_mut.is_valid_value = false;
            }
        }
    }

    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }

    true
}

// SUM function over a range
pub fn sum_range(sheet: &mut Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut parent_cells = Vec::new();

    // First pass: collect ALL cells in the range (no early breaks)
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(_parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    parent_cells.push((i, j));
                }
            }
        }
    }
    
    // Second pass: calculate sum and check validity
    let mut sum = 0.0;
    let mut all_valid = true;
    let mut any_invalid = false;
    let mut has_float = false;
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match &parent.value {
                        CellValue::Integer(val) => sum += *val as f64,
                        CellValue::Float(val) => {
                            has_float = true;
                            sum += *val;
                        },
                        CellValue::String(_) => {
                            // String in range causes error
                            all_valid = false;
                            break;
                        }
                    }
                } else {
                    all_valid = false;
                    break;
                }
                any_invalid = any_invalid || parent.is_invalid_due_to_validation;
            }
        }
        if !all_valid {
            break;
        }
    }
    
    // Set up parent-child relationships for ALL cells
    if !is_recalculate {
        for (i, j) in parent_cells {
            make_child(sheet, i, j, r, c);
        }
    }
    
    if let Some(target) = sheet.get_cell(r, c) {
        if all_valid {
            // Create new value
            let new_value = if has_float {
                CellValue::Float(sum)
            } else {
                CellValue::Integer(sum as i32)
            };
            
            // Check validation
            let validate_ok = target.validate_value(&new_value);
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = any_invalid || !validate_ok;
            }
        } else {
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_invalid_due_to_validation = any_invalid;
                target_mut.is_valid_value = false;
            }
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// AVG function over a range
pub fn avg_range(sheet: &mut Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut parent_cells = Vec::new();

    // First pass: collect ALL cells in the range (no early breaks)
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(_parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    parent_cells.push((i, j));
                }
            }
        }
    }

    // Second pass: calculate sum and check validity
    let mut sum = 0.0;
    let mut count = 0;
    let mut all_valid = true;
    let mut any_invalid = false;

    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match &parent.value {
                        CellValue::Integer(val) => sum += *val as f64,
                        CellValue::Float(val) => sum += *val,
                        CellValue::String(_) => {
                            // String in range causes error
                            all_valid = false;
                            break;
                        }
                    }
                    count += 1;
                } else {
                    all_valid = false;
                    break;
                }
                any_invalid = any_invalid || parent.is_invalid_due_to_validation;
            }
        }
        if !all_valid {
            break;
        }
    }

    // Set up parent-child relationships for ALL cells
    if !is_recalculate {
        for (i, j) in parent_cells {
            make_child(sheet, i, j, r, c);
        }
    }

    if let Some(target) = sheet.get_cell(r, c) {
        if all_valid && count > 0 {
            let avg = sum / count as f64;
            let new_value = CellValue::Float(avg);
            
            // Check validation
            let validate_ok = target.validate_value(&new_value);
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = any_invalid || !validate_ok;            }
        } else {
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_invalid_due_to_validation = any_invalid;
                target_mut.is_valid_value = false;
            }
        }
    }

    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }

    true
}

// STDEV function over a range
pub fn stdev_range(sheet: &mut Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut parent_cells = Vec::new();

    // First pass: collect ALL cells in the range (no early breaks)
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(_parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    parent_cells.push((i, j));
                }
            }
        }
    }

    // Second pass: collect valid values for calculation
    let mut values = Vec::new();
    let mut all_valid = true;
    let mut any_invalid = false;
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match &parent.value {
                        CellValue::Integer(val) => values.push(*val as f64),
                        CellValue::Float(val) => values.push(*val),
                        CellValue::String(_) => {
                            // String in range causes error
                            all_valid = false;
                            break;
                        },
                    }
                } else {
                    all_valid = false;
                    break;
                }
                any_invalid = any_invalid || parent.is_invalid_due_to_validation;
            }
        }
        if !all_valid {
            break;
        }
    }

    // Set up parent-child relationships for ALL cells
    if !is_recalculate {
        for (i, j) in parent_cells {
            make_child(sheet, i, j, r, c);
        }
    }

    if let Some(target) = sheet.get_cell(r, c) {
        if all_valid && values.len() >= 1 {
            // Calculate mean
            let sum: f64 = values.iter().sum();
            let mean = sum / values.len() as f64;
            
            // Calculate sum of squared differences
            let mut sum_squared_diff: f64 = 0.00;
            for value in &values {
                sum_squared_diff += (value - mean)*(value - mean);
            }
            // Calculate variance (sample)
            let variance = sum_squared_diff / (values.len() as f64);
            
            // Calculate standard deviation (sample)
            let stdev = (variance as f64).sqrt() as f64;
            
            let new_value = CellValue::Float(stdev);
            
            // Check validation
            let validate_ok = target.validate_value(&new_value);
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = any_invalid || !validate_ok;
            }
        } else {
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_invalid_due_to_validation = any_invalid;
                target_mut.is_valid_value = false;
            }
        }
    }

    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }

    true
}

// SIN function implementation
pub fn sin_function(sheet: &mut Sheet, r: usize, c: usize, arg_cell: &str, is_recalculate: bool) -> bool {
    let mut value = 0.0;
    let mut is_valid = true;
    let mut parent_invalid = false;
    
    // Parse the argument cell
    if let Some((r1, c1)) = Sheet::parse_cell_ref(arg_cell) {
        // Set up parent-child relationship
        if !is_recalculate {
            make_child(sheet, r1, c1, r, c);
        }
        
        // Get the value from the argument cell
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(v) => value = *v as f64,
                    CellValue::Float(v) => value = *v,
                    CellValue::String(_) => {
                        // String input to trig function causes error
                        is_valid = false;
                    }
                }
            } else {
                is_valid = false;
            }
            parent_invalid = cell.is_invalid_due_to_validation;
        } else {
            is_valid = false;
        }
    } else {
        // Try parsing as a direct number
        if let Ok(v) = arg_cell.parse::<f64>() {
            value = v;
        } else {
            is_valid = false;
        }
    }

    // Calculate sin and set the result
    if is_valid {
        let result = value.sin();
        let new_value = CellValue::Float(result);
        
        // Check validation
        let validate_ok = if let Some(target) = sheet.get_cell(r, c) {
            target.validate_value(&new_value)
        } else {
            false
        };
        
        // Apply value and validation status
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.value = new_value;
            target_mut.is_valid_value = true;
            target_mut.is_invalid_due_to_validation = parent_invalid || !validate_ok;
        }
    } else {
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.is_invalid_due_to_validation = parent_invalid;
            target_mut.is_valid_value = false;
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// COS function implementation
pub fn cos_function(sheet: &mut Sheet, r: usize, c: usize, arg_cell: &str, is_recalculate: bool) -> bool {
    let mut value = 0.0;
    let mut is_valid = true;
    let mut parent_invalid = false;
    
    // Parse the argument cell
    if let Some((r1, c1)) = Sheet::parse_cell_ref(arg_cell) {
        // Set up parent-child relationship
        if !is_recalculate {
            make_child(sheet, r1, c1, r, c);
        }
        
        // Get the value from the argument cell
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(v) => value = *v as f64,
                    CellValue::Float(v) => value = *v,
                    CellValue::String(_) => {
                        // String input to trig function causes error
                        is_valid = false;
                    }
                }
            } else {
                is_valid = false;
            }
            parent_invalid = cell.is_invalid_due_to_validation;
        } else {
            is_valid = false;
        }
    } else {
        // Try parsing as a direct number
        if let Ok(v) = arg_cell.parse::<f64>() {
            value = v;
        } else {
            is_valid = false;
        }
    }

    // Calculate cos and set the result
    if is_valid {
        let result = value.cos();
        let new_value = CellValue::Float(result);
        
        // Check validation
        let validate_ok = if let Some(target) = sheet.get_cell(r, c) {
            target.validate_value(&new_value)
        } else {
            false
        };
        
        // Apply value and validation status
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.value = new_value;
            target_mut.is_valid_value = true;
            target_mut.is_invalid_due_to_validation = parent_invalid || !validate_ok;
        }
    } else {
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.is_invalid_due_to_validation = parent_invalid;
            target_mut.is_valid_value = false;
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// TAN function implementation
pub fn tan_function(sheet: &mut Sheet, r: usize, c: usize, arg_cell: &str, is_recalculate: bool) -> bool {
    let mut value = 0.0;
    let mut is_valid = true;
    let mut parent_invalid = false;
    
    // Parse the argument cell
    if let Some((r1, c1)) = Sheet::parse_cell_ref(arg_cell) {
        // Set up parent-child relationship
        if !is_recalculate {
            make_child(sheet, r1, c1, r, c);
        }
        
        // Get the value from the argument cell
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(v) => value = *v as f64,
                    CellValue::Float(v) => value = *v,
                    CellValue::String(_) => {
                        // String input to trig function causes error
                        is_valid = false;
                    }
                }
            } else {
                is_valid = false;
            }
            parent_invalid = cell.is_invalid_due_to_validation;
        } else {
            is_valid = false;
        }
    } else {
        // Try parsing as a direct number
        if let Ok(v) = arg_cell.parse::<f64>() {
            value = v;
        } else {
            is_valid = false;
        }
    }

    // Calculate tan and set the result
    if is_valid {
        let result = value.tan();
        let new_value = CellValue::Float(result);
        
        // Check validation
        let validate_ok = if let Some(target) = sheet.get_cell(r, c) {
            target.validate_value(&new_value)
        } else {
            false
        };
        
        // Apply value and validation status
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.value = new_value;
            target_mut.is_valid_value = true;
            target_mut.is_invalid_due_to_validation = parent_invalid || !validate_ok;
        }
    } else {
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.is_invalid_due_to_validation = parent_invalid;
            target_mut.is_valid_value = false;
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// ASIN function implementation
pub fn asin_function(sheet: &mut Sheet, r: usize, c: usize, arg_cell: &str, is_recalculate: bool) -> bool {
    let mut value = 0.0;
    let mut is_valid = true;
    let mut parent_invalid = false;
    
    // Parse the argument cell
    if let Some((r1, c1)) = Sheet::parse_cell_ref(arg_cell) {
        // Set up parent-child relationship
        if !is_recalculate {
            make_child(sheet, r1, c1, r, c);
        }
        
        // Get the value from the argument cell
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(v) => value = *v as f64,
                    CellValue::Float(v) => value = *v,
                    CellValue::String(_) => {
                        // String input to trig function causes error
                        is_valid = false;
                    }
                }
            } else {
                is_valid = false;
            }
            parent_invalid = cell.is_invalid_due_to_validation;
        } else {
            is_valid = false;
        }
    } else {
        // Try parsing as a direct number
        if let Ok(v) = arg_cell.parse::<f64>() {
            value = v;
        } else {
            is_valid = false;
        }
    }

    // Calculate asin and set the result
    if is_valid {
        // Check if value is in valid range for asin (-1 to 1)
        if value >= -1.0 && value <= 1.0 {
            let result = value.asin();
            let new_value = CellValue::Float(result);
            
            // Check validation
            let validate_ok = if let Some(target) = sheet.get_cell(r, c) {
                target.validate_value(&new_value)
            } else {
                false
            };
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = parent_invalid || !validate_ok;
            }
        } else {
            // Value out of domain for asin
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_valid_value = false;
            }
        }
    } else {
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.is_invalid_due_to_validation = parent_invalid;
            target_mut.is_valid_value = false;
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// ACOS function implementation
pub fn acos_function(sheet: &mut Sheet, r: usize, c: usize, arg_cell: &str, is_recalculate: bool) -> bool {
    let mut value = 0.0;
    let mut is_valid = true;
    let mut parent_invalid = false;
    
    // Parse the argument cell
    if let Some((r1, c1)) = Sheet::parse_cell_ref(arg_cell) {
        // Set up parent-child relationship
        if !is_recalculate {
            make_child(sheet, r1, c1, r, c);
        }
        
        // Get the value from the argument cell
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(v) => value = *v as f64,
                    CellValue::Float(v) => value = *v,
                    CellValue::String(_) => {
                        // String input to trig function causes error
                        is_valid = false;
                    }
                }
            } else {
                is_valid = false;
            }
            parent_invalid = cell.is_invalid_due_to_validation;
        } else {
            is_valid = false;
        }
    } else {
        // Try parsing as a direct number
        if let Ok(v) = arg_cell.parse::<f64>() {
            value = v;
        } else {
            is_valid = false;
        }
    }

    // Calculate acos and set the result
    if is_valid {
        // Check if value is in valid range for acos (-1 to 1)
        if value >= -1.0 && value <= 1.0 {
            let result = value.acos();
            let new_value = CellValue::Float(result);
            
            // Check validation
            let validate_ok = if let Some(target) = sheet.get_cell(r, c) {
                target.validate_value(&new_value)
            } else {
                false
            };
            
            // Apply value and validation status
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.value = new_value;
                target_mut.is_valid_value = true;
                target_mut.is_invalid_due_to_validation = parent_invalid || !validate_ok;
            }
        } else {
            // Value out of domain for acos
            if let Some(target_mut) = sheet.get_cell_mut(r, c) {
                target_mut.is_valid_value = false;
            }
        }
    } else {
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.is_invalid_due_to_validation = parent_invalid;
            target_mut.is_valid_value = false;
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// ATAN function implementation
pub fn atan_function(sheet: &mut Sheet, r: usize, c: usize, arg_cell: &str, is_recalculate: bool) -> bool {
    let mut value = 0.0;
    let mut is_valid = true;
    let mut parent_invalid = false;
    
    // Parse the argument cell
    if let Some((r1, c1)) = Sheet::parse_cell_ref(arg_cell) {
        // Set up parent-child relationship
        if !is_recalculate {
            make_child(sheet, r1, c1, r, c);
        }
        
        // Get the value from the argument cell
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                match &cell.value {
                    CellValue::Integer(v) => value = *v as f64,
                    CellValue::Float(v) => value = *v,
                    CellValue::String(_) => {
                        // String input to trig function causes error
                        is_valid = false;
                    }
                }
            } else {
                is_valid = false;
            }
            parent_invalid = cell.is_invalid_due_to_validation;
        } else {
            is_valid = false;
        }
    } else {
        // Try parsing as a direct number
        if let Ok(v) = arg_cell.parse::<f64>() {
            value = v;
        } else {
            is_valid = false;
        }
    }

    // Calculate atan and set the result
    if is_valid {
        let result = value.atan();
        let new_value = CellValue::Float(result);
        
        // Check validation
        let validate_ok = if let Some(target) = sheet.get_cell(r, c) {
            target.validate_value(&new_value)
        } else {
            false
        };
        
        // Apply value and validation status
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.value = new_value;
            target_mut.is_valid_value = true;
            target_mut.is_invalid_due_to_validation = parent_invalid || !validate_ok;
        }
    } else {
        if let Some(target_mut) = sheet.get_cell_mut(r, c) {
            target_mut.is_invalid_due_to_validation = parent_invalid;
            target_mut.is_valid_value = false;
        }
    }
    
    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }
    
    true
}

// Extract argument from trig function
fn extract_trig_arg(expr: &str) -> Option<&str> {
    if let Some(open_paren) = expr.find('(') {
        if let Some(close_paren) = expr.rfind(')') {
            return Some(expr[open_paren+1..close_paren].trim());
        }
    }
    None
}

// Helper function to clean up old formula dependencies
fn cleanup_old_formula(sheet: &mut Sheet, row: usize, col: usize) {
    let cell_has_formula = if let Some(cell) = sheet.get_cell(row, col) {
        cell.has_formula
    } else {
        return;
    };
    
    if cell_has_formula {
        // Get formula and type
        let formula;
        let formula_type;
        
        if let Some(cell) = sheet.get_cell(row, col) {
            formula = cell.formula.clone();
            formula_type = cell.formula_type;
        } else {
            return;
        }
        
        if let Some(formula_str) = formula {
            let mut r1 = 0;
            let mut c1 = 0;
            let mut r2 = 0;
            let mut c2 = 0;
            let mut is_range = false;
            
            extract_parents(sheet, &formula_str, &mut r1, &mut c1, &mut r2, &mut c2, &mut is_range, formula_type);
            
            if is_range {
                let r_min = min(r1, r2) as usize;
                let r_max = max(r1, r2) as usize;
                let c_min = min(c1, c2) as usize;
                let c_max = max(c1, c2) as usize;
                
                for i in r_min..=r_max {
                    for j in c_min..=c_max {
                        delete_child(sheet, i, j, row, col);
                    }
                }
            } else if r1 >= 0 && c1 >= 0 {
                delete_child(sheet, r1 as usize, c1 as usize, row, col);
            }
            
            if r2 >= 0 && c2 >= 0 && !is_range {
                delete_child(sheet, r2 as usize, c2 as usize, row, col);
            }
        }
    }
}

// Add a function to handle validation commands
pub fn validate_cells(sheet: &mut Sheet, command: &str) -> bool {
    let command = command.trim();
    let parts: Vec<&str> = command[9..].split_whitespace().collect();
    
    if parts.len() != 2 {
        return false;
    }
    
    let cell_ref = parts[0];
    let validation_type = parts[1];
    
    // Parse the validation rule
    let rule = if validation_type == "INT" {
        ValidationRule::Integer
    } else if validation_type == "FLOAT" {
        ValidationRule::Float
    } else if validation_type == "STRING" {  // Add STRING validation type
        ValidationRule::String
    } else if validation_type == "NONE" {
        ValidationRule::None
    } else if validation_type.contains("..") {
        // Range validation (e.g., 0..100)
        let range_parts: Vec<&str> = validation_type.split("..").collect();
        if range_parts.len() != 2 {
            return false;
        }
        
        let min = match range_parts[0].parse::<f64>() {
            Ok(val) => val,
            Err(_) => return false,
        };
        
        let max = match range_parts[1].parse::<f64>() {
            Ok(val) => val,
            Err(_) => return false,
        };
        
        if min > max {
            return false;
        }
        
        ValidationRule::Range(min, max)
    } else {
        return false;
    };
    
    // Check if it's a named range
    if sheet.has_named_range(cell_ref) {
        // Get the named range coordinates and copy them to local variables
        let (r1, c1, r2, c2) = {
            let range = match sheet.get_named_range(cell_ref) {
                Some(r) => r,
                None => return false,
            };
            // Clone the values we need before releasing the borrow
            (range.r1, range.c1, range.r2, range.c2)
        }; // Immutable borrow of sheet ends here
        
        // Now we can mutably borrow sheet inside the loop
        // Apply to all cells in the named range
        for r in r1..=r2 {
            for c in c1..=c2 {
                let mut check = false;
                if let Some(cell) = sheet.get_cell_mut(r, c) {
                    // Apply rule
                    cell.validation_rule = rule.clone();
                    
                    // Check if current value is valid
                    let org=cell.is_invalid_due_to_validation;
                    let is_valid = cell.validate_value(&cell.value);
                    check = !is_valid == org;
                    cell.is_invalid_due_to_validation = !is_valid;
                }
                
                if !check {
                    update_cell_children(sheet, r, c);
                }
            }
        }
        
        return true;
    }
    // Check if it's a cell range (contains ':')
    else if cell_ref.contains(':') {
        let range_parts: Vec<&str> = cell_ref.split(':').collect();
        if range_parts.len() != 2 {
            return false;
        }
        
        let (start_r, start_c) = match Sheet::parse_cell_ref(range_parts[0]) {
            Some(pos) => pos,
            None => return false,
        };
        
        let (end_r, end_c) = match Sheet::parse_cell_ref(range_parts[1]) {
            Some(pos) => pos,
            None => return false,
        };
        
        let r_min = std::cmp::min(start_r, end_r);
        let r_max = std::cmp::max(start_r, end_r);
        let c_min = std::cmp::min(start_c, end_c);
        let c_max = std::cmp::max(start_c, end_c);
        
        // Apply to all cells in range
        for r in r_min..=r_max {
            for c in c_min..=c_max {
                let mut check = false;
                if let Some(cell) = sheet.get_cell_mut(r, c) {
                    // Apply rule
                    cell.validation_rule = rule.clone();
                    
                    let org=cell.is_invalid_due_to_validation;
                    let is_valid = cell.validate_value(&cell.value);
                    check = !is_valid == org;
                    cell.is_invalid_due_to_validation = !is_valid;
                }
                
                if !check {
                    update_cell_children(sheet, r, c);
                }
            }
        }
        
        return true;
    }
    // Single cell validation
    else {
        let (row, col) = match Sheet::parse_cell_ref(cell_ref) {
            Some(pos) => pos,
            None => return false,
        };
        
        // Apply the rule
        let mut check = false;
        if let Some(cell) = sheet.get_cell_mut(row, col) {
            cell.validation_rule = rule;
            
            let org=cell.is_invalid_due_to_validation;
            let is_valid = cell.validate_value(&cell.value);
            check = !is_valid == org;
            cell.is_invalid_due_to_validation = !is_valid;
        }
        
        if !check {
            update_cell_children(sheet, row, col);
        }
        
        return true;
    }
}

// Add a function to handle named ranges
pub fn define_named_range(sheet: &mut Sheet, command: &str) -> bool {
    let parts: Vec<&str> = command.trim()[5..].split_whitespace().collect();
    if parts.len() != 2 {
        return false;
    }
    
    let range_ref = parts[0];
    let name = parts[1];
    
    // Parse the range
    let range_parts: Vec<&str> = range_ref.split(':').collect();
    if range_parts.len() != 2 {
        return false;
    }
    
    let (start_r, start_c) = match Sheet::parse_cell_ref(range_parts[0]) {
        Some(pos) => pos,
        None => return false,
    };
    
    let (end_r, end_c) = match Sheet::parse_cell_ref(range_parts[1]) {
        Some(pos) => pos,
        None => return false,
    };
    
    // Add the named range
    sheet.add_named_range(name, start_r, start_c, end_r, end_c)
}