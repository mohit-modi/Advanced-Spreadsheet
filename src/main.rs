use std::env;
use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use rust_lab::Sheet;
use rust_lab::parser::{CommandType, init_parser, parse_command, MAX_INPUT_US, MAX_ROW, MAX_COL};
use rust_lab::sheet::{create_sheet, view_sheet, scroll_viewport, scroll_to_cell};
use rust_lab::formula::{evaluate_assignment, evaluate_arithmetic, evaluate_function};
use rust_lab::utils::free_sheet;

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
    
    // Create spreadsheet
    let sheet = match create_sheet(rows, cols) {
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
        
        // Parse command and get start time
        let command = parse_command(&parser, &input);
        let start_time = Instant::now();
        
        // Process command
        match command {
            CommandType::Scroll => {
                if let Some(c) = input.chars().next() {
                    let mut sheet_mut = sheet.borrow_mut();
                    scroll_viewport(&mut sheet_mut, c);
                }
            },
            CommandType::ScrollTo => {
                let cell_ref = input[10..].trim();
                let mut sheet_mut = sheet.borrow_mut();
                scroll_to_cell(&mut sheet_mut, cell_ref);
            },
            CommandType::Assignment => {
                if !evaluate_assignment(&sheet, &input, false) {
                    cycle_detected = true;
                }
            },
            CommandType::Arithmetic => {
                if !evaluate_arithmetic(&sheet, &input, false) {
                    cycle_detected = true;
                }
            },
            CommandType::Function => {
                if !evaluate_function(&sheet, &input, false) {
                    cycle_detected = true;
                }
            },
            CommandType::Control => {
                if input == "enable_output" {
                    output_enabled = true;
                } else {
                    output_enabled = false;
                }
            },
            CommandType::Exit => {
                free_sheet(&mut sheet.borrow_mut());
                return;
            },
            CommandType::Invalid => {
                invalid = true;
            },
            CommandType::InvalidRange => {
                invalid_range = true;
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