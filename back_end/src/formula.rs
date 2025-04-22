use std::thread::sleep;
use std::time::Duration;
use std::cmp::{min, max};

use crate::sheet::Sheet;
use crate::utils::{create_stack, push, pop, is_stack_empty};
use crate::cycle_check::{extract_parents, is_valid_formula, bfs_restore, extract_range};
use crate::cell::{make_child, delete_child, CellValue};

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
        
        // Get source cell information
        if let Some(source_cell) = sheet.get_cell(source_row, source_col) {
            source_value = source_cell.value.clone();
            source_valid = source_cell.is_valid_value;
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
        
        // Copy value
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.value = source_value;
            target.is_valid_value = source_valid;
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
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.has_formula = false;
                    }
                }
                
                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.value = CellValue::Float(value);
                    target.is_valid_value = true;
                }
                
                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
            }
        } else {
            // Parse as integer
            if let Ok(value) = expr.parse::<i32>() {
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.has_formula = false;
                    }
                }
                
                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.value = CellValue::Integer(value);
                    target.is_valid_value = true;
                }
                
                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
            }
        }
    }
    
    true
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
                    }
                }
            } else {
                first_valid = false;
            }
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
                    }
                }
            } else {
                second_valid = false;
            }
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
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.is_valid_value = true;
            
            if result_is_float {
                target.value = CellValue::Float(result);
            } else {
                // Only use integer if both operands were integers and not division
                target.value = CellValue::Integer(result as i32);
            }
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    } else {
        // Set invalid flag
        if let Some(target) = sheet.get_cell_mut(row, col) {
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
    
    // Parse the function type
    let mut r1: i32 = 0;
    let mut c1: i32 = 0;
    let mut r2: i32 = 0;
    let mut c2: i32 = 0;
    
    // Store formula if not recalculating
    if !is_recalculate {
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.has_formula = true;
            target.formula = Some(cell_ref.to_string());
            target.formula_type = 2;
        }
    }
    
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
        extract_range(&expr[5..], &mut r1, &mut c1, &mut r2, &mut c2);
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
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.is_valid_value = true;
            if let Some(val) = cell_value {
                target.value = val;
            } else {
                target.value = CellValue::Integer(0);
            }
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
        true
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
    let mut has_float = false;
    let mut found_valid = false;
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match parent.value {
                        CellValue::Integer(val) => min_val = min_val.min(val as f64),
                        CellValue::Float(val) => {
                            has_float = true;
                            min_val = min_val.min(val);
                        }
                    }
                    found_valid = true;
                } else {
                    all_valid = false;
                    break;
                }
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
    if let Some(target) = sheet.get_cell_mut(r, c) {
        if all_valid && found_valid {
            // Store as float if any input was float, otherwise as integer
            if has_float {
                target.value = CellValue::Float(min_val);
            } else {
                target.value = CellValue::Integer(min_val as i32);
            }
            target.is_valid_value = true;
        } else {
            target.is_valid_value = false;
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
    let mut has_float = false;
    let mut found_valid = false;

    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match parent.value {
                        CellValue::Integer(val) => max_val = max_val.max(val as f64),
                        CellValue::Float(val) => {
                            has_float = true;
                            max_val = max_val.max(val);
                        }
                    }
                    found_valid = true;
                } else {
                    all_valid = false;
                    break;
                }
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

    if let Some(target) = sheet.get_cell_mut(r, c) {
        if all_valid && found_valid {
            // Store as float if any input was float, otherwise as integer
            if has_float {
                target.value = CellValue::Float(max_val);
            } else {
                target.value = CellValue::Integer(max_val as i32);
            }
            target.is_valid_value = true;
        } else {
            target.is_valid_value = false;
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
    let mut has_float = false;
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match parent.value {
                        CellValue::Integer(val) => sum += val as f64,
                        CellValue::Float(val) => {
                            has_float = true;
                            sum += val;
                        }
                    }
                } else {
                    all_valid = false;
                    break;
                }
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
    if let Some(target) = sheet.get_cell_mut(r, c) {
        if all_valid {
            // Store as float if any input was float, otherwise as integer
            if has_float {
                target.value = CellValue::Float(sum);
            } else {
                target.value = CellValue::Integer(sum as i32);
            }
            target.is_valid_value = true;
        } else {
            target.is_valid_value = false;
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
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match parent.value {
                        CellValue::Integer(val) => sum += val as f64,
                        CellValue::Float(val) => sum += val,
                    }
                    count += 1;
                } else {
                    all_valid = false;
                    break;
                }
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

    if let Some(target) = sheet.get_cell_mut(r, c) {
        if all_valid && count > 0 {
            let avg = sum / count as f64;
            target.value = CellValue::Float(avg);
            target.is_valid_value = true;
        } else {
            target.is_valid_value = false;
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
    
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    match parent.value {
                        CellValue::Integer(val) => values.push(val as f64),
                        CellValue::Float(val) => values.push(val),
                    }
                } else {
                    all_valid = false;
                    break;
                }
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

    if let Some(target) = sheet.get_cell_mut(r, c) {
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
            
            target.value = CellValue::Float(stdev);
            target.is_valid_value = true;
        } else {
            target.is_valid_value = false;
        }
    }

    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }

    true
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

// Add a new function to validate cell types
pub fn validate_cell_type(sheet: &mut Sheet, command: &str) -> bool {
    let parts: Vec<&str> = command.trim()[9..].split_whitespace().collect();
    if parts.len() != 2 {
        return false;
    }
    
    let cell_ref = parts[0];
    let type_str = parts[1];
    
    // Get cell coordinates
    let (row, col) = match Sheet::parse_cell_ref(cell_ref) {
        Some(pos) => pos,
        None => return false,
    };
    
    // Get the cell
    let cell = match sheet.get_cell_mut(row, col) {
        Some(c) => c,
        None => return false,
    };
    
    // Update the cell type
    match type_str {
        "int" => {
            // Convert current value to int if it's a float
            if let CellValue::Float(f) = cell.value {
                cell.value = CellValue::Integer(f as i32);
            }
            true
        },
        "float" => {
            // Convert current value to float if it's an int
            if let CellValue::Integer(i) = cell.value {
                cell.value = CellValue::Float(i as f64);
            }
            true
        },
        _ => false,
    }
}