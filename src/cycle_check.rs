use std::rc::Rc;
use std::cell::RefCell;
use std::cmp::{min, max};
use crate::sheet::Sheet;
use crate::utils::{CellRef, Node, Queue, create_queue, enqueue, dequeue, is_queue_empty, free_queue};

// Check for cycles in the dependency graph
pub fn check_for_cycle(
    sheet: &Sheet, 
    r: usize, c: usize,
    r1: i32, c1: i32, 
    r2: i32, c2: i32, 
    is_range: bool
) -> bool {
    let mut queue = create_queue();
    
    // Mark the starting cell as visited
    {
        let cell = sheet.get_cell(r, c).unwrap();
        let mut cell_mut = cell.borrow_mut();
        cell_mut.is_visited = 1;  // Use 1 instead of true (i32 vs bool)
    }
    
    // Add the starting cell to the queue
    if let Some(cell) = sheet.get_cell(r, c) {
        enqueue(&mut queue, Rc::clone(cell));
    } else {
        return false;
    }

    // BFS traversal
    while !is_queue_empty(&queue) {
        if let Some(cell_ref) = dequeue(&mut queue) {
            let cell = cell_ref.borrow();
            
            // Check if current cell is within the range we're checking
            if is_range {
                if cell.row as i32 >= r1 && cell.row as i32 <= r2 && 
                   cell.col as i32 >= c1 && cell.col as i32 <= c2 {
                    bfs_restore(sheet, r, c);
                    return true;  // Cycle detected
                }
            } else {
                if (cell.row as i32 == r1 && cell.col as i32 == c1) || 
                   (cell.row as i32 == r2 && cell.col as i32 == c2) {
                    bfs_restore(sheet, r, c);
                    return true;  // Cycle detected
                }
            }
            
            // Traverse children
            if let Some(ref child_list) = cell.child_list {
                let mut current = child_list;
                while let Some(ref node) = current {
                    let child = &node.cell;
                    let is_visited = child.borrow().is_visited;
                    
                    if is_visited == 0 {  // Compare with 0, not false
                        // Mark as visited
                        child.borrow_mut().is_visited = 1;  // Set to 1, not true
                        enqueue(&mut queue, Rc::clone(child));
                    }
                    
                    // Move to next node in linked list
                    current = match &node.next {
                        Some(next) => next,
                        None => break
                    };
                }
            }
        }
    }
    
    bfs_restore(sheet, r, c);
    false  // No cycle detected
}

// Reset visited flags after traversal
pub fn bfs_restore(sheet: &Sheet, r: usize, c: usize) {
    let mut queue = create_queue();
    
    if let Some(cell) = sheet.get_cell(r, c) {
        enqueue(&mut queue, Rc::clone(cell));
    } else {
        return;
    }
    
    while !is_queue_empty(&queue) {
        if let Some(cell_ref) = dequeue(&mut queue) {
            // Reset visited flag
            cell_ref.borrow_mut().is_visited = 0;  // Use 0 instead of false
            
            // Add all visited children to queue
            if let Some(ref child_list) = cell_ref.borrow().child_list {
                let mut current = child_list;
                while let Some(ref node) = current {
                    let child = &node.cell;
                    if child.borrow().is_visited == 1 {  // Compare with 1, not true
                        enqueue(&mut queue, Rc::clone(child));
                    }
                    
                    // Move to next node in linked list
                    current = match &node.next {
                        Some(next) => next,
                        None => break
                    };
                }
            }
        }
    }
}

// Extract cell range from expression
pub fn extract_range(expr: &str, r1: &mut i32, c1: &mut i32, r2: &mut i32, c2: &mut i32) {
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
        if c.is_whitespace() || c == ':' || c == '+' || c == '*' || c == '-' || c == '/' || c.is_digit(10) {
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

// Extract argument from SLEEP function
pub fn extract_sleep_arg(expr: &str, r1: &mut i32, c1: &mut i32, r2: &mut i32, c2: &mut i32) {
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

// Validate formula by checking for cycles
pub fn is_valid_formula(sheet: &Sheet, cell: &CellRef, expr: &str, formula_type: i32) -> bool {
    let cell_row = cell.borrow().row;
    let cell_col = cell.borrow().col;
    
    if formula_type == 2 {
        let mut r1 = 0;
        let mut c1 = 0;
        let mut r2 = 0;
        let mut c2 = 0;
        
        if expr.starts_with("MIN(") || expr.starts_with("MAX(") ||
           expr.starts_with("AVG(") || expr.starts_with("SUM(") {
            extract_range(&expr[4..], &mut r1, &mut c1, &mut r2, &mut c2);
            // Convert i32 to usize safely
            let cell_row_usize = cell_row as usize;  
            let cell_col_usize = cell_col as usize;
            return if r1 >= 0 && c1 >= 0 && r2 >= 0 && c2 >= 0 {
                !check_for_cycle(sheet, cell_row_usize, cell_col_usize, r1, c1, r2, c2, true)
            } else {
                true // No cycle if invalid negative indices
            };
        } else if expr.starts_with("STDEV(") {
            extract_range(&expr[6..], &mut r1, &mut c1, &mut r2, &mut c2);
            // Convert i32 to usize safely
            let cell_row_usize = cell_row as usize;  
            let cell_col_usize = cell_col as usize;
            return if r1 >= 0 && c1 >= 0 && r2 >= 0 && c2 >= 0 {
                !check_for_cycle(sheet, cell_row_usize, cell_col_usize, r1, c1, r2, c2, true)
            } else {
                true // No cycle if invalid negative indices
            };
        } else if expr.starts_with("SLEEP(") {
            extract_sleep_arg(&expr[6..], &mut r1, &mut c1, &mut r2, &mut c2);
            if r1 == -1 {
                return true;
            } else {
                // Convert i32 to usize safely
                let cell_row_usize = cell_row as usize;  
                let cell_col_usize = cell_col as usize;
                return if r1 >= 0 && c1 >= 0 && r2 >= 0 && c2 >= 0 {
                    !check_for_cycle(sheet, cell_row_usize, cell_col_usize, r1, c1, r2, c2, false)
                } else {
                    true // No cycle if invalid negative indices
                };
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
            // Convert i32 to usize safely
            let cell_row_usize = cell_row as usize;  
            let cell_col_usize = cell_col as usize;
            return if r1 >= 0 && c1 >= 0 && r2 >= 0 && c2 >= 0 {
                !check_for_cycle(sheet, cell_row_usize, cell_col_usize, r1, c1, r2, c2, false)
            } else {
                true // No cycle if invalid negative indices
            };
        }
    }
    
    true
}

// Extract parent cells from expression
pub fn extract_parents(sheet: &Sheet, expr: &str, r1: &mut i32, c1: &mut i32, r2: &mut i32, c2: &mut i32, is_range: &mut bool, formula_type: i32) {
    if formula_type == 2 {
        if expr.starts_with("MIN(") || expr.starts_with("MAX(") ||
           expr.starts_with("AVG(") || expr.starts_with("SUM(") {
            extract_range(&expr[4..], r1, c1, r2, c2);
            *is_range = true;
        } else if expr.starts_with("STDEV(") {
            extract_range(&expr[6..], r1, c1, r2, c2);
            *is_range = true;
        } else if expr.starts_with("SLEEP(") {
            extract_sleep_arg(&expr[6..], r1, c1, r2, c2);
            *is_range = false;
        }
    } else if formula_type == 1 || formula_type == 0 {
        extract_range(expr, r1, c1, r2, c2);
        *is_range = false;
    }
}