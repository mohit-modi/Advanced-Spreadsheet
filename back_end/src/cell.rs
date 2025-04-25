#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Integer(i32),
    Float(f64),
    String(String), // Add String variant
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationRule {
    None,
    Integer,
    Float,
    String,          // Add String validation rule
    Range(f64, f64), // min, max range
}

/// Represents a cell in a spreadsheet
#[derive(Debug, Clone)]
pub struct Cell {
    pub value: CellValue,
    pub row: i32,
    pub col: i32,
    pub is_valid_value: bool,
    pub is_invalid_due_to_validation: bool,
    pub formula: Option<String>,
    pub has_formula: bool,
    pub formula_type: i32,
    pub child_list: Vec<(usize, usize)>, // Store indices instead of weak references
    pub is_visited: i32,
    pub validation_rule: ValidationRule,
}

impl Cell {
    /// Create a new cell at the specified position
    pub fn new(row: i32, col: i32) -> Self {
        Cell {
            value: CellValue::Integer(0), // Initialize as integer with value 0
            row,
            col,
            is_valid_value: true,
            is_invalid_due_to_validation: false,
            formula: None,
            has_formula: false,
            formula_type: -1,
            child_list: Vec::new(),
            is_visited: 0,
            validation_rule: ValidationRule::None,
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

    /// Get the cell value as f64, regardless of internal type
    pub fn value_as_f64(&self) -> f64 {
        match &self.value {
            CellValue::Integer(i) => *i as f64,
            CellValue::Float(f) => *f,
            CellValue::String(_) => 0.0, // Strings convert to 0.0
        }
    }

    /// Get the cell value as i32, regardless of internal type (truncates floats)
    pub fn value_as_i32(&self) -> i32 {
        match &self.value {
            CellValue::Integer(i) => *i,
            CellValue::Float(f) => *f as i32,
            CellValue::String(_) => 0, // Strings convert to 0
        }
    }

    /// Check if the cell value is an integer
    pub fn is_integer(&self) -> bool {
        matches!(&self.value, CellValue::Integer(_))
    }

    /// Check if the cell value is a string
    pub fn is_string(&self) -> bool {
        matches!(&self.value, CellValue::String(_))
    }

    /// Check if value passes validation rules
    pub fn validate_value(&self, value: &CellValue) -> bool {
        match &self.validation_rule {
            ValidationRule::None => true,
            ValidationRule::Integer => matches!(value, CellValue::Integer(_)),
            ValidationRule::Float => matches!(value, CellValue::Float(_)),
            ValidationRule::String => matches!(value, CellValue::String(_)),
            ValidationRule::Range(min, max) => {
                let val = match value {
                    CellValue::Integer(i) => *i as f64,
                    CellValue::Float(f) => *f,
                    CellValue::String(_) => return false, // Strings can't be in numeric range
                };
                val >= *min && val <= *max
            }
        }
    }

    /// Get display representation of cell value
    pub fn display_value(&self) -> String {
        match &self.value {
            CellValue::Integer(i) => i.to_string(),
            CellValue::Float(f) => {
                // Format float with up to 6 decimal places, removing trailing zeros
                let formatted = format!("{:.6}", f);
                formatted
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            }
            CellValue::String(s) => format!("\"{}\"", s), // Display strings with quotes
        }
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
