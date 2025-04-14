use std::rc::Rc;
use std::cell::RefCell;
use std::thread::sleep;
use std::time::Duration;
use std::cmp::{min, max};

use crate::sheet::Sheet;
use crate::cell::{Cell, CellRef};
use crate::utils::{create_stack, push, pop, is_stack_empty, free_stack};
use crate::cycle_check::{extract_range, extract_sleep_arg, extract_parents, is_valid_formula, bfs_restore};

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
    free_stack(&mut stack);
}

// Reevaluate a cell based on its formula
pub fn reevaluate_cell(sheet: &Sheet, cell: &CellRef) {
    let cell_ref = cell.borrow();
    
    if cell_ref.has_formula {
        if let Some(formula) = &cell_ref.formula {
            match cell_ref.formula_type {
                1 => evaluate_arithmetic(sheet, formula, true),
                2 => evaluate_function(sheet, formula, true),
                _ => evaluate_assignment(sheet, formula, true),
            }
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
    if expr.starts_with(|c| c.is_ascii_alphabetic()) {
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
        let mut value = expr.parse::<i32>().unwrap_or(0);
        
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
    // Similar implementation to C version
    // This would be a longer function with parsing for operators and operands
    true
}

// Evaluate functions like SUM, MIN, MAX, etc.
pub fn evaluate_function(sheet: &Sheet, cell_ref: &str, is_recalculate: bool) -> bool {
    // Similar implementation to C version
    // This would handle the various function types
    true
}

// Helper function to set up cell dependencies
fn make_child(sheet: &Sheet, parent: &CellRef, child: &CellRef) {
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

// For MIN, MAX, SUM, AVG functions, implement range-based operations
pub fn min_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    // Implementation for MIN function
    true
}

pub fn max_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    // Implementation for MAX function
    true
}

pub fn sum_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    // Implementation for SUM function
    true
}

pub fn avg_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    // Implementation for AVG function
    true
}

pub fn stdev_range(sheet: &Sheet, r: usize, c: usize, r1: i32, c1: i32, r2: i32, c2: i32, is_recalculate: bool) -> bool {
    // Implementation for STDEV function
    true
}