use spreadsheet_backend::{
    formula::evaluate_assignment,
    main_lib::{format_prompt, parse_arguments, process_command},
    parser::{init_parser, parse_command, CommandType},
    sheet::Sheet,
};
// use std::io::Write;

#[test]
fn test_parse_arguments() {
    // Test valid arguments
    let args = vec!["program".to_string(), "10".to_string(), "10".to_string()];
    let result = parse_arguments(&args);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), (10, 10));

    // Test missing argument
    let args = vec!["program".to_string(), "10".to_string()];
    let result = parse_arguments(&args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Usage:"));

    // Test invalid row
    let args = vec!["program".to_string(), "abc".to_string(), "10".to_string()];
    let result = parse_arguments(&args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid input"));

    // Test invalid column
    let args = vec!["program".to_string(), "10".to_string(), "xyz".to_string()];
    let result = parse_arguments(&args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid input"));

    // Test zero dimensions
    let args = vec!["program".to_string(), "0".to_string(), "10".to_string()];
    let result = parse_arguments(&args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid dimensions"));

    // Test too large dimensions
    let args = vec!["program".to_string(), "1000".to_string(), "10".to_string()];
    let result = parse_arguments(&args);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid dimensions"));
}

#[test]
fn test_process_command() {
    let mut sheet = Sheet::new(10, 10).unwrap();
    let mut output_enabled = true;

    // Test scroll command
    let (invalid, invalid_range, cycle_detected, should_exit) =
        process_command(CommandType::Scroll, "w", &mut sheet, &mut output_enabled);
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test scroll_to command
    let (invalid, invalid_range, cycle_detected, should_exit) = process_command(
        CommandType::ScrollTo,
        "scroll_to A1",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test assignment command
    let (invalid, invalid_range, cycle_detected, should_exit) = process_command(
        CommandType::Assignment,
        "A1=10",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test arithmetic command
    let (invalid, invalid_range, cycle_detected, should_exit) = process_command(
        CommandType::Arithmetic,
        "B1=A1+5",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test function command
    let (invalid, invalid_range, cycle_detected, should_exit) = process_command(
        CommandType::Function,
        "C1=SUM(A1:B1)",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test invalid command
    let (invalid, invalid_range, cycle_detected, should_exit) =
        process_command(CommandType::Invalid, "xyz", &mut sheet, &mut output_enabled);
    assert!(invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test invalid range command
    let (invalid, invalid_range, cycle_detected, should_exit) = process_command(
        CommandType::InvalidRange,
        "A1=SUM(ZZ99:ZZ999)",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!invalid);
    assert!(invalid_range);
    assert!(!cycle_detected);
    assert!(!should_exit);

    // Test exit command
    let (invalid, invalid_range, cycle_detected, should_exit) =
        process_command(CommandType::Exit, "q", &mut sheet, &mut output_enabled);
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(!cycle_detected);
    assert!(should_exit);

    // Test cyclic dependency
    // Set up a cycle: A1 = B1, then B1 = A1
    evaluate_assignment(&mut sheet, "D1=E1", false);
    let (invalid, invalid_range, cycle_detected, should_exit) = process_command(
        CommandType::Assignment,
        "E1=D1",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!invalid);
    assert!(!invalid_range);
    assert!(cycle_detected);
    assert!(!should_exit);

    // Test control commands
    assert!(output_enabled);
    process_command(
        CommandType::Control,
        "disable_output",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(!output_enabled);
    process_command(
        CommandType::Control,
        "enable_output",
        &mut sheet,
        &mut output_enabled,
    );
    assert!(output_enabled);
}

#[test]
fn test_format_prompt() {
    // Test normal status
    let prompt = format_prompt(1.5, false, false, false);
    assert_eq!(prompt, "[1.5] (ok) > ");

    // Test invalid command status
    let prompt = format_prompt(1.5, true, false, false);
    assert_eq!(prompt, "[1.5] (unrecognised cmd) > ");

    // Test invalid range status
    let prompt = format_prompt(1.5, false, true, false);
    assert_eq!(prompt, "[1.5] (invalid range) > ");

    // Test cyclic dependency status
    let prompt = format_prompt(1.5, false, false, true);
    assert_eq!(prompt, "[1.5] (cyclic dependency) > ");

    // Test precedence (invalid has highest precedence)
    let prompt = format_prompt(1.5, true, true, true);
    assert_eq!(prompt, "[1.5] (unrecognised cmd) > ");

    // Test precedence (invalid_range has precedence over cycle_detected)
    let prompt = format_prompt(1.5, false, true, true);
    assert_eq!(prompt, "[1.5] (invalid range) > ");
}

#[test]
fn test_command_integration() {
    let mut sheet = Sheet::new(10, 10).unwrap();
    let mut output_enabled = true;
    let parser = init_parser(10, 10);

    // Chain of commands that exercise different parts of the code

    // First set a value
    let cmd = parse_command(&parser, "A1=10");
    let (_, _, _, _) = process_command(cmd, "A1=10", &mut sheet, &mut output_enabled);

    // Then create a reference
    let cmd = parse_command(&parser, "B1=A1+5");
    let (_, _, _, _) = process_command(cmd, "B1=A1+5", &mut sheet, &mut output_enabled);

    // Create a function reference
    let cmd = parse_command(&parser, "C1=SUM(A1:B1)");
    let (_, _, _, _) = process_command(cmd, "C1=SUM(A1:B1)", &mut sheet, &mut output_enabled);

    // Verify values
    assert_eq!(sheet.get_cell(0, 0).unwrap().value, 10); // A1
    assert_eq!(sheet.get_cell(0, 1).unwrap().value, 15); // B1
    assert_eq!(sheet.get_cell(0, 2).unwrap().value, 25); // C1

    // Test output control
    assert!(output_enabled);
    let cmd = parse_command(&parser, "disable_output");
    let (_, _, _, _) = process_command(cmd, "disable_output", &mut sheet, &mut output_enabled);
    assert!(!output_enabled);

    // Test scrolling
    let cmd = parse_command(&parser, "w");
    let (_, _, _, _) = process_command(cmd, "w", &mut sheet, &mut output_enabled);

    let cmd = parse_command(&parser, "scroll_to B5");
    let (_, _, _, _) = process_command(cmd, "scroll_to B5", &mut sheet, &mut output_enabled);

    // Test invalid command
    let cmd = parse_command(&parser, "xyz");
    let (invalid, _, _, _) = process_command(cmd, "xyz", &mut sheet, &mut output_enabled);
    assert!(invalid);

    // Test exit command
    let cmd = parse_command(&parser, "q");
    let (_, _, _, should_exit) = process_command(cmd, "q", &mut sheet, &mut output_enabled);
    assert!(should_exit);
}
