use spreadsheet_backend::formula::{evaluate_arithmetic, evaluate_assignment, evaluate_function};
use spreadsheet_backend::parser::{init_parser, parse_command, CommandType, MAX_COL, MAX_ROW};
use spreadsheet_backend::sheet::{create_sheet, scroll_to_cell, scroll_viewport};

// Mock the main function's core logic
fn process_commands(rows: usize, cols: usize, commands: &[&str]) -> (bool, Vec<String>) {
    // Validate dimensions
    if rows == 0 || cols == 0 || rows > MAX_ROW || cols > MAX_COL {
        return (false, vec!["Invalid dimensions!".to_string()]);
    }

    // Create sheet
    let mut sheet = match create_sheet(rows, cols) {
        Some(s) => s,
        None => return (false, vec!["Failed to create sheet!".to_string()]),
    };

    let parser = init_parser(rows, cols);
    let mut output = Vec::new();
    let mut output_enabled = true;

    // Process each command
    for &cmd in commands {
        let command = parse_command(&parser, cmd);

        let mut status = "(ok)";

        match command {
            CommandType::Scroll => {
                if let Some(c) = cmd.chars().next() {
                    scroll_viewport(&mut sheet, c);
                }
            }
            CommandType::ScrollTo => {
                if cmd.len() > 10 {
                    let cell_ref = &cmd[10..];
                    scroll_to_cell(&mut sheet, cell_ref);
                }
            }
            CommandType::Assignment => {
                if !evaluate_assignment(&mut sheet, cmd, false) {
                    status = "(cyclic dependency)";
                }
            }
            CommandType::Arithmetic => {
                if !evaluate_arithmetic(&mut sheet, cmd, false) {
                    status = "(cyclic dependency)";
                }
            }
            CommandType::Function => {
                if !evaluate_function(&mut sheet, cmd, false) {
                    status = "(cyclic dependency)";
                }
            }
            CommandType::Control => {
                if cmd == "enable_output" {
                    output_enabled = true;
                    status = "(output enabled)";
                } else if cmd == "disable_output" {
                    output_enabled = false;
                    status = "(output disabled)";
                }
            }
            CommandType::Exit => {
                output.push("Exiting...".to_string());
                return (true, output);
            }
            CommandType::Invalid => {
                status = "(unrecognised cmd)";
            }
            CommandType::InvalidRange => {
                status = "(invalid range)";
            }
        }

        // Capture sheet state
        let mut sheet_output = Vec::new();
        if output_enabled {
            // Simulating view_sheet output
            for r in 0..std::cmp::min(5, rows) {
                let mut row_output = String::new();
                for c in 0..std::cmp::min(5, cols) {
                    if let Some(cell) = sheet.get_cell(r, c) {
                        row_output.push_str(&format!("{} ", cell.value));
                    }
                }
                if !row_output.is_empty() {
                    sheet_output.push(row_output);
                }
            }
        }

        output.push(format!("[0.1] {} >", status));
        output.extend(sheet_output);
    }

    (true, output)
}

#[test]
fn test_error_cases() {
    let commands = &[
        "A1=B1",
        "B1=A1",             // Creates cyclic dependency
        "xyz",               // Invalid command
        "C1=SUM(Z99:Z1000)", // Invalid range
        "q",
    ];

    let (success, output) = process_commands(10, 10, commands);

    assert!(success);
    assert!(
        output
            .iter()
            .any(|line| line.contains("(cyclic dependency)"))
            || output
                .iter()
                .any(|line| line.contains("(unrecognised cmd)"))
            || output.iter().any(|line| line.contains("(invalid range)"))
    );
}
