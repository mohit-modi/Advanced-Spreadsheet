//! # Spreadsheet Core
//! 
//! A robust spreadsheet implementation supporting formula evaluation, cell dependencies,
//! cycle detection, and viewport navigation.
//! 
//! ## Core Features
//! 
//! - Cell references and value manipulation
//! - Formula evaluation (arithmetic operations and functions)
//! - Cell dependency tracking and updates
//! - Cycle detection in formula dependencies
//! - Viewport scrolling and navigation
//! - MIN, MAX, SUM, AVG, STDEV functions support
//! 
//! ## Architecture
//! 
//! The crate is organized into several modules:
//! 
//! - [`cell`]: Defines the cell structure and operations
//! - [`sheet`]: Core sheet implementation with cell management
//! - [`formula`]: Formula evaluation and dependency handling
//! - [`cycle_check`]: Cycle detection in cell references
//! - [`parser`]: Command and formula parsing
//! - [`utils`]: Data structures like Stack and Queue
//! - [`main_lib`]: Command processing and interface
//! 
//! ## Example Usage
//! 
//! ```
//! use spreadsheet_core::Sheet;
//! use spreadsheet_core::formula::evaluate_assignment;
//! 
//! // Create a new sheet with 10 rows and 10 columns
//! let mut sheet = Sheet::new(10, 10).unwrap();
//! 
//! // Set cell values
//! evaluate_assignment(&mut sheet, "A1=5", false);
//! evaluate_assignment(&mut sheet, "B1=10", false);
//! evaluate_assignment(&mut sheet, "C1=A1+B1", false);
//! 
//! // Access cell values
//! let cell = sheet.get_cell(0, 2).unwrap(); // C1
//! assert_eq!(cell.value, 15);
//! ```

pub mod cell;
pub mod cycle_check;
pub mod formula;
pub mod main_lib;
pub mod parser;
pub mod sheet;
pub mod utils;

// Re-export key types for easier access
pub use cell::Cell;
pub use sheet::Sheet;
