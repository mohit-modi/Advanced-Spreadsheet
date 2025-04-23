use std::env;
use std::io::{self, BufRead, Write};
use std::time::Instant;

use spreadsheet_backend::parser::{CommandType, init_parser, parse_command, add_named_range, MAX_INPUT_US, MAX_ROW, MAX_COL};
use spreadsheet_backend::sheet::{create_sheet, view_sheet, scroll_viewport, scroll_to_cell};
use spreadsheet_backend::formula::{evaluate_assignment, evaluate_arithmetic, evaluate_function, validate_cells, define_named_range, evaluate_string_assignment};
use spreadsheet_backend::utils::export_to_csv;

fn main() {
    // Process command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        println!("Usage: {} <rows> <cols>", args[0]);
        return;
    }
    
    // Parse rows and cols from args
    let rows = match args[1].parse::<usize>() {
        Ok(r) => r,
        Err(_) => {
            println!("Error: Invalid input. Please enter valid integers.");
            return;
        }
    };
    
    let cols = match args[2].parse::<usize>() {
        Ok(c) => c,
        Err(_) => {
            println!("Error: Invalid input. Please enter valid integers.");
            return;
        }
    };
    
    let mut output_enabled = true;
    
    // Validate dimensions
    if rows == 0 || cols == 0 || rows > MAX_ROW || cols > MAX_COL {
        println!("Invalid dimensions! Rows: 1-{}, Cols: 1-{}", MAX_ROW, MAX_COL);
        return;
    }
    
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
    let mut invalid = false;
    let mut invalid_range = false;
    let mut cycle_detected = false;
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut parser = init_parser(rows, cols);
    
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
        
        // Parse command
        let command = parse_command(&mut parser, &input);
        let start_time = Instant::now();
        
        // Process command
        match command {
            CommandType::Scroll => {
                if let Some(c) = input.chars().next() {
                    scroll_viewport(&mut sheet, c);
                }
            },
            CommandType::ScrollTo => {
                let cell_ref = input[10..].trim();
                scroll_to_cell(&mut sheet, cell_ref);
            },
            CommandType::Assignment => {
                if !evaluate_assignment(&mut sheet, &input, false) {
                    cycle_detected = true;
                }
            },
            CommandType::Arithmetic => {
                if !evaluate_arithmetic(&mut sheet, &input, false) {
                    cycle_detected = true;
                }
            },
            CommandType::Function => {
                if !evaluate_function(&mut sheet, &input, false) {
                    cycle_detected = true;
                }
            },
            CommandType::Validate => {
                if !validate_cells(&mut sheet, &input) {
                    invalid = true;
                }
            },
            CommandType::NameRange => {
                if !define_named_range(&mut sheet, &input) {
                    invalid = true;
                } else {
                    // Extract the name from the command
                    let name = input.split_whitespace().nth(2).unwrap_or("");
                    // Register in parser
                    add_named_range(&mut parser, name);
                }
            },
            CommandType::Control => {
                if input == "enable_output" {
                    output_enabled = true;
                } else {
                    output_enabled = false;
                }
            },
            CommandType::Export => {
                // Extract filename or use default
                let filename = if input.len() > 6 && input.starts_with("EXPORT ") {
                    input[7..].trim()
                } else {
                    "spreadsheet.csv"
                };
                
                // Export the sheet to CSV
                match export_to_csv(&sheet, filename) {
                    Ok(_) => {
                        println!("Successfully exported to {}", filename);
                    },
                    Err(e) => {
                        println!("Error exporting to CSV: {}", e);
                        invalid = true;
                    }
                }
            },
            CommandType::Exit => {
                return;
            },
            CommandType::Invalid => {
                invalid = true;
            },
            CommandType::InvalidRange => {
                invalid_range = true;
            },
            CommandType::StringAssignment => {
                if !evaluate_string_assignment(&mut sheet, &input, false) {
                    cycle_detected = true;
                }
            },
        }
        
        // Display sheet and get end time
        view_sheet(&sheet, output_enabled);
        let elapsed = start_time.elapsed();
        time_taken = elapsed.as_secs() as f64 + elapsed.subsec_nanos() as f64 / 1_000_000_000.0;
        
        // Display appropriate prompt
        if invalid {
            print!("[{:.1}] (unrecognised cmd) > ", time_taken);
            invalid = false;
        } else if invalid_range {
            print!("[{:.1}] (invalid range) > ", time_taken);
            invalid_range = false;
        } else if cycle_detected {
            print!("[{:.1}] (cyclic dependency) > ", time_taken);
            cycle_detected = false;
        } else {
            print!("[{:.1}] (ok) > ", time_taken);
        }
        stdout.flush().unwrap();
    }
}