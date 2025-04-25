//! # Formula Module
//! 
//! This module provides functions for evaluating formulas in the spreadsheet.
//! It handles various formula types:
//! 
//! - Simple assignments (A1=123)
//! - Cell references (A1=B2)
//! - Arithmetic operations (A1=B1+C1)
//! - Functions like SUM, MIN, MAX, AVG, STDEV, SLEEP
//! 
//! The module also manages cell dependencies and updates to ensure
//! that when a cell's value changes, all dependent cells are updated.
//! 
//! ## Example
//! 
//! ```
//! use spreadsheet_core::Sheet;
//! use spreadsheet_core::formula::{evaluate_assignment, evaluate_arithmetic};
//! 
//! let mut sheet = Sheet::new(10, 10).unwrap();
//! 
//! // Set cell A1 to 5
//! evaluate_assignment(&mut sheet, "A1=5", false);
//! 
//! // Set cell A2 to 10
//! evaluate_assignment(&mut sheet, "A2=10", false);
//! 
//! // Set cell A3 to A1+A2
//! evaluate_arithmetic(&mut sheet, "A3=A1+A2", false);
//! 
//! // Get the result
//! let cell = sheet.get_cell(2, 0).unwrap();
//! assert_eq!(cell.value, 15);
//! ```

use std::cmp::{max, min};
use std::thread::sleep;
use std::time::Duration;

use crate::cell::{delete_child, make_child};
use crate::cycle_check::{bfs_restore, extract_parents, is_valid_formula};
use crate::sheet::Sheet;
use crate::utils::{create_stack, is_stack_empty, pop, push};

/// DFS topological sort to find evaluation order
/// 
/// Performs a depth-first search to create a topological ordering
/// of cells based on their dependencies, ensuring cells are evaluated
/// in the correct order.
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `stack` - Stack to store the sorted cells
/// * `row` - Starting row index
/// * `col` - Starting column index
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::{evaluate_assignment, dfs_toposort};
/// use spreadsheet_core::utils::create_stack;
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// evaluate_assignment(&mut sheet, "A1=5", false);
/// evaluate_assignment(&mut sheet, "B1=A1", false);
/// 
/// let mut stack = create_stack();
/// dfs_toposort(&mut sheet, &mut stack, 0, 1); // Start at B1
/// ```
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

/// Update dependent cells when a cell's value changes
/// 
/// When a cell's value changes, all dependent cells need to be reevaluated.
/// This function finds all dependent cells and updates them.
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `r` - Row index of the modified cell
/// * `c` - Column index of the modified cell
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::{evaluate_assignment, update_cell_children};
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// evaluate_assignment(&mut sheet, "A1=5", false);
/// evaluate_assignment(&mut sheet, "B1=A1", false);
/// 
/// // Change A1 and update dependencies
/// evaluate_assignment(&mut sheet, "A1=10", false);
/// update_cell_children(&mut sheet, 0, 0);
/// 
/// // B1 should now be 10
/// let cell = sheet.get_cell(0, 1).unwrap();
/// assert_eq!(cell.value, 10);
/// ```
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

/// Reevaluate a cell based on its formula
/// 
/// Recalculates a cell's value based on its stored formula.
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `row` - Row index of the cell to reevaluate
/// * `col` - Column index of the cell to reevaluate
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::{evaluate_assignment, reevaluate_cell};
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// evaluate_assignment(&mut sheet, "A1=5", false);
/// evaluate_assignment(&mut sheet, "B1=A1", false);
/// 
/// // Change A1 without updating dependencies
/// if let Some(cell) = sheet.get_cell_mut(0, 0) {
///     cell.value = 10;
/// }
/// 
/// // Reevaluate B1
/// reevaluate_cell(&mut sheet, 0, 1);
/// 
/// // B1 should now be 10
/// let cell = sheet.get_cell(0, 1).unwrap();
/// assert_eq!(cell.value, 10);
/// ```
pub fn reevaluate_cell(sheet: &mut Sheet, row: usize, col: usize) {
    // Get formula information
    let formula;
    let formula_type;
    let has_formula;
    // println!("Reevaluating cell ({}, {})", row, col);
    // First scope: read the formula data
    {
        let cell = match sheet.get_cell(row, col) {
            Some(c) => c,
            None => return,
        };

        has_formula = cell.has_formula;
        formula = cell.formula.clone();
        formula_type = cell.formula_type;
    }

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

/// Evaluate simple assignments like "A1=123" or "A1=B2"
/// 
/// Processes simple assignment formulas, updating the cell value
/// and establishing dependencies.
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `cell_ref` - The assignment formula (e.g., "A1=123" or "A1=B2")
/// * `is_recalculate` - Whether this is a recalculation
/// 
/// # Returns
/// 
/// * `true` if evaluation was successful
/// * `false` if the formula is invalid or would create a cycle
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::evaluate_assignment;
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// 
/// // Set cell A1 to 5
/// let success = evaluate_assignment(&mut sheet, "A1=5", false);
/// assert!(success);
/// 
/// // Set cell B1 to reference A1
/// let success = evaluate_assignment(&mut sheet, "B1=A1", false);
/// assert!(success);
/// ```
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
            source_value = source_cell.value;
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
        // Constant assignment (A1=123)
        let value = expr.parse::<i32>().unwrap_or(0);

        if !is_recalculate {
            if let Some(target) = sheet.get_cell_mut(row, col) {
                target.has_formula = false;
            }
        }

        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.value = value;
            target.is_valid_value = true;
        }

        if !is_recalculate {
            update_cell_children(sheet, row, col);
        }
    }

    true
}

/// Evaluate arithmetic operations like "A1=B1+C1"
/// 
/// Processes arithmetic formulas with addition, subtraction,
/// multiplication, or division.
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `cell_ref` - The arithmetic formula (e.g., "A1=B1+C1")
/// * `is_recalculate` - Whether this is a recalculation
/// 
/// # Returns
/// 
/// * `true` if evaluation was successful
/// * `false` if the formula is invalid or would create a cycle
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::{evaluate_assignment, evaluate_arithmetic};
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// 
/// // Set up initial values
/// evaluate_assignment(&mut sheet, "A1=5", false);
/// evaluate_assignment(&mut sheet, "B1=10", false);
/// 
/// // Set C1 to A1+B1
/// let success = evaluate_arithmetic(&mut sheet, "C1=A1+B1", false);
/// assert!(success);
/// 
/// // Check result
/// let cell = sheet.get_cell(0, 2).unwrap();
/// assert_eq!(cell.value, 15);
/// ```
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
    for c in chars {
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
            make_child(sheet, r1, c1, row, col);
        }

        if let Some(cell) = sheet.get_cell(r1, c1) {
            if cell.is_valid_value {
                first_value = first_sign * cell.value;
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
            make_child(sheet, r2, c2, row, col);
        }

        if let Some(cell) = sheet.get_cell(r2, c2) {
            if cell.is_valid_value {
                second_value = second_sign * cell.value;
            } else {
                second_valid = false;
            }
        }
    } else {
        second_value = second_sign * second_term.parse::<i32>().unwrap_or(0);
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

    // Perform calculation if both operands are valid
    if first_valid && second_valid {
        let result = match op {
            '+' => first_value + second_value,
            '-' => first_value - second_value,
            '*' => first_value * second_value,
            '/' => {
                if second_value == 0 {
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
            }
            _ => return false,
        };

        // Store the result
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.value = result;
            target.is_valid_value = true;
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

/// Evaluate functions like SUM, MIN, MAX, etc.
/// 
/// Processes function formulas that operate on cell ranges.
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `cell_ref` - The function formula (e.g., "A1=SUM(B1:B5)")
/// * `is_recalculate` - Whether this is a recalculation
/// 
/// # Returns
/// 
/// * `true` if evaluation was successful
/// * `false` if the formula is invalid or would create a cycle
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::{evaluate_assignment, evaluate_function};
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// 
/// // Set up initial values
/// evaluate_assignment(&mut sheet, "A1=5", false);
/// evaluate_assignment(&mut sheet, "A2=10", false);
/// evaluate_assignment(&mut sheet, "A3=15", false);
/// 
/// // Calculate sum
/// let success = evaluate_function(&mut sheet, "B1=SUM(A1:A3)", false);
/// assert!(success);
/// 
/// // Check result
/// let cell = sheet.get_cell(0, 1).unwrap();
/// assert_eq!(cell.value, 30);
/// ```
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

    // Extract function name
    let mut func_name = String::new();
    let mut i = 0;
    for c in expr.chars() {
        if c == '(' {
            break;
        }
        func_name.push(c);
        i += 1;
        if i >= 9 {
            // Max function name length
            break;
        }
    }

    // Find parentheses
    let open_paren = expr.find('(');
    let close_paren = expr.rfind(')');

    if open_paren.is_none() || close_paren.is_none() || close_paren.unwrap() <= open_paren.unwrap()
    {
        return false;
    }

    // Clean up old formula data if not recalculating
    if !is_recalculate {
        if !is_valid_formula(sheet, row, col, expr, 2) {
            return false;
        }

        cleanup_old_formula(sheet, row, col);
    }

    // Handle SLEEP function
    if func_name == "SLEEP" {
        let arg_start = open_paren.unwrap() + 1;
        let arg_len = close_paren.unwrap() - arg_start;
        let arg = &expr[arg_start..arg_start + arg_len].trim();

        if arg.is_empty() {
            if let Some(target) = sheet.get_cell_mut(row, col) {
                target.is_valid_value = false;
            }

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
                make_child(sheet, r, c, row, col);

                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.has_formula = true;
                    target.formula = Some(cell_ref.to_string());
                    target.formula_type = 2;
                }
            }

            if let Some(cell) = sheet.get_cell(r, c) {
                let is_valid = cell.is_valid_value;
                let value = cell.value;

                if !is_valid {
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.is_valid_value = false;
                    }

                    if !is_recalculate {
                        update_cell_children(sheet, row, col);
                    }
                    return true;
                }

                // Ensure sleep value is non-negative
                if value < 0 {
                    if let Some(target) = sheet.get_cell_mut(row, col) {
                        target.value = value;
                        target.is_valid_value = true;
                    }

                    if !is_recalculate {
                        update_cell_children(sheet, row, col);
                    }
                    return true;
                }

                // Perform sleep
                sleep(Duration::from_secs(value as u64));

                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.value = value;
                    target.is_valid_value = true;
                }

                if !is_recalculate {
                    update_cell_children(sheet, row, col);
                }
            }
        } else {
            // Handle numeric constant
            if !is_recalculate {
                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.has_formula = false;
                }
            }

            let value_str = arg.trim_start_matches('+');
            if !value_str.chars().next().unwrap_or(' ').is_ascii_digit()
                && value_str.chars().next().unwrap_or(' ') != '-'
            {
                if let Some(target) = sheet.get_cell_mut(row, col) {
                    target.is_valid_value = false;
                }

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

            if let Some(target) = sheet.get_cell_mut(row, col) {
                target.value = value;
                target.is_valid_value = true;
            }

            if !is_recalculate {
                update_cell_children(sheet, row, col);
            }
        }

        return true;
    }

    // Set up formula data for range functions
    if !is_recalculate {
        if let Some(target) = sheet.get_cell_mut(row, col) {
            target.has_formula = true;
            target.formula = Some(cell_ref.to_string());
            target.formula_type = 2;
        }
    }

    // Get range coordinates
    let mut r1 = 0;
    let mut c1 = 0;
    let mut r2 = 0;
    let mut c2 = 0;
    let mut is_range = false;
    extract_parents(
        sheet,
        expr,
        &mut r1,
        &mut c1,
        &mut r2,
        &mut c2,
        &mut is_range,
        2,
    );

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
#[allow(clippy::too_many_arguments)]
pub fn min_range(
    sheet: &mut Sheet,
    r: usize,
    c: usize,
    r1: i32,
    c1: i32,
    r2: i32,
    c2: i32,
    is_recalculate: bool,
) -> bool {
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
    let mut min_value = i32::MAX;
    let mut all_valid = true;
    let mut found_valid = false;

    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    min_value = min(min_value, parent.value);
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
            target.value = min_value;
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

#[allow(clippy::too_many_arguments)]
pub fn max_range(
    sheet: &mut Sheet,
    r: usize,
    c: usize,
    r1: i32,
    c1: i32,
    r2: i32,
    c2: i32,
    is_recalculate: bool,
) -> bool {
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
    let mut max_value = i32::MIN;
    let mut all_valid = true;
    let mut found_valid = false;

    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    max_value = max(max_value, parent.value);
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
            target.value = max_value;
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

#[allow(clippy::too_many_arguments)]
pub fn sum_range(
    sheet: &mut Sheet,
    r: usize,
    c: usize,
    r1: i32,
    c1: i32,
    r2: i32,
    c2: i32,
    is_recalculate: bool,
) -> bool {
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
    let mut all_valid = true;
    let mut sum = 0;
    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    sum += parent.value;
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
        target.is_valid_value = all_valid;
        if all_valid {
            target.value = sum;
        }
    }

    if !is_recalculate {
        update_cell_children(sheet, r, c);
    }

    true
}

#[allow(clippy::too_many_arguments)]
pub fn avg_range(
    sheet: &mut Sheet,
    r: usize,
    c: usize,
    r1: i32,
    c1: i32,
    r2: i32,
    c2: i32,
    is_recalculate: bool,
) -> bool {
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
    let mut sum = 0;
    let mut count = 0;
    let mut all_valid = true;

    for i in r_min..=r_max {
        for j in c_min..=c_max {
            if let Some(parent) = sheet.get_cell(i, j) {
                if parent.is_valid_value {
                    sum += parent.value;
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
            target.value = sum / count;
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

#[allow(clippy::too_many_arguments)]
pub fn stdev_range(
    sheet: &mut Sheet,
    r: usize,
    c: usize,
    r1: i32,
    c1: i32,
    r2: i32,
    c2: i32,
    is_recalculate: bool,
) -> bool {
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
                    values.push(parent.value);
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
        if all_valid && !values.is_empty() {
            // Calculate mean
            let sum: i32 = values.iter().sum();
            let mean: i32 = sum / values.len() as i32;

            // Calculate sum of squared differences
            let mut sum_sq_diff = 0;
            for val in &values {
                let diff = val - mean;
                sum_sq_diff += diff * diff;
            }

            // Calculate standard deviation (integer approximation)
            let variance: f64 = (sum_sq_diff as f64) / (values.len() as f64);
            target.value = variance.sqrt().round() as i32;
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

/// Cleans up the formula-related dependencies for a cell.
///
/// This function removes parent-child relationships when a cell's formula
/// is changed or removed. It:
/// 1. Retrieves the current formula information from the cell
/// 2. Extracts parent cells that the formula references
/// 3. Removes this cell from the child list of all parent cells
/// 4. Resets the formula information in the target cell
///
/// This ensures that when a cell's formula changes, the old dependencies
/// are properly cleaned up before new ones are established.
///
/// # Arguments
///
/// * `sheet` - Mutable reference to the spreadsheet
/// * `row` - Row index of the cell (0-based)
/// * `col` - Column index of the cell (0-based)
///
/// # Examples
///
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::formula::{evaluate_assignment, cleanup_old_formula};
///
/// // Create a sheet and set up a formula
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// evaluate_assignment(&mut sheet, "A1=10", false);
/// evaluate_assignment(&mut sheet, "B1=A1*2", false); // B1 depends on A1
///
/// // Clean up formula in B1 before changing it
/// cleanup_old_formula(&mut sheet, 0, 1); // Row 0, Col 1 = B1
///
/// // Now B1 no longer depends on A1
/// ```
fn cleanup_old_formula(sheet: &mut Sheet, row: usize, col: usize) {
    let has_formula;
    let formula;
    let formula_type;

    // Get formula information
    if let Some(cell) = sheet.get_cell(row, col) {
        has_formula = cell.has_formula;
        formula = cell.formula.clone();
        formula_type = cell.formula_type;
    } else {
        return;
    }

    if has_formula {
        if let Some(formula_str) = formula {
            let mut r1 = 0;
            let mut c1 = 0;
            let mut r2 = 0;
            let mut c2 = 0;
            let mut is_range = false;

            // Extract parent cells from the formula
            let equals_pos = formula_str.find('=').unwrap_or(0);
            let expr = &formula_str[(equals_pos + 1)..].trim();

            extract_parents(
                sheet,
                expr,
                &mut r1,
                &mut c1,
                &mut r2,
                &mut c2,
                &mut is_range,
                formula_type,
            );

            // Remove child dependencies
            if is_range {
                for i in r1..=r2 {
                    for j in c1..=c2 {
                        delete_child(sheet, i as usize, j as usize, row, col);
                    }
                }
            } else if r1 >= 0 && c1 >= 0 {
                delete_child(sheet, r1 as usize, c1 as usize, row, col);

                if (r1 != r2 || c1 != c2) && r2 >= 0 && c2 >= 0 {
                    delete_child(sheet, r2 as usize, c2 as usize, row, col);
                }
            }
        }
    }

    // Reset formula information
    if let Some(cell) = sheet.get_cell_mut(row, col) {
        cell.formula = None;
        cell.formula_type = -1;
        cell.has_formula = false;
    }
}
