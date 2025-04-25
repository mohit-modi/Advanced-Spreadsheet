use crate::cell::{Cell, CellValue};
use std::collections::HashMap;

const MAX_VIEW_ROWS: usize = 10;
const MAX_VIEW_COLS: usize = 10;
const MAX_CELL_REF_LEN: usize = 6; // Supports up to ZZZ999

#[derive(Clone)]
pub struct NamedRange {
    pub r1: usize,
    pub c1: usize,
    pub r2: usize,
    pub c2: usize,
}

#[derive(Clone)]
pub struct Sheet {
    cells: Vec<Vec<Cell>>, // Direct ownership of cells
    rows: usize,
    cols: usize,
    view_row: usize,
    view_col: usize,
    output_enabled: bool,
    named_ranges: HashMap<String, NamedRange>,
}

impl Sheet {
    /// Create a new sheet with the specified dimensions
    pub fn new(rows: usize, cols: usize) -> Option<Self> {
        // Check constraints: 1 <= rows <= 999 and 1 <= cols <= 18,278
        if !(1..=999).contains(&rows) || !(1..=18278).contains(&cols) {
            return None;
        }

        let mut cells = Vec::with_capacity(rows);
        for r in 0..rows {
            let mut row = Vec::with_capacity(cols);
            for c in 0..cols {
                row.push(Cell::new(r as i32, c as i32));
            }
            cells.push(row);
        }

        Some(Sheet {
            cells,
            rows,
            cols,
            view_row: 0,
            view_col: 0,
            output_enabled: true,
            named_ranges: HashMap::new(),
        })
    }

    /// Display the current viewport of the sheet
    pub fn view(&self) {
        // Check if output is enabled
        if !self.output_enabled {
            return;
        }

        // Print column headers
        print!("          ");
        for c in self.view_col..(self.view_col + MAX_VIEW_COLS) {
            if c >= self.cols {
                break;
            }

            // Format column headers based on size
            if c < 26 {
                print!("{:<10}", (b'A' + c as u8) as char);
            } else if c < 26 + 26 * 26 {
                let first = (b'A' + ((c - 26) / 26) as u8) as char;
                let second = (b'A' + (c % 26) as u8) as char;
                print!("{}{:<8}", first, second);
            } else {
                let first = (b'A' + ((c - 26 - (26 * 26)) / (26 * 26)) as u8) as char;
                let second = (b'A' + ((c - 26) % (26 * 26) / 26) as u8) as char;
                let third = (b'A' + (c % 26) as u8) as char;
                print!("{}{}{:<8}", first, second, third);
            }
        }
        println!();

        // Print cell values
        for r in self.view_row..(self.view_row + MAX_VIEW_ROWS) {
            if r >= self.rows {
                break;
            }
            print!("{:<10}", r + 1);
            for c in self.view_col..(self.view_col + MAX_VIEW_COLS) {
                if c >= self.cols {
                    break;
                }
                let cell = &self.cells[r][c];
                if !cell.is_valid_value || cell.is_invalid_due_to_validation {
                    print!("ERR       ");
                } else {
                    // Display value according to type
                    match &cell.value {
                        CellValue::Integer(i) => print!("{:<10}", i),
                        CellValue::Float(f) => print!("{:<10.2}", f), // Format float with 2 decimal places
                        CellValue::String(s) => {
                            // For strings, limit length if needed without quotes
                            let display = if s.len() > 8 {
                                format!("{}...", &s[0..5])
                            } else {
                                s.clone()
                            };
                            print!("{:<10}", display);
                        }
                    }
                }
            }
            println!();
        }

        // print formula of cells which have some formula line by line in format A1: {formula}
        // for r in self.view_row..(self.view_row + MAX_VIEW_ROWS) {
        //     if r >= self.rows {
        //         break;
        //     }
        //     for c in self.view_col..(self.view_col + MAX_VIEW_COLS) {
        //         if c >= self.cols {
        //             break;
        //         }

        //         let cell = &self.cells[r][c];
        //         if cell.has_formula {
        //             print!("{}{}: {:?}\n", (b'A' + c as u8) as char, r + 1, cell.formula);
        //         }
        //     }
        // }

        // print named ranges
        // println!("Named Ranges:");
        // for (name, range) in &self.named_ranges {
        //     println!("{}: {}{}:{}{}", name, (b'A' + range.c1 as u8) as char, range.r1 + 1, (b'A' + range.c2 as u8) as char, range.r2 + 1);
        // }
        // println!();
    }

    /// Scroll the viewport in the specified direction
    pub fn scroll(&mut self, direction: char) {
        const SCROLL_STEP: usize = 10;
        match direction.to_ascii_lowercase() {
            'w' => {
                // Up
                self.view_row = if self.view_row >= SCROLL_STEP {
                    self.view_row - SCROLL_STEP
                } else {
                    0
                };
            }
            's' => {
                // Down
                self.view_row =
                    if self.view_row + SCROLL_STEP < self.rows.saturating_sub(MAX_VIEW_ROWS) {
                        self.view_row + SCROLL_STEP
                    } else {
                        self.rows.saturating_sub(MAX_VIEW_ROWS)
                    };
            }
            'a' => {
                // Left
                self.view_col = if self.view_col >= SCROLL_STEP {
                    self.view_col - SCROLL_STEP
                } else {
                    0
                };
            }
            'd' => {
                // Right
                self.view_col =
                    if self.view_col + SCROLL_STEP < self.cols.saturating_sub(MAX_VIEW_COLS) {
                        self.view_col + SCROLL_STEP
                    } else {
                        self.cols.saturating_sub(MAX_VIEW_COLS)
                    };
            }
            _ => {}
        }
    }

    /// Scroll the viewport to center on the specified cell
    pub fn scroll_to_cell(&mut self, cell_ref: &str) -> bool {
        if let Some((row, col)) = Sheet::parse_cell_ref(cell_ref) {
            if row < self.rows && col < self.cols {
                self.view_row = row;
                self.view_col = col;
                return true;
            }
        }
        false
    }

    /// Get an immutable reference to a cell by its coordinates
    pub fn get_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        if row < self.rows && col < self.cols {
            Some(&self.cells[row][col])
        } else {
            None
        }
    }

    /// Get a mutable reference to a cell by its coordinates
    pub fn get_cell_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        if row < self.rows && col < self.cols {
            Some(&mut self.cells[row][col])
        } else {
            None
        }
    }

    /// Get a reference to a cell by its cell reference (e.g., "A1")
    pub fn get_cell_by_ref(&self, cell_ref: &str) -> Option<&Cell> {
        if let Some((row, col)) = Self::parse_cell_ref(cell_ref) {
            self.get_cell(row, col)
        } else {
            None
        }
    }

    /// Convert column letters (A-ZZZ) to 0-based index
    pub fn col_ref_to_index(col_ref: &str) -> Option<usize> {
        let mut index = 0;
        for c in col_ref.chars() {
            if !c.is_ascii_alphabetic() {
                return None;
            }
            index = index * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1);
        }
        Some(index - 1) // Convert to 0-based
    }

    /// Parse a cell reference (e.g., "A1") into row and column indices
    pub fn parse_cell_ref(cell_ref: &str) -> Option<(usize, usize)> {
        let cell_ref = cell_ref.trim();

        // Find the boundary between letters and numbers
        let split_idx = cell_ref.chars().position(|c| c.is_ascii_digit())?;

        if split_idx == 0 || split_idx > MAX_CELL_REF_LEN {
            return None;
        }

        let (col_part, row_part) = cell_ref.split_at(split_idx);

        // Parse row and column
        let row_num = row_part.parse::<usize>().ok()?;
        if row_num < 1 {
            return None;
        }

        let col = Self::col_ref_to_index(col_part)?;

        Some((row_num - 1, col)) // Convert to 0-based
    }

    pub fn get_view_row(&self) -> usize {
        self.view_row
    }

    pub fn get_view_col(&self) -> usize {
        self.view_col
    }

    // Named range methods
    pub fn add_named_range(
        &mut self,
        name: &str,
        r1: usize,
        c1: usize,
        r2: usize,
        c2: usize,
    ) -> bool {
        if r1 >= self.rows || r2 >= self.rows || c1 >= self.cols || c2 >= self.cols {
            return false;
        }

        self.named_ranges
            .insert(name.to_string(), NamedRange { r1, c1, r2, c2 });
        true
    }

    pub fn get_named_range(&self, name: &str) -> Option<&NamedRange> {
        self.named_ranges.get(name)
    }

    pub fn has_named_range(&self, name: &str) -> bool {
        self.named_ranges.contains_key(name)
    }
    pub fn get_dimensions(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }
}

// Functions that match the C API for compatibility
pub fn create_sheet(rows: usize, cols: usize) -> Option<Sheet> {
    Sheet::new(rows, cols)
}

pub fn view_sheet(sheet: &Sheet, output_enabled: bool) {
    if output_enabled {
        sheet.view();
    }
}

pub fn scroll_viewport(sheet: &mut Sheet, direction: char) {
    sheet.scroll(direction);
}

pub fn scroll_to_cell(sheet: &mut Sheet, cell_ref: &str) -> bool {
    sheet.scroll_to_cell(cell_ref)
}

pub fn col_ref_to_index(ref_str: &str) -> Option<usize> {
    Sheet::col_ref_to_index(ref_str)
}

pub fn parse_cell_ref(ref_str: &str) -> Option<(usize, usize)> {
    Sheet::parse_cell_ref(ref_str)
}
