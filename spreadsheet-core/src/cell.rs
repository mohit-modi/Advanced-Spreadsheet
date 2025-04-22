/// Represents a cell in a spreadsheet
#[derive(Debug, Clone)]
pub struct Cell {
    pub value: i32,
    pub row: i32,
    pub col: i32,
    pub is_valid_value: bool,
    pub formula: Option<String>,
    pub has_formula: bool,
    pub formula_type: i32,
    pub child_list: Vec<(usize, usize)>, // Store indices instead of weak references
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

    /// Add a child cell that depends on this cell
    pub fn add_child(&mut self, child_row: usize, child_col: usize) {
        // Avoid duplicates
        if !self.child_list.contains(&(child_row, child_col)) {
            self.child_list.push((child_row, child_col));
        }
    }

    /// Remove a child cell from dependency list
    pub fn remove_child(&mut self, child_row: usize, child_col: usize) {
        self.child_list.retain(|&c| c != (child_row, child_col));
    }
}

// Helper functions that match the C API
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
