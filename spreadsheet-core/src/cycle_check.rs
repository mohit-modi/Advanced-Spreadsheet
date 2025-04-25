//! # Cycle Check Module
//! 
//! This module provides functions for detecting and preventing circular references
//! in cell dependencies.
//! 
//! Circular references occur when a chain of cell references forms a loop,
//! such as A1 depending on B1, which depends on C1, which depends back on A1.
//! Such cycles would cause infinite recursion during formula evaluation.
//! 
//! The module uses breadth-first search (BFS) algorithm to:
//! - Detect cycles in the dependency graph
//! - Extract parent cells from formulas
//! - Validate formulas before accepting them
//! 
//! ## Example
//! 
//! ```
//! use spreadsheet_core::Sheet;
//! use spreadsheet_core::formula::evaluate_assignment;
//! use spreadsheet_core::cycle_check::check_for_cycle;
//! 
//! let mut sheet = Sheet::new(10, 10).unwrap();
//! 
//! // Set up A1 = 5
//! evaluate_assignment(&mut sheet, "A1=5", false);
//! 
//! // Set up B1 = A1, no cycle
//! evaluate_assignment(&mut sheet, "B1=A1", false);
//! 
//! // Check if C1=B1 would create a cycle (it wouldn't)
//! let has_cycle = check_for_cycle(&mut sheet, 0, 2, 0, 1, 0, 1, false);
//! assert_eq!(has_cycle, false);
//! 
//! // But if we tried B1=C1 after C1=B1, it would create a cycle
//! ```

use crate::sheet::Sheet;
use crate::utils::{create_queue, dequeue, enqueue, is_queue_empty};

/// Check for cycles in the dependency graph
///
/// Uses breadth-first search to detect if adding a relationship between
/// cells would create a circular reference.
///
/// # Arguments
///
/// * `sheet` - Mutable reference to the spreadsheet
/// * `r` - Row index of the cell being modified
/// * `c` - Column index of the cell being modified
/// * `r1` - Row index of the first cell being referenced
/// * `c1` - Column index of the first cell being referenced
/// * `r2` - Row index of the second cell being referenced (for ranges)
/// * `c2` - Column index of the second cell being referenced (for ranges)
/// * `is_range` - Whether the reference is to a range (e.g., A1:B5)
///
/// # Returns
///
/// * `true` if adding this relationship would create a cycle
/// * `false` if no cycle would be created
///
/// # Examples
///
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::cycle_check::check_for_cycle;
///
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// // Check if making A1 depend on A2 would create a cycle
/// let has_cycle = check_for_cycle(&mut sheet, 0, 0, 1, 0, 1, 0, false);
/// assert_eq!(has_cycle, false);
/// ```
#[allow(clippy::too_many_arguments)]
pub fn check_for_cycle(
    sheet: &mut Sheet,
    r: usize,
    c: usize,
    r1: i32,
    c1: i32,
    r2: i32,
    c2: i32,
    is_range: bool,
) -> bool {
    let mut queue = create_queue();

    // Mark the starting cell as visited
    if let Some(cell) = sheet.get_cell_mut(r, c) {
        cell.is_visited = 1;
    } else {
        return false;
    }

    // Add the starting cell to the queue
    enqueue(&mut queue, (r, c));

    // BFS traversal
    while !is_queue_empty(&queue) {
        if let Some((curr_row, curr_col)) = dequeue(&mut queue) {
            // Get the current cell info and check for cycles
            let (in_range, children) = if let Some(curr_cell) = sheet.get_cell(curr_row, curr_col) {
                // Check if we've found a cycle
                let cycle_detected = if is_range {
                    curr_cell.row >= r1
                        && curr_cell.row <= r2
                        && curr_cell.col >= c1
                        && curr_cell.col <= c2
                } else {
                    (curr_cell.row == r1 && curr_cell.col == c1)
                        || (curr_cell.row == r2 && curr_cell.col == c2)
                };

                // Return both values as a tuple
                (cycle_detected, curr_cell.child_list.clone())
            } else {
                // If cell doesn't exist, no cycle is possible
                (false, Vec::new())
            };

            // Check if we've found a cycle
            if in_range {
                bfs_restore(sheet, r, c);
                return true; // Cycle detected
            }

            // Process each child
            for (child_row, child_col) in children {
                let is_visited = if let Some(cell) = sheet.get_cell(child_row, child_col) {
                    cell.is_visited
                } else {
                    continue;
                };

                if is_visited == 0 {
                    if let Some(cell) = sheet.get_cell_mut(child_row, child_col) {
                        cell.is_visited = 1;
                    }
                    enqueue(&mut queue, (child_row, child_col));
                }
            }
        }
    }

    bfs_restore(sheet, r, c);
    false // No cycle detected
}

/// Restore the visited state of cells after cycle detection
///
/// After performing BFS for cycle detection, this function resets the
/// visited flags of all cells to prepare for future operations.
///
/// # Arguments
///
/// * `sheet` - Mutable reference to the spreadsheet
/// * `r` - Row index of the starting cell
/// * `c` - Column index of the starting cell
pub fn bfs_restore(sheet: &mut Sheet, r: usize, c: usize) {
    let mut queue = create_queue();

    // Initialize with first cell
    if let Some(cell) = sheet.get_cell_mut(r, c) {
        cell.is_visited = 0;
    } else {
        return;
    }

    enqueue(&mut queue, (r, c));

    // Reset all visited flags
    while !is_queue_empty(&queue) {
        if let Some((curr_row, curr_col)) = dequeue(&mut queue) {
            // Get children before we modify the current cell
            let children = if let Some(cell) = sheet.get_cell(curr_row, curr_col) {
                cell.child_list.clone()
            } else {
                continue;
            };

            // Process each child
            for (child_row, child_col) in children {
                let needs_reset = if let Some(cell) = sheet.get_cell(child_row, child_col) {
                    cell.is_visited == 1
                } else {
                    false
                };

                if needs_reset {
                    if let Some(cell) = sheet.get_cell_mut(child_row, child_col) {
                        cell.is_visited = 0;
                    }
                    enqueue(&mut queue, (child_row, child_col));
                }
            }
        }
    }
}

/// Extract cell range from expression
///
/// Parses expressions like "SUM(A1:B5)" to extract the range coordinates.
///
/// # Arguments
///
/// * `expr` - The formula expression
/// * `r1` - Output parameter for starting row
/// * `c1` - Output parameter for starting column
/// * `r2` - Output parameter for ending row
/// * `c2` - Output parameter for ending column
///
/// # Examples
///
/// ```
/// use spreadsheet_core::cycle_check::extract_range;
///
/// let mut r1 = 0;
/// let mut c1 = 0;
/// let mut r2 = 0;
/// let mut c2 = 0;
/// extract_range("SUM(A1:B5)", &mut r1, &mut c1, &mut r2, &mut c2);
/// assert_eq!(r1, 0); // A1's row (0-indexed)
/// assert_eq!(c1, 0); // A1's column
/// assert_eq!(r2, 4); // B5's row
/// assert_eq!(c2, 1); // B5's column
/// ```
pub fn extract_range(expr: &str, r1: &mut i32, c1: &mut i32, r2: &mut i32, c2: &mut i32) {
    // This function operates only on strings, not cells, so no changes needed
    let mut chars = expr.trim().chars().peekable();
    let mut cell_ref = String::new();

    // Skip spaces
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }

    // Extract first cell
    if let Some(c) = chars.peek() {
        if c.is_alphabetic() {
            // Build cell reference
            while let Some(&c) = chars.peek() {
                if c.is_alphanumeric() {
                    cell_ref.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            // Parse the cell reference
            if let Some((row, col)) = Sheet::parse_cell_ref(&cell_ref) {
                *r1 = row as i32;
                *c1 = col as i32;
                *r2 = *r1;
                *c2 = *c1;
            }
        } else {
            *r1 = -1;
            *c1 = -1;
        }
    }

    // Skip spaces, colon, operators, digits
    while let Some(&c) = chars.peek() {
        if c.is_whitespace()
            || c == ':'
            || c == '+'
            || c == '*'
            || c == '-'
            || c == '/'
            || c.is_ascii_digit()
        {
            chars.next();
        } else {
            break;
        }
    }

    // Extract second cell
    cell_ref.clear();
    if let Some(c) = chars.peek() {
        if c.is_alphabetic() {
            while let Some(&c) = chars.peek() {
                if c.is_alphanumeric() {
                    cell_ref.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            if let Some((row, col)) = Sheet::parse_cell_ref(&cell_ref) {
                *r2 = row as i32;
                *c2 = col as i32;
                if *r1 == -1 {
                    *r1 = *r2;
                    *c1 = *c2;
                }
            }
        }
    }
}

/// Extract argument from SLEEP function
///
/// Parses expressions like "SLEEP(500)" to extract the sleep duration.
///
/// # Arguments
///
/// * `expr` - The sleep function expression
/// * `r1` - Output parameter (unused for SLEEP)
/// * `c1` - Output parameter (unused for SLEEP)
/// * `r2` - Output parameter (unused for SLEEP)
/// * `c2` - Output parameter (unused for SLEEP)
pub fn extract_sleep_arg(expr: &str, r1: &mut i32, c1: &mut i32, r2: &mut i32, c2: &mut i32) {
    // This function operates only on strings
    let mut chars = expr.trim().chars().peekable();
    let mut cell_ref = String::new();

    // Skip spaces
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }

    // Extract argument (cell reference or number)
    if let Some(c) = chars.peek() {
        if c.is_alphabetic() {
            // Build cell reference
            while let Some(&c) = chars.peek() {
                if c.is_alphanumeric() {
                    cell_ref.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            // Parse the cell reference
            if let Some((row, col)) = Sheet::parse_cell_ref(&cell_ref) {
                *r1 = row as i32;
                *c1 = col as i32;
                *r2 = *r1;
                *c2 = *c1;
            }
        } else {
            *r1 = -1;
            *c1 = -1;
            *r2 = -1;
            *c2 = -1;
        }
    }
}

/// Validate formula by checking for cycles
///
/// Checks if adding a formula would create a circular reference.
///
/// # Arguments
///
/// * `sheet` - Mutable reference to the spreadsheet
/// * `row` - Row index of the cell being modified
/// * `col` - Column index of the cell being modified
/// * `formula_type` - The type of formula (1-4)
/// * `expr` - The formula expression
///
/// # Returns
///
/// * `true` if the formula is valid (no cycles)
/// * `false` if adding this formula would create a cycle
pub fn is_valid_formula(
    sheet: &mut Sheet,
    row: usize,
    col: usize,
    expr: &str,
    formula_type: i32,
) -> bool {
    if formula_type == 2 {
        let mut r1 = 0;
        let mut c1 = 0;
        let mut r2 = 0;
        let mut c2 = 0;

        if expr.starts_with("MIN(")
            || expr.starts_with("MAX(")
            || expr.starts_with("AVG(")
            || expr.starts_with("SUM(")
        {
            extract_range(&expr[4..], &mut r1, &mut c1, &mut r2, &mut c2);
            return !check_for_cycle(sheet, row, col, r1, c1, r2, c2, true);
        } else if let Some(stripped) = expr.strip_prefix("STDEV(") {
            extract_range(stripped, &mut r1, &mut c1, &mut r2, &mut c2);
            return !check_for_cycle(sheet, row, col, r1, c1, r2, c2, true);
        } else if let Some(stripped) = expr.strip_prefix("SLEEP(") {
            extract_sleep_arg(stripped, &mut r1, &mut c1, &mut r2, &mut c2);
            if r1 == -1 {
                return true;
            } else {
                return !check_for_cycle(sheet, row, col, r1, c1, r2, c2, false);
            }
        }
    } else if formula_type == 1 || formula_type == 0 {
        let mut r1 = 0;
        let mut c1 = 0;
        let mut r2 = 0;
        let mut c2 = 0;

        extract_range(expr, &mut r1, &mut c1, &mut r2, &mut c2);
        if r1 == -1 {
            return true;
        } else {
            return !check_for_cycle(sheet, row, col, r1, c1, r2, c2, false);
        }
    }

    true
}

/// Extract parent cells from expression
///
/// Identifies which cells are referenced in a formula expression.
///
/// # Arguments
///
/// * `sheet` - Mutable reference to the spreadsheet
/// * `row` - Row index of the cell being modified
/// * `col` - Column index of the cell being modified
/// * `formula_type` - The type of formula (1-4)
/// * `expr` - The formula expression
/// * `is_recalculate` - Whether this is a recalculation
///
/// This function creates parent-child relationships between cells.
#[allow(clippy::too_many_arguments)]
pub fn extract_parents(
    _sheet: &Sheet,
    expr: &str,
    r1: &mut i32,
    c1: &mut i32,
    r2: &mut i32,
    c2: &mut i32,
    is_range: &mut bool,
    formula_type: i32,
) {
    if formula_type == 2 {
        if expr.starts_with("MIN(")
            || expr.starts_with("MAX(")
            || expr.starts_with("AVG(")
            || expr.starts_with("SUM(")
        {
            extract_range(&expr[4..], r1, c1, r2, c2);
            *is_range = true;
        } else if let Some(stripped) = expr.strip_prefix("STDEV(") {
            extract_range(stripped, r1, c1, r2, c2);
            *is_range = true;
        } else if let Some(stripped) = expr.strip_prefix("SLEEP(") {
            extract_sleep_arg(stripped, r1, c1, r2, c2);
            *is_range = false;
        }
    } else if formula_type == 1 || formula_type == 0 {
        extract_range(expr, r1, c1, r2, c2);
        *is_range = false;
    }
}
