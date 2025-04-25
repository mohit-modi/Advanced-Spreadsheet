//! # Sheet Module
//!
//! This module provides the core Sheet structure and functionality for the spreadsheet.
//! The Sheet is the central component that manages:
//!
//! - Cell storage and access
//! - Viewport navigation and display
//! - Cell reference parsing and resolution
//!
//! The viewport is a sliding window into the larger spreadsheet,
//! showing at most MAX_VIEW_ROWS x MAX_VIEW_COLS cells at a time.
//!
//! ## Coordinate Systems
//!
//! - Internal coordinates are zero-based (0,0 is the top-left cell)
//! - Display coordinates are one-based for rows (1-999) and letter-based for columns (A-ZZZ)
//!
//! ## Examples
//!
//! ```
//! use spreadsheet_core::Sheet;
//!
//! // Create a new 10x10 sheet
//! let mut sheet = Sheet::new(10, 10).unwrap();
//!
//! // Access cells by coordinates
//! if let Some(cell) = sheet.get_cell_mut(0, 0) {
//!     cell.value = 42;
//! }
//!
//! // Verify the cell value
//! let cell = sheet.get_cell(0, 0).unwrap();
//! assert_eq!(cell.value, 42);
//!
//! // Scroll the viewport
//! sheet.scroll('d'); // Move right
//! ```

use crate::cell::Cell;

/// Maximum number of rows displayed in the viewport
pub const MAX_VIEW_ROWS: usize = 10;

/// Maximum number of columns displayed in the viewport
pub const MAX_VIEW_COLS: usize = 10;

/// Maximum length of a cell reference string
pub const MAX_CELL_REF_LEN: usize = 6; // Supports up to ZZZ999

/// A spreadsheet with cells, viewport, and display settings
#[derive(Clone)]
pub struct Sheet {
    /// The grid of cells
    cells: Vec<Vec<Cell>>, // Direct ownership of cells
    
    /// Total number of rows in the sheet
    rows: usize,
    
    /// Total number of columns in the sheet
    cols: usize,
    
    /// Current viewport top-left row (0-indexed)
    view_row: usize,
    
    /// Current viewport top-left column (0-indexed)
    view_col: usize,
    
    /// Whether to display the sheet in the terminal
    output_enabled: bool,
}

impl Sheet {
    /// Create a new sheet with the specified dimensions
    ///
    /// # Arguments
    ///
    /// * `rows` - Number of rows (1-999)
    /// * `cols` - Number of columns (1-18278)
    ///
    /// # Returns
    ///
    /// * `Some(Sheet)` - A new sheet with the specified dimensions
    /// * `None` - If dimensions are invalid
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
        })
    }

    /// Display the current viewport of the sheet
    ///
    /// Prints the visible portion of the sheet to the console,
    /// showing cell values and headers.
    pub fn view(&self) {
        if !self.output_enabled {
            return;
        }

        // Print column headers
        print!("          ");
        for c in self.view_col..(self.view_col + MAX_VIEW_COLS) {
            if c >= self.cols {
                break;
            }
            if c < 26 {
                // A to Z
                print!("{:<10}", (b'A' + c as u8) as char);
            } else if c < 26 * 26 + 26 {
                // AA to ZZ
                let first = (b'A' + (c / 26) as u8 - 1) as char;
                let second = (b'A' + (c % 26) as u8) as char;
                print!("{}{:<9}", first, second);
            } else {
                // AAA to ZZZ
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
                if !cell.is_valid_value {
                    print!("ERR       ");
                } else {
                    print!("{:<10}", cell.value);
                }
            }
            println!();
        }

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
    }

    /// Scroll the viewport in the specified direction
    ///
    /// # Arguments
    ///
    /// * `direction` - Direction to scroll:
    ///   - 'w': Up
    ///   - 'a': Left
    ///   - 's': Down
    ///   - 'd': Right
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

    /// Gets an immutable reference to a cell at the specified coordinates
    /// 
    /// # Arguments
    /// 
    /// * `row` - Row index (0-based)
    /// * `col` - Column index (0-based)
    /// 
    /// # Returns
    /// 
    /// * `Some(&Cell)` if the coordinates are valid
    /// * `None` if the coordinates are out of bounds
    pub fn get_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        if row < self.rows && col < self.cols {
            Some(&self.cells[row][col])
        } else {
            None
        }
    }

    /// Gets a mutable reference to a cell at the specified coordinates
    /// 
    /// # Arguments
    /// 
    /// * `row` - Row index (0-based)
    /// * `col` - Column index (0-based)
    /// 
    /// # Returns
    /// 
    /// * `Some(&mut Cell)` if the coordinates are valid
    /// * `None` if the coordinates are out of bounds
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

    pub fn set_output(&mut self, enabled: bool) {
        self.output_enabled = enabled;
    }

    /// Check if output is enabled
    pub fn is_output_enabled(&self) -> bool {
        self.output_enabled
    }
}

/// Creates a new sheet with the specified dimensions
/// 
/// This is a convenience function that wraps `Sheet::new`
/// 
/// # Arguments
/// 
/// * `rows` - Number of rows
/// * `cols` - Number of columns
/// 
/// # Returns
/// 
/// * `Some(Sheet)` if the dimensions are valid
/// * `None` if the dimensions exceed constraints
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
