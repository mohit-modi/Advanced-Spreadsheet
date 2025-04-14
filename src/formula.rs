use std::rc::Rc;
use std::thread::sleep;
use std::time::Duration;
use std::cmp::{min, max};

use crate::sheet::Sheet;
use crate::cell::CellRef;
use crate::utils::{create_stack, push, pop, is_stack_empty};
use crate::cycle_check::{extract_parents, is_valid_formula, bfs_restore};

// DFS topological sort to find evaluation order
pub fn dfs_toposort(sheet: &Sheet, stack: &mut crate::utils::Stack, cell: &CellRef) {
    if cell.borrow().is_visited == 1 {
        return;
    }
    
    // Visit all children first
    for weak_ref in &cell.borrow().child_list {
        if let Some(child) = weak_ref.upgrade() {
            if child.borrow().is_visited == 0 {
                dfs_toposort(sheet, stack, &child);
            }
        }
    }
    
    // Mark as visited and add to stack
    cell.borrow_mut().is_visited = 1;
    push(stack, Rc::clone(cell));
}

// Update dependent cells when a cell's value changes
pub fn update_cell_children(sheet: &Sheet, r: usize, c: usize) {
    let cell = match sheet.get_cell(r, c) {
        Some(cell) => Rc::clone(cell),
        None => return,
    };
    
    if cell.borrow().child_list.is_empty() {
        return;
    }
    
    let mut stack = create_stack();
    dfs_toposort(sheet, &mut stack, &cell);
    
    // Pop the first cell (current cell) as it's already evaluated
    pop(&mut stack);
    
    // Reevaluate cells in topological order
    while !is_stack_empty(&stack) {
        if let Some(cell) = pop(&mut stack) {
            reevaluate_cell(sheet, &cell);
        }
    }
    
    bfs_restore(sheet, r, c);
}

// Reevaluate a cell based on its formula
pub fn reevaluate_cell(sheet: &Sheet, cell: &CellRef) {
    // Store the formula info locally before borrowing

    // print reevaluating cell
    // println!("Reevaluating cell: {:?},{:?}", cell.borrow().row, cell.borrow().col);
    let formula;
    let formula_type;
    let has_formula;
    
    // First scope: read the formula data
    {
        let cell_ref = cell.borrow();
        has_formula = cell_ref.has_formula;
        formula = cell_ref.formula.clone();
        formula_type = cell_ref.formula_type;
    } // Borrow is dropped here
    
    // Now evaluate without holding the borrow
    if has_formula {
        if let Some(formula_str) = formula {
            match formula_type {
                1 => evaluate_arithmetic(sheet, &formula_str, true),
                2 => evaluate_function(sheet, &formula_str, true),
                _ => evaluate_assignment(sheet, &formula_str, true),
            };
        }
    }
}

// Evaluate simple assignments like "A1=123" or "A1=B2"
pub fn evaluate_assignment(sheet: &Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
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
    
    let target = match sheet.get_cell(row, col) {
        Some(cell) => Rc::clone(cell),
        None => return false,
    };
    
    // Handle formula validation and cleanup
    if !is_recalculate {
        if !is_valid_formula(sheet, &target, expr, 0) {
            return false;
        }
        
        // Clean up previous formula if exists
        cleanup_old_formula(sheet, &target);
    }
    
    // Process the expression
    if expr.starts_with(|c: char| c.is_ascii_alphabetic()) {
        // Cell reference assignment (A1=B1)
        let source_cell = match Sheet::parse_cell_ref(expr) {
            Some((r, c)) => match sheet.get_cell(r, c) {
                Some(cell) => Rc::clone(cell),
                None => return false,
            },
            None => return false,
        };
        
        if !is_recalculate {
            // Set up dependency
            make_child(sheet, &source_cell, &target);
            
            // Update formula info
            let mut target_mut = target.borrow_mut();
            target_mut.has_formula = true;
            target_mut.formula = Some(cell_ref.to_string());
            target_mut.formula_type = 0;
        }
        
        // Copy value
        let source_value = source_cell.borrow().value;
        let source_valid = source_cell.borrow().is_valid_value;
        
        let mut target_mut = target.borrow_mut();
        target_mut.value = source_value;
        target_mut.is_valid_value = source_valid;
        
        if !is_recalculate {
            drop(target_mut); // Release the borrow before calling update
            update_cell_children(sheet, row, col);
        }
    } else {
        // Constant assignment (A1=123)
        let value = expr.parse::<i32>().unwrap_or(0);
        
        if !is_recalculate {
            target.borrow_mut().has_formula = false;
        }
        
        let mut target_mut = target.borrow_mut();
        target_mut.value = value;
        target_mut.is_valid_value = true;
        
        if !is_recalculate {
            drop(target_mut); // Release the borrow before calling update
            update_cell_children(sheet, row, col);
        }
    }
    
    true
}

// Evaluate arithmetic operations like "A1=B1+C1"
pub fn evaluate_arithmetic(sheet: &Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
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
    
    let target = match sheet.get_cell(row, col) {
        Some(cell) => Rc::clone(cell),
        None => return false,
    };
    
    // Validate formula and clean up old dependencies if not recalculating
    if !is_recalculate {
        if !is_valid_formula(sheet, &target, expr, 1) {
            return false;
        }
        
        // Clean up old formula data
        cleanup_old_formula(sheet, &target);
    }

    // Parse first operand
    let mut chars = expr.chars().peekable();
    let mut first_term = String::new();
    
    // Handle sign of first term
    let mut first_sign = 1;
    if let Some(c) = chars.peek() {
        if *c == '+' {
            chars.next();
        } else if *c == '-' {
            first_sign = -1;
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
    let mut second_sign = 1;
    if let Some(c) = chars.peek() {
        if *c == '+' {
            chars.next();
        } else if *c == '-' {
            second_sign = -1;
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
    let mut first_value = 0;
    let mut first_valid = true;
    let mut first_check_cell = false;
    if first_term.chars().next().unwrap_or(' ').is_alphabetic() {
        first_check_cell = true;
        let (r1, c1) = match Sheet::parse_cell_ref(&first_term) {
            Some(pos) => pos,
            None => return false,
        };
        
        if !is_recalculate {
            if let Some(cell) = sheet.get_cell(r1, c1) {
                make_child(sheet, cell, &target);
            }
        }
        
        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.borrow().is_valid_value {
                first_value = first_sign * cell.borrow().value;
            } else {
                first_valid = false;
            }
        }
    } else {
        first_value = first_sign * first_term.parse::<i32>().unwrap_or(0);
    }

    // Calculate second value
    let mut second_value = 0;
    let mut second_valid = true;
    let mut second_check_cell = false;
    if second_term.chars().next().unwrap_or(' ').is_alphabetic() {
        second_check_cell = true;
        let (r2, c2) = match Sheet::parse_cell_ref(&second_term) {
            Some(pos) => pos,
            None => return false,
        };
        
        if !is_recalculate {
            if let Some(cell) = sheet.get_cell(r2, c2) {
                make_child(sheet, cell, &target);
            }
        }
        
        if let Some(cell) = sheet.get_cell(r2, c2) {
            if cell.borrow().is_valid_value {
                second_value = second_sign * cell.borrow().value;
            } else {
                second_valid = false;
            }
        }
    } else {
        second_value = second_sign * second_term.parse::<i32>().unwrap_or(0);
    }

    // Store formula information if not recalculating
    if !is_recalculate {
        if !first_check_cell && !second_check_cell {
            target.borrow_mut().has_formula = false;
        } else {
            let mut target_mut = target.borrow_mut();
            target_mut.has_formula = true;
            target_mut.formula = Some(cell_ref.to_string());
            target_mut.formula_type = 1;
            drop(target_mut); // Explicitly drop the borrow
        }
    }

    // Perform calculation if both operands are valid
    if first_valid && second_valid {
        let result = match op {
            '+' => first_value + second_value,
            '-' => first_value - second_value,
            '*' => first_value * second_value,
            '/' => {
                if second_value == 0 {
                    // Set invalid flag in a separate scope
                    {
                        let mut target_mut = target.borrow_mut();
                        target_mut.is_valid_value = false;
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

        // Copy result value to avoid borrowing issues
        let computed_result = result; // Store the result in a local variable
        
        // Set the target's value in a separate scope
        {
            let mut target_mut = target.borrow_mut();
            target_mut.value = computed_result;
            target_mut.is_valid_value = true;
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    } else {
        // Set invalid flag in a separate scope
        {
            let mut target_mut = target.borrow_mut();
            target_mut.is_valid_value = false;
        }
        
        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    }
    
    true
}

// Evaluate functions like SUM, MIN, MAX, etc.
pub fn evaluate_function(sheet: &Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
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
    
    let target = match sheet.get_cell(row, col) {
        Some(cell) => Rc::clone(cell),
        None => return false,
    };
    
    // Extract function name
    let mut func_name = String::new();
    let mut i = 0;
    for c in expr.chars() {
        if c == '(' {
            break;
        }
        func_name.push(c);
        i += 1;
        if i >= 9 { // Max function name length
            break;
        }
    }
    
    // Find parentheses
    let open_paren = expr.find('(');
    let close_paren = expr.rfind(')');
    
    if open_paren.is_none() || close_paren.is_none() || close_paren.unwrap() <= open_paren.unwrap() {
        return false;
    }
    
    // Clean up old formula data if not recalculating
    if !is_recalculate {
        if !is_valid_formula(sheet, &target, expr, 2) {
            return false;
        }
        
        cleanup_old_formula(sheet, &target);
    }
    
    // Handle SLEEP function
    if func_name == "SLEEP" {
        let arg_start = open_paren.unwrap() + 1;
        let arg_len = close_paren.unwrap() - arg_start;
        let arg = &expr[arg_start..arg_start + arg_len].trim();
        
        if arg.is_empty() {
            target.borrow_mut().is_valid_value = false;
            if !is_recalculate {
                update_cell_children(sheet, row, col);
            }
            return true;
        }
        
        // Process argument
        if arg.chars().next().unwrap_or(' ').is_alphabetic() {
            // Handle cell reference
            let (r, c) = match Sheet::parse_cell_ref(arg) {
                Some(pos) => pos,
                None => return false,
            };
            
            if !is_recalculate {
                if let Some(cell) = sheet.get_cell(r, c) {
                    make_child(sheet, cell, &target);
                }
                
                // Set formula info in a separate scope
                {
                    let mut target_mut = target.borrow_mut();
                    target_mut.has_formula = true;
                    target_mut.formula = Some(cell_ref.to_string());
                    target_mut.formula_type = 2;
                }
            }
            
            if let Some(cell) = sheet.get_cell(r, c) {
                let is_valid;
                let value;

                // First scope: check validity
                {
                    let cell_ref = cell.borrow();
                    is_valid = cell_ref.is_valid_value;
                    value = cell_ref.value;
                }

                if !is_valid {
                    // Set invalid flag in a separate scope
                    {
                        let mut target_mut = target.borrow_mut();
                        target_mut.is_valid_value = false;
                    }
                    
                    if !is_recalculate {
                        update_cell_children(sheet, row, col);
                    }
                    return true;
                }
                
                // Ensure sleep value is non-negative
                if value < 0 {
                    // Set value in a separate scope
                    {
                        let mut target_mut = target.borrow_mut();
                        target_mut.value = value;
                        target_mut.is_valid_value = true;
                    }
                    
                    if !is_recalculate {
                        update_cell_children(sheet, row, col);
                    }
                    return true;
                }
                
                // Perform sleep
                sleep(Duration::from_secs(value as u64));
                
                // Set value in a separate scope
                {
                    let mut target_mut = target.borrow_mut();
                    target_mut.value = value;
                    target_mut.is_valid_value = true;
                }
                
                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
            }
        } else {
            // Handle numeric constant
            if !is_recalculate {
                target.borrow_mut().has_formula = false;
            }
            
            let value_str = arg.trim_start_matches('+');
            if !value_str.chars().next().unwrap_or(' ').is_digit(10) && 
               value_str.chars().next().unwrap_or(' ') != '-' {
                target.borrow_mut().is_valid_value = false;
                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
                return true;
            }
            
            let value = value_str.parse::<i32>().unwrap_or(0);
            
            // Perform sleep
            if value >= 0 {
                sleep(Duration::from_secs(value as u64));
            }
            
            let mut target_mut = target.borrow_mut();
            target_mut.value = value;
            target_mut.is_valid_value = true;
            if !is_recalculate {
                drop(target_mut);
                update_cell_children(sheet, row, col);
            }
        }
        
        return true;
    }
    
    // Set up formula data for range functions
    if !is_recalculate {
        let mut target_mut = target.borrow_mut();
        target_mut.has_formula = true;
        target_mut.formula = Some(cell_ref.to_string());
        target_mut.formula_type = 2;
    }
    
    // Get range coordinates
    let mut r1 = 0;
    let mut c1 = 0;
    let mut r2 = 0;
    let mut c2 = 0;
    let mut is_range = false;
    extract_parents(sheet, expr, &mut r1, &mut c1, &mut r2, &mut c2, &mut is_range, 2);
    
    // Call appropriate range function
    match func_name.as_str() {
        "MIN" => min_range(sheet, row, col, r1, c1, r2, c2, is_recalculate),
        "MAX" => max_range(sheet, row, col, r1, c1, r2, c2, is_recalculate),
        "AVG" => avg_range(sheet, row, col, r1, c1, r2, c2, is_recalculate),
        "SUM" => sum_range(sheet, row, col, r1, c1, r2, c2, is_recalculate),
        "STDEV" => stdev_range(sheet, row, col, r1, c1, r2, c2, is_recalculate),
        _ => false,
    }
}

// For MIN, MAX, SUM, AVG, STDEV functions, implement range-based operations
pub fn min_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut min_val = i32::MAX;
    let mut all_valid = true;
    
    // Iterate through range
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            // Set up parent-child relationship
            if let Some(parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell(r, c) {
                        make_child(sheet, parent, target);
                    }
                }
                
                if parent.borrow().is_valid_value {
                    min_val = min(min_val, parent.borrow().value);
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
    
    // Update target cell
    if let Some(target) = sheet.get_cell(r, c) {
        let mut target_mut = target.borrow_mut();
        if all_valid {
            target_mut.value = min_val;
            target_mut.is_valid_value = true;
        } else {
            target_mut.is_valid_value = false;
        }
        
        if !is_recalculate {
            drop(target_mut);
            update_cell_children(sheet, r, c);
        }
    }
    
    true
}

pub fn max_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut max_val = i32::MIN;
    let mut all_valid = true;
    
    // Iterate through range
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            // Set up parent-child relationship
            if let Some(parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell(r, c) {
                        make_child(sheet, parent, target);
                    }
                }
                
                if parent.borrow().is_valid_value {
                    max_val = max(max_val, parent.borrow().value);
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
    
    // Update target cell
    if let Some(target) = sheet.get_cell(r, c) {
        // Always scope mutable borrows
        {
            let mut target_mut = target.borrow_mut();
            if all_valid {
                target_mut.value = max_val;
                target_mut.is_valid_value = true;
            } else {
                target_mut.is_valid_value = false;
            }
        } // Borrow is always dropped here
        
        if !is_recalculate {
            update_cell_children(sheet, r, c);
        }
    }
    
    true
}

pub fn sum_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut sum = 0;
    let mut all_valid = true;
    
    // Iterate through range
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            // Set up parent-child relationship
            if let Some(parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell(r, c) {
                        make_child(sheet, parent, target);
                    }
                }
                
                if parent.borrow().is_valid_value {
                    sum += parent.borrow().value;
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
    
    // Update target cell
    if let Some(target) = sheet.get_cell(r, c) {
        let mut target_mut = target.borrow_mut();
        target_mut.is_valid_value = all_valid;
        if all_valid {
            target_mut.value = sum;
        }
        
        if !is_recalculate {
            drop(target_mut);
            update_cell_children(sheet, r, c);
        }
    }
    
    true
}

pub fn avg_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut sum = 0;
    let mut count = 0;
    let mut all_valid = true;
    
    // Iterate through range
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            // Set up parent-child relationship
            if let Some(parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell(r, c) {
                        make_child(sheet, parent, target);
                    }
                }
                
                if parent.borrow().is_valid_value {
                    sum += parent.borrow().value;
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
    
    // Update target cell
    if let Some(target) = sheet.get_cell(r, c) {
        let mut target_mut = target.borrow_mut();
        target_mut.is_valid_value = all_valid && count > 0;
        if all_valid && count > 0 {
            target_mut.value = sum / count;
        }
        
        if !is_recalculate {
            drop(target_mut);
            update_cell_children(sheet, r, c);
        }
    }
    
    true
}

pub fn stdev_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    let r_min = min(r1, r2) as usize;
    let r_max = max(r1, r2) as usize;
    let c_min = min(c1, c2) as usize;
    let c_max = max(c1, c2) as usize;

    let mut sum = 0;
    let mut count = 0;
    let mut all_valid = true;
    let mut values = Vec::new();
    
    // First pass: calculate sum and count
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            // Set up parent-child relationship
            if let Some(parent) = sheet.get_cell(i, j) {
                if !is_recalculate {
                    if let Some(target) = sheet.get_cell(r, c) {
                        make_child(sheet, parent, target);
                    }
                }
                
                if parent.borrow().is_valid_value {
                    let value = parent.borrow().value;
                    values.push(value);
                    sum += value;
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
    
    // Update target cell
    if let Some(target) = sheet.get_cell(r, c) {
        let mut target_mut = target.borrow_mut();
        target_mut.is_valid_value = all_valid && count > 1;
        
        if all_valid && count > 1 {
            let mean = sum / count;
            let mut variance = 0.0;
            
            // Calculate variance
            for value in values {
                let diff = value - mean;
                variance += (diff * diff) as f64;
            }
            variance /= count as f64;
            
            // Calculate standard deviation
            let stdev = (variance.sqrt() + 0.5) as i32; // Round to nearest int
            target_mut.value = stdev;
        }
        
        if !is_recalculate {
            drop(target_mut);
            update_cell_children(sheet, r, c);
        }
    }
    
    true
}

// Helper function to set up cell dependencies
fn make_child(_sheet: &Sheet, parent: &CellRef, child: &CellRef) {
    // Add weak reference from parent to child
    crate::cell::make_child(parent, child);
}

// Helper function to clean up old formula dependencies
fn cleanup_old_formula(sheet: &Sheet, cell: &CellRef) {
    let cell_ref = cell.borrow();
    
    if cell_ref.has_formula {
        if let Some(formula) = &cell_ref.formula {
            let mut r1 = 0;
            let mut c1 = 0;
            let mut r2 = 0;
            let mut c2 = 0;
            let mut is_range = false;
            
            // Extract parent cells from the formula
            let formula_str = formula.as_str();
            let equals_pos = formula_str.find('=').unwrap_or(0);
            let expr = &formula_str[(equals_pos + 1)..].trim();
            
            extract_parents(sheet, expr, &mut r1, &mut c1, &mut r2, &mut c2, &mut is_range, cell_ref.formula_type);
            
            // Remove child dependencies
            if is_range {
                for i in r1..=r2 {
                    for j in c1..=c2 {
                        if let Some(parent) = sheet.get_cell(i as usize, j as usize) {
                            crate::cell::delete_child(parent, cell);
                        }
                    }
                }
            } else if r1 >= 0 && c1 >= 0 {
                if let Some(parent) = sheet.get_cell(r1 as usize, c1 as usize) {
                    crate::cell::delete_child(parent, cell);
                }
                
                if (r1 != r2 || c1 != c2) && r2 >= 0 && c2 >= 0 {
                    if let Some(parent) = sheet.get_cell(r2 as usize, c2 as usize) {
                        crate::cell::delete_child(parent, cell);
                    }
                }
            }
        }
    }
    
    // Release borrow and reset formula information
    drop(cell_ref);
    let mut cell_mut = cell.borrow_mut();
    cell_mut.formula = None;
    cell_mut.formula_type = -1;
    cell_mut.has_formula = false;
}