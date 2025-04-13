use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub type CellRef = Rc<RefCell<Cell>>;
pub type WeakCellRef = Weak<RefCell<Cell>>;

/// Represents a cell in a spreadsheet
#[derive(Debug)]
pub struct Cell {
    /// The computed numeric value
    pub value: i32,
    /// Row position of the cell
    pub row: i32,
    /// Column position of the cell
    pub col: i32,
    /// Whether the value is valid
    pub is_valid_value: bool,
    /// The formula string, if any
    pub formula: Option<String>,
    /// Whether the cell has a formula
    pub has_formula: bool,
    /// Formula type (-1 for none, otherwise type code)
    pub formula_type: i32,
    /// List of cells that depend on this cell
    pub child_list: Vec<WeakCellRef>,
    /// Used for cycle detection
    pub is_visited: i32,
}

impl Cell {
    /// Create a new cell at the specified position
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

    /// Create a new cell with Rc<RefCell> wrapper for shared ownership
    pub fn new_ref(row: i32, col: i32) -> CellRef {
        Rc::new(RefCell::new(Self::new(row, col)))
    }

    /// Add a child cell that depends on this cell
    pub fn add_child(&mut self, child: &CellRef) {
        // Avoid duplicates by checking if any existing references point to the same cell
        if !self.child_list.iter().any(|c| {
            if let Some(cell) = c.upgrade() {
                Rc::ptr_eq(&cell, child)
            } else {
                false
            }
        }) {
            self.child_list.push(Rc::downgrade(child));
        }
    }

    /// Remove a child cell from dependency list
    pub fn remove_child(&mut self, child: &CellRef) {
        self.child_list.retain(|c| {
            if let Some(cell) = c.upgrade() {
                Rc::ptr_eq(&cell, child) == false
            } else {
                // Also clean up any dangling weak references
                false
            }
        });
    }
}

// Helper functions that match the C API
pub fn make_child(parent: &CellRef, child: &CellRef) {
    parent.borrow_mut().add_child(child);
}

pub fn delete_child(parent: &CellRef, child: &CellRef) {
    parent.borrow_mut().remove_child(child);
}