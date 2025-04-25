//! # Main Library Module
//! 
//! This module provides the core functionality for command processing,
//! argument parsing, and interface management in the spreadsheet application.
//! 
//! It serves as a bridge between the user interface and the spreadsheet logic,
//! handling:
//! 
//! - Command-line argument parsing
//! - Command processing and routing
//! - Error handling and status reporting
//! - Prompt formatting
//! 
//! ## Example
//! 
//! ```
//! use spreadsheet_core::Sheet;
//! use spreadsheet_core::main_lib::{process_command, format_prompt};
//! use spreadsheet_core::parser::{init_parser, parse_command};
//! 
//! let mut sheet = Sheet::new(10, 10).unwrap();
//! let mut output_enabled = true;
//! let parser = init_parser(10, 10);
//! 
//! // Process a command
//! let command_type = parse_command(&parser, "A1=5");
//! let (invalid, invalid_range, cycle_detected, should_exit) = 
//!     process_command(command_type, "A1=5", &mut sheet, &mut output_enabled);
//! 
//! // Format the prompt for the next command
//! let prompt = format_prompt(0.001, invalid, invalid_range, cycle_detected);
//! assert_eq!(prompt, "[0.0] (ok) > ");
//! ```

use crate::formula::{evaluate_arithmetic, evaluate_assignment, evaluate_function};
use crate::parser::{CommandType, MAX_COL, MAX_ROW};
use crate::sheet::{scroll_to_cell, scroll_viewport, Sheet};

/// Parse command line arguments for the application
/// 
/// Validates and extracts the row and column dimensions.
/// 
/// # Arguments
/// 
/// * `args` - Command line arguments
/// 
/// # Returns
/// 
/// * `Ok((rows, cols))` - Valid dimensions
/// * `Err(message)` - Error message if arguments are invalid
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::main_lib::parse_arguments;
/// 
/// // Valid arguments
/// let args = vec![String::from("program"), String::from("10"), String::from("10")];
/// let result = parse_arguments(&args);
/// assert_eq!(result, Ok((10, 10)));
/// 
/// // Invalid arguments
/// let args = vec![String::from("program"), String::from("0"), String::from("10")];
/// let result = parse_arguments(&args);
/// assert!(result.is_err());
/// ```
pub fn parse_arguments(args: &[String]) -> Result<(usize, usize), String> {
    if args.len() != 3 {
        return Err(format!("Usage: {} <rows> <cols>", args[0]));
    }

    let rows = match args[1].parse::<usize>() {
        Ok(r) => r,
        Err(_) => return Err("Error: Invalid input. Please enter valid integers.".to_string()),
    };

    let cols = match args[2].parse::<usize>() {
        Ok(c) => c,
        Err(_) => return Err("Error: Invalid input. Please enter valid integers.".to_string()),
    };

    if rows == 0 || cols == 0 || rows > MAX_ROW || cols > MAX_COL {
        return Err(format!(
            "Invalid dimensions! Rows: 1-{}, Cols: 1-{}",
            MAX_ROW, MAX_COL
        ));
    }

    Ok((rows, cols))
}

/// Process a single command
/// 
/// Handles various command types and updates the spreadsheet accordingly.
/// 
/// # Arguments
/// 
/// * `command` - Type of the command to process
/// * `input` - Raw input string
/// * `sheet` - Mutable reference to the spreadsheet
/// * `output_enabled` - Whether to display output
/// 
/// # Returns
/// 
/// A tuple with four flags:
/// * `invalid` - Command was invalid
/// * `invalid_range` - Command contained an invalid cell range
/// * `cycle_detected` - Command would create a circular reference
/// * `should_exit` - Application should exit
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::Sheet;
/// use spreadsheet_core::main_lib::process_command;
/// use spreadsheet_core::parser::{CommandType, init_parser, parse_command};
/// 
/// let mut sheet = Sheet::new(10, 10).unwrap();
/// let mut output_enabled = true;
/// let parser = init_parser(10, 10);
/// 
/// // Process an assignment command
/// let cmd_type = parse_command(&parser, "A1=5");
/// let (invalid, invalid_range, cycle_detected, should_exit) = 
///     process_command(cmd_type, "A1=5", &mut sheet, &mut output_enabled);
/// 
/// assert_eq!(invalid, false);
/// assert_eq!(invalid_range, false);
/// assert_eq!(cycle_detected, false);
/// assert_eq!(should_exit, false);
/// ```
pub fn process_command(
    command: CommandType,
    input: &str,
    sheet: &mut Sheet,
    output_enabled: &mut bool,
) -> (bool, bool, bool, bool) {
    // Returns (invalid, invalid_range, cycle_detected, should_exit)
    let mut invalid = false;
    let mut invalid_range = false;
    let mut cycle_detected = false;
    let mut should_exit = false;

    match command {
        CommandType::Scroll => {
            if let Some(c) = input.chars().next() {
                scroll_viewport(sheet, c);
            }
        }
        CommandType::ScrollTo => {
            let cell_ref = &input[10..];
            scroll_to_cell(sheet, cell_ref);
        }
        CommandType::Assignment => {
            if !evaluate_assignment(sheet, input, false) {
                cycle_detected = true;
            }
        }
        CommandType::Arithmetic => {
            if !evaluate_arithmetic(sheet, input, false) {
                cycle_detected = true;
            }
        }
        CommandType::Function => {
            if !evaluate_function(sheet, input, false) {
                cycle_detected = true;
            }
        }
        CommandType::Control => {
            *output_enabled = input == "enable_output";
        }
        CommandType::Exit => {
            should_exit = true;
        }
        CommandType::Invalid => {
            invalid = true;
        }
        CommandType::InvalidRange => {
            invalid_range = true;
        }
    }

    (invalid, invalid_range, cycle_detected, should_exit)
}

/// Format the command prompt based on status flags
/// 
/// Generates an appropriate prompt message based on the status
/// of the last command execution.
/// 
/// # Arguments
/// 
/// * `time_taken` - Time taken to execute the last command (in seconds)
/// * `invalid` - Whether the last command was invalid
/// * `invalid_range` - Whether the last command had an invalid range
/// * `cycle_detected` - Whether a cycle was detected
/// 
/// # Returns
/// 
/// A formatted prompt string
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::main_lib::format_prompt;
/// 
/// // Normal prompt
/// let prompt = format_prompt(0.5, false, false, false);
/// assert_eq!(prompt, "[0.5] (ok) > ");
/// 
/// // Invalid command prompt
/// let prompt = format_prompt(0.3, true, false, false);
/// assert_eq!(prompt, "[0.3] (unrecognised cmd) > ");
/// ```
pub fn format_prompt(
    time_taken: f64,
    invalid: bool,
    invalid_range: bool,
    cycle_detected: bool,
) -> String {
    if invalid {
        format!("[{:.1}] (unrecognised cmd) > ", time_taken)
    } else if invalid_range {
        format!("[{:.1}] (invalid range) > ", time_taken)
    } else if cycle_detected {
        format!("[{:.1}] (cyclic dependency) > ", time_taken)
    } else {
        format!("[{:.1}] (ok) > ", time_taken)
    }
}
