//! # Cell Module
//! 
//! This module defines the core `Cell` structure and operations for the spreadsheet.
//! 
//! A cell represents a single data point in the spreadsheet with:
//! - A numeric value
//! - Optional formula
//! - Position (row, column)
//! - Cell dependencies tracking
//! 
//! ## Cell Dependencies
//! 
//! Cells can reference other cells in formulas, creating a dependency graph.
//! For example, if `A3=A1+A2`, then A3 depends on A1 and A2.
//! 
//! The `child_list` property tracks which cells depend on this cell, enabling
//! automatic recalculation when a cell's value changes.
//! 
//! ## Example
//! 
//! ```
//! use spreadsheet_core::Cell;
//! use spreadsheet_core::Sheet;
//! use spreadsheet_core::cell::make_child;
//! 
//! // Create a sheet
//! let mut sheet = Sheet::new(10, 10).unwrap();
//! 
//! // Create a dependency: B1 depends on A1
//! make_child(&mut sheet, 0, 0, 0, 1);
//! 
//! // Access A1
//! let cell = sheet.get_cell(0, 0).unwrap();
//! 
//! // Verify B1 is in A1's child list
//! assert!(cell.child_list.contains(&(0, 1)));
//! ```

/// Represents a cell in a spreadsheet
#[derive(Debug, Clone)]
pub struct Cell {
    /// The integer value stored in the cell
    pub value: i32,
    
    /// Zero-based row index (corresponds to 1-indexed display row)
    pub row: i32,
    
    /// Zero-based column index (corresponds to A-based display column)
    pub col: i32,
    
    /// Indicates if the cell contains a valid value
    pub is_valid_value: bool,
    
    /// The formula string if the cell has one
    pub formula: Option<String>,
    
    /// Flag indicating if the cell has a formula
    pub has_formula: bool,
    
    /// Formula type indicator:
    /// - 0: No formula
    /// - 1: Simple assignment (e.g., A1=5)
    /// - 2: Direct reference (e.g., A1=B2)
    /// - 3: Arithmetic operation (e.g., A1=B2+C3)
    /// - 4: Function (e.g., A1=SUM(B1:B5))
    pub formula_type: i32,
    
    /// List of cells that depend on this cell's value
    pub child_list: Vec<(usize, usize)>, // Store indices instead of weak references
    
    /// Used for cycle detection and topological sorting
    /// - 0: Not visited
    /// - 1: Temporarily visited (during traversal)
    /// - 2: Permanently visited
    pub is_visited: i32,
}

impl Cell {
    /// Create a new cell at the specified position
    /// 
    /// # Arguments
    /// 
    /// * `row` - Zero-based row index
    /// * `col` - Zero-based column index
    /// 
    /// # Returns
    /// 
    /// A new Cell with default values
    pub fn new(row: i32, col: i32) -> Self {
        Cell {
            value: 0,
            row,
            col,
            is_valid_value: true,
            formula: None,
            has_formula: false,
            formula_type: -1,
            child_list: Vec::new(),
            is_visited: 0,
        }
    }

    /// Add a child cell that depends on this cell
    /// 
    /// When this cell's value changes, all child cells
    /// will be recalculated.
    /// 
    /// # Arguments
    /// 
    /// * `child_row` - Row index of the child cell
    /// * `child_col` - Column index of the child cell
    pub fn add_child(&mut self, child_row: usize, child_col: usize) {
        // Avoid duplicates
        if !self.child_list.contains(&(child_row, child_col)) {
            self.child_list.push((child_row, child_col));
        }
    }

    /// Remove a child cell from dependency list
    /// 
    /// # Arguments
    /// 
    /// * `child_row` - Row index of the child cell to remove
    /// * `child_col` - Column index of the child cell to remove
    pub fn remove_child(&mut self, child_row: usize, child_col: usize) {
        self.child_list.retain(|&c| c != (child_row, child_col));
    }
}

/// Helper function to establish a parent-child dependency between cells
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `parent_row` - Row index of the parent cell
/// * `parent_col` - Column index of the parent cell
/// * `child_row` - Row index of the child cell
/// * `child_col` - Column index of the child cell
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::cell::make_child;
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// // B1 depends on A1
/// make_child(&mut sheet, 0, 0, 0, 1); 
/// ```
pub fn make_child(
    sheet: &mut crate::sheet::Sheet,
    parent_row: usize,
    parent_col: usize,
    child_row: usize,
    child_col: usize,
) {
    if let Some(parent) = sheet.get_cell_mut(parent_row, parent_col) {
        parent.add_child(child_row, child_col);
    }
}

/// Helper function to remove a parent-child dependency between cells
/// 
/// # Arguments
/// 
/// * `sheet` - Mutable reference to the spreadsheet
/// * `parent_row` - Row index of the parent cell
/// * `parent_col` - Column index of the parent cell
/// * `child_row` - Row index of the child cell
/// * `child_col` - Column index of the child cell
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::cell::{make_child, delete_child};
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// // B1 depends on A1
/// make_child(&mut sheet, 0, 0, 0, 1);
/// // Remove the dependency
/// delete_child(&mut sheet, 0, 0, 0, 1);
/// ```
pub fn delete_child(
    sheet: &mut crate::sheet::Sheet,
    parent_row: usize,
    parent_col: usize,
    child_row: usize,
    child_col: usize,
) {
    if let Some(parent) = sheet.get_cell_mut(parent_row, parent_col) {
        parent.remove_child(child_row, child_col);
    }
}
