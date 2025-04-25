//! # Spreadsheet Core Application Entry Point
//! 
//! This module provides the main executable entry point for the spreadsheet application.
//! It handles command-line arguments, initializes the spreadsheet, and implements the
//! main input/command processing loop.
//! 
//! ## Command-line Usage
//! 
//! ```shell
//! $ spreadsheet_core <rows> <cols>
//! ```
//! 
//! Where:
//! - `rows`: Number of rows (1-999)
//! - `cols`: Number of columns (1-18278)
//! 
//! ## Input Commands
//! 
//! The application accepts various commands:
//! - Cell assignments: `A1=5`, `B2=A1+5`
//! - Functions: `C3=SUM(A1:B2)`, `D4=MAX(A1:C3)`
//! - Navigation: `w` (up), `a` (left), `s` (down), `d` (right)
//! - Scroll to: `goto A10`
//! - Control: `enable`, `disable`, `quit`

use std::env;
use std::io::{self, BufRead, Write};
use std::time::Instant;

use spreadsheet_backend::main_lib::{format_prompt, parse_arguments, process_command};
use spreadsheet_backend::parser::{init_parser, parse_command, MAX_INPUT_US};
use spreadsheet_backend::sheet::{create_sheet, view_sheet};


/// Main function - entry point for the spreadsheet application
/// 
/// Processes command line arguments, creates the spreadsheet, and runs the
/// main command processing loop until the user quits
fn main() {
    // Process command line arguments
    let args: Vec<String> = env::args().collect();

    let (rows, cols) = match parse_arguments(&args) {
        Ok((r, c)) => (r, c),
        Err(msg) => {
            println!("{}", msg);
            return;
        }
    };

    let mut output_enabled = true;

    // Create spreadsheet with direct cell ownership
    let mut sheet = match create_sheet(rows, cols) {
        Some(s) => s,
        None => {
            println!("Failed to create sheet!");
            return;
        }
    };

    // Initialize variables
    let mut time_taken = 0.0;
    let mut invalid;
    let mut invalid_range;
    let mut cycle_detected;
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let parser = init_parser(rows, cols);

    // Initialize parser and show initial sheet
    view_sheet(&sheet, output_enabled);
    print!("[{:.1}] (ok) > ", time_taken);
    stdout.flush().unwrap();

    let mut input = String::with_capacity(MAX_INPUT_US);
    let mut reader = stdin.lock();

    // Main input loop
    loop {
        input.clear();
        if reader.read_line(&mut input).unwrap() == 0 {
            break; // EOF or error
        }

        // Remove newline if present
        if input.ends_with('\n') {
            input.pop();
            if input.ends_with('\r') {
                input.pop();
            }
        }

        // Parse command and get start time
        let command = parse_command(&parser, &input);
        let start_time = Instant::now();

        // Process command
        let (inv, inv_range, cycle, should_exit) =
            process_command(command, &input, &mut sheet, &mut output_enabled);

        invalid = inv;
        invalid_range = inv_range;
        cycle_detected = cycle;

        if should_exit {
            return;
        }

        // Display sheet and get end time
        view_sheet(&sheet, output_enabled);
        let elapsed = start_time.elapsed();
        time_taken = elapsed.as_secs() as f64 + elapsed.subsec_nanos() as f64 / 1_000_000_000.0;

        // Display appropriate prompt
        print!(
            "{}",
            format_prompt(time_taken, invalid, invalid_range, cycle_detected)
        );

        stdout.flush().unwrap();
    }
}
