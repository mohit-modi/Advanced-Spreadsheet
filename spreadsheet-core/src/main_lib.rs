use crate::formula::{evaluate_arithmetic, evaluate_assignment, evaluate_function};
use crate::parser::{CommandType, MAX_COL, MAX_ROW};
use crate::sheet::{scroll_to_cell, scroll_viewport, Sheet};

// The function that handles command line argument parsing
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

// Process a single command and return status flags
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

// Format the prompt based on status flags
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
