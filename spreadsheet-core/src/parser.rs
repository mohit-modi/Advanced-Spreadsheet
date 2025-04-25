//! # Parser Module
//! 
//! This module provides functionality for parsing and validating commands
//! and expressions in the spreadsheet application.
//! 
//! It handles:
//! - Command recognition and categorization
//! - Cell reference validation
//! - Range expression parsing
//! - Arithmetic and function expression validation
//! 
//! ## Supported Commands
//! 
//! - Cell assignments: `A1=5`, `B2=A1+5`
//! - Functions: `C3=SUM(A1:B2)`, `D4=MAX(A1:C3)`
//! - Navigation: `w` (up), `a` (left), `s` (down), `d` (right)
//! - Scroll to: `goto A10`
//! - Control: `enable`, `disable`, `quit`
//! 
//! ## Example
//! 
//! ```
//! use spreadsheet_core::parser::{init_parser, parse_command, CommandType};
//! 
//! let parser = init_parser(10, 10);
//! 
//! // Parse different commands
//! let cmd = parse_command(&parser, "A1=5");
//! assert_eq!(cmd, CommandType::Assignment);
//! 
//! let cmd = parse_command(&parser, "B2=A1+C3");
//! assert_eq!(cmd, CommandType::Arithmetic);
//! 
//! let cmd = parse_command(&parser, "C3=SUM(A1:B5)");
//! assert_eq!(cmd, CommandType::Function);
//! 
//! let cmd = parse_command(&parser, "w");
//! assert_eq!(cmd, CommandType::Scroll);
//! ```

// Constants
/// Maximum input string length
pub const MAX_INPUT_US: usize = 256;
/// Maximum cell name length (e.g., "AAA999")
pub const MAX_CELL_NAME: usize = 10;
/// Maximum expression length
pub const MAX_EXPRESSION: usize = 256;
/// Maximum row count (1-999)
pub const MAX_ROW: usize = 999;
/// Maximum column count (A-ZZZ, or 18278 columns)
pub const MAX_COL: usize = 18278;

// Command type enum
#[derive(Debug, PartialEq, Eq)]
pub enum CommandType {
    /// Generic invalid command
    Invalid,
    /// Invalid range in function
    InvalidRange,
    /// Directional scrolling (w,a,s,d)
    Scroll,
    /// Scroll to specific cell (goto A1)
    ScrollTo,
    /// Simple assignment (A1=5, A1=B2)
    Assignment,
    /// Arithmetic operation (A1=B2+C3)
    Arithmetic,
    /// Function (SUM, MIN, MAX, AVG, STDEV, SLEEP)
    Function,
    /// Output control (enable/disable)
    Control,
    /// Exit application (quit)
    Exit,
}

// Parser state
pub struct Parser {
    max_rows: usize,
    max_cols: usize,
    pub output_enabled: bool,
}

impl Parser {
    pub fn new(rows: usize, cols: usize) -> Self {
        let rows = if rows > 0 && rows <= MAX_ROW {
            rows
        } else {
            MAX_ROW
        };
        let cols = if cols > 0 && cols <= MAX_COL {
            cols
        } else {
            MAX_COL
        };

        Parser {
            max_rows: rows,
            max_cols: cols,
            output_enabled: true,
        }
    }

    // Convert column letters (A-ZZZ) to 0-based index
    pub fn column_to_number(col_ref: &str) -> usize {
        let mut index = 0;
        for c in col_ref.chars() {
            index = index * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1);
        }
        index // 1-based index as per C code
    }

    // Check if a string represents a valid signed constant
    pub fn is_valid_signed_constant(&self, s: &str) -> bool {
        let s = s.trim();
        if s.is_empty() {
            return false;
        }

        let mut chars = s.chars();

        // Check for sign
        let first_char = chars.next().unwrap();
        if first_char == '+' || first_char == '-' {
            // Must have digits after sign
            if let Some(next_char) = chars.next() {
                if !next_char.is_ascii_digit() {
                    return false;
                }
            } else {
                return false; // Only a sign, no digits
            }
        } else if !first_char.is_ascii_digit() {
            return false;
        }

        // Rest must be digits
        chars.all(|c| c.is_ascii_digit())
    }

    // Validate if a cell reference is within bounds
    pub fn is_valid_cell(&self, cell: &str) -> bool {
        let cell = cell.trim();
        if cell.is_empty() {
            return false;
        }

        // Split into column letters and row number
        let mut col_part = String::new();
        let mut i = 0;

        for c in cell.chars() {
            if c.is_ascii_alphabetic() {
                if !c.is_ascii_uppercase() {
                    return false;
                }
                col_part.push(c);
                i += 1;
            } else {
                break;
            }
        }

        // Check column length
        if col_part.is_empty() || col_part.len() > 3 {
            return false;
        }

        // Parse row number
        if i >= cell.len() {
            return false;
        }

        if let Ok(row) = cell[i..].parse::<usize>() {
            if row < 1 || row > self.max_rows {
                return false;
            }
        } else {
            return false;
        }

        // Validate column number
        let col_num = Self::column_to_number(&col_part);
        if col_num < 1 || col_num > self.max_cols {
            return false;
        }

        true
    }

    // Validate a range expression (e.g., "A1:B2")
    pub fn is_valid_range(&self, range: &str) -> bool {
        let range = range.trim();

        // Find the colon separator
        let parts: Vec<&str> = range.split(':').collect();
        if parts.len() != 2 {
            return false;
        }

        let start_cell = parts[0].trim();
        let end_cell = parts[1].trim();

        if start_cell.is_empty() || end_cell.is_empty() {
            return false;
        }

        // Validate cells and order
        if !self.is_valid_cell(start_cell) || !self.is_valid_cell(end_cell) {
            return false;
        }

        self.is_valid_range_order(start_cell, end_cell)
    }

    pub fn is_valid_range_order(&self, start_cell: &str, end_cell: &str) -> bool {
        // Extract start cell info
        let start_cell = start_cell.trim();
        let mut start_col = String::new();
        let mut i = 0;

        for c in start_cell.chars() {
            if c.is_ascii_alphabetic() {
                start_col.push(c);
                i += 1;
            } else {
                break;
            }
        }

        let start_row = start_cell[i..].parse::<usize>().unwrap_or(0);
        let start_col_num = Self::column_to_number(&start_col);

        // Extract end cell info
        let end_cell = end_cell.trim();
        let mut end_col = String::new();
        let mut i = 0;

        for c in end_cell.chars() {
            if c.is_ascii_alphabetic() {
                end_col.push(c);
                i += 1;
            } else {
                break;
            }
        }

        let end_row = end_cell[i..].parse::<usize>().unwrap_or(0);
        let end_col_num = Self::column_to_number(&end_col);

        // Check if range is valid:
        // 1. One-dimensional range: either same row OR same column
        if start_row == end_row || start_col_num == end_col_num {
            return end_row >= start_row && end_col_num >= start_col_num;
        }

        // 2. Two-dimensional range: end must be greater in both dimensions
        end_row > start_row && end_col_num > start_col_num
    }

    // Check if arithmetic expression is valid
    pub fn is_valid_arithmetic(&self, expr: &str) -> bool {
        let expr = expr.trim();
        if expr.is_empty() {
            return false;
        }

        // Find the operator (skipping the first char in case it's a sign)
        let mut op_pos = None;
        for (i, c) in expr.chars().enumerate().skip(1) {
            if c == '+' || c == '-' || c == '*' || c == '/' {
                op_pos = Some(i);
                break;
            }
        }

        if op_pos.is_none() {
            return false;
        }

        // Split into terms
        let op_pos = op_pos.unwrap();
        let first_term = &expr[..op_pos].trim();
        let second_term = &expr[op_pos + 1..].trim();

        if first_term.is_empty() || second_term.is_empty() {
            return false;
        }

        // Validate first term
        let first_char = first_term.chars().next().unwrap();
        let valid_first = if first_char.is_ascii_alphabetic() {
            self.is_valid_cell(first_term)
        } else {
            self.is_valid_signed_constant(first_term)
        };

        if !valid_first {
            return false;
        }

        // Validate second term
        let second_char = second_term.chars().next().unwrap_or(' ');
        if second_char.is_ascii_alphabetic() {
            self.is_valid_cell(second_term)
        } else {
            self.is_valid_signed_constant(second_term)
        }
    }

    // Check if function is valid
    pub fn is_valid_function(&self, expr: &str) -> bool {
        // Extract function name
        let expr = expr.trim();
        let open_paren_pos = expr.find('(');

        if open_paren_pos.is_none() {
            return false;
        }

        let func_name = &expr[..open_paren_pos.unwrap()];

        // Check for closing parenthesis
        let close_paren_pos = expr.rfind(')');
        if close_paren_pos.is_none() || close_paren_pos.unwrap() <= open_paren_pos.unwrap() {
            return false;
        }

        // Extract argument
        let arg = &expr[open_paren_pos.unwrap() + 1..close_paren_pos.unwrap()].trim();

        // Handle SLEEP function
        if func_name == "SLEEP" {
            if arg.is_empty() {
                return false;
            }

            // Check if argument is a valid cell reference
            let first_char = arg.chars().next().unwrap_or(' ');
            if first_char.is_ascii_alphabetic() {
                return self.is_valid_cell(arg);
            }

            return self.is_valid_signed_constant(arg);
        }

        // Other functions (MIN, MAX, AVG, SUM, STDEV)
        if func_name == "MIN"
            || func_name == "MAX"
            || func_name == "AVG"
            || func_name == "SUM"
            || func_name == "STDEV"
        {
            return self.is_valid_range(arg);
        }

        false
    }

    // Parse the input command
    pub fn parse_command(&self, input: &str) -> CommandType {
        let input = input.trim();
        if input.is_empty() {
            return CommandType::Invalid;
        }

        // Exit command
        if input == "q" {
            return CommandType::Exit;
        }

        // Control commands
        if input == "enable_output" || input == "disable_output" {
            return CommandType::Control;
        }

        // Scroll commands
        if input.len() == 1 {
            let c = input.chars().next().unwrap();
            if c == 'w' || c == 'a' || c == 's' || c == 'd' {
                return CommandType::Scroll;
            }
        }

        if let Some(stripped) = input.strip_prefix("scroll_to ") {
            let cell_ref = stripped.trim();
            if self.is_valid_cell(cell_ref) {
                return CommandType::ScrollTo;
            }
            return CommandType::Invalid;
        }

        // Formula commands
        if let Some(equals_pos) = input.find('=') {
            let cell_ref = &input[..equals_pos].trim();

            if !self.is_valid_cell(cell_ref) {
                return CommandType::Invalid;
            }

            // Get the expression after =
            let expr = &input[equals_pos + 1..].trim();

            // Case: Function calls
            if expr.starts_with("MIN(")
                || expr.starts_with("MAX(")
                || expr.starts_with("AVG(")
                || expr.starts_with("SUM(")
                || expr.starts_with("STDEV(")
            {
                // Extract range
                let open_paren_pos = expr.find('(');
                let close_paren_pos = expr.rfind(')');

                if open_paren_pos.is_none()
                    || close_paren_pos.is_none()
                    || close_paren_pos.unwrap() <= open_paren_pos.unwrap()
                {
                    return CommandType::Invalid;
                }

                let range = &expr[open_paren_pos.unwrap() + 1..close_paren_pos.unwrap()].trim();

                // If it's a range function but range is invalid
                if !self.is_valid_range(range) {
                    return CommandType::InvalidRange;
                }

                return CommandType::Function;
            } else if expr.contains("SLEEP(") {
                return if self.is_valid_function(expr) {
                    CommandType::Function
                } else {
                    CommandType::Invalid
                };
            }

            // Case: Assignment with constant or cell reference
            let first_char = expr.chars().next().unwrap_or(' ');

            // Assignment with cell reference
            if first_char.is_ascii_alphabetic()
                && !expr.contains('+')
                && !expr.contains('-')
                && !expr.contains('*')
                && !expr.contains('/')
            {
                if self.is_valid_cell(expr) {
                    return CommandType::Assignment;
                }
                return CommandType::Invalid;
            }

            // Assignment with signed constant
            if (first_char == '+' || first_char == '-')
                && expr.chars().skip(1).all(|c| c.is_ascii_digit())
            {
                return CommandType::Assignment;
            }

            // Assignment with unsigned constant
            if first_char.is_ascii_digit() && expr.chars().all(|c| c.is_ascii_digit()) {
                return CommandType::Assignment;
            }

            // Case: Arithmetic operation
            if expr.contains('+') || expr.contains('-') || expr.contains('*') || expr.contains('/')
            {
                return if self.is_valid_arithmetic(expr) {
                    CommandType::Arithmetic
                } else {
                    CommandType::Invalid
                };
            }
        }

        CommandType::Invalid
    }
}

/// Initialize a new parser
/// 
/// # Arguments
/// 
/// * `rows` - Maximum number of rows
/// * `cols` - Maximum number of columns
/// 
/// # Returns
/// 
/// A new Parser instance
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::init_parser;
/// 
/// let parser = init_parser(10, 10);
/// // Parser can now be used for command validation
/// ```
pub fn init_parser(rows: usize, cols: usize) -> Parser {
    Parser::new(rows, cols)
}

/// Convert a column reference (A, B, ..., AA, AB, ...) to a number
/// 
/// # Arguments
/// 
/// * `col_ref` - Column reference string (e.g., "A", "BC")
/// 
/// # Returns
/// 
/// Zero-based column index
pub fn column_to_number(col_ref: &str) -> usize {
    Parser::column_to_number(col_ref)
}

/// Check if a cell reference is valid
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `cell` - Cell reference (e.g., "A1", "BC23")
/// 
/// # Returns
/// 
/// `true` if the cell reference is valid, `false` otherwise
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, is_valid_cell};
/// 
/// let parser = init_parser(10, 10);
/// assert!(is_valid_cell(&parser, "A1"));
/// assert!(is_valid_cell(&parser, "J10"));
/// assert!(!is_valid_cell(&parser, "A0"));  // Invalid row
/// assert!(!is_valid_cell(&parser, "K1"));  // Column out of range
/// ```
pub fn is_valid_cell(parser: &Parser, cell: &str) -> bool {
    parser.is_valid_cell(cell)
}

/// Check if a range reference is valid
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `range` - Range reference (e.g., "A1:B5")
/// 
/// # Returns
/// 
/// `true` if the range reference is valid, `false` otherwise
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, is_valid_range};
/// 
/// let parser = init_parser(10, 10);
/// assert!(is_valid_range(&parser, "A1:B5"));
/// assert!(is_valid_range(&parser, "A1:J10"));
/// assert!(!is_valid_range(&parser, "A1:K11")); // Out of bounds
/// ```
pub fn is_valid_range(parser: &Parser, range: &str) -> bool {
    parser.is_valid_range(range)
}

/// Check if range order is valid (start cell is before end cell)
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `start_cell` - Starting cell reference
/// * `end_cell` - Ending cell reference
/// 
/// # Returns
/// 
/// `true` if start_cell is at or before end_cell, `false` otherwise
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, is_valid_range_order};
/// 
/// let parser = init_parser(10, 10);
/// assert!(is_valid_range_order(&parser, "A1", "B5"));
/// assert!(is_valid_range_order(&parser, "A1", "A1")); // Single cell
/// assert!(!is_valid_range_order(&parser, "B5", "A1")); // Reversed
/// ```
pub fn is_valid_range_order(parser: &Parser, start_cell: &str, end_cell: &str) -> bool {
    parser.is_valid_range_order(start_cell, end_cell)
}

/// Check if a string is a valid signed constant
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `s` - String to check
/// 
/// # Returns
/// 
/// `true` if the string is a valid signed integer, `false` otherwise
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, is_valid_signed_constant};
/// 
/// let parser = init_parser(10, 10);
/// assert!(is_valid_signed_constant(&parser, "123"));
/// assert!(is_valid_signed_constant(&parser, "-456"));
/// assert!(is_valid_signed_constant(&parser, "+789"));
/// assert!(!is_valid_signed_constant(&parser, "12a"));
/// ```
pub fn is_valid_signed_constant(parser: &Parser, s: &str) -> bool {
    parser.is_valid_signed_constant(s)
}

/// Check if a string is a valid arithmetic expression
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `expr` - Expression to check (e.g., "A1+B2")
/// 
/// # Returns
/// 
/// `true` if the expression is a valid arithmetic expression, `false` otherwise
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, is_valid_arithmetic};
/// 
/// let parser = init_parser(10, 10);
/// assert!(is_valid_arithmetic(&parser, "A1+B2"));
/// assert!(is_valid_arithmetic(&parser, "A1-5"));
/// assert!(is_valid_arithmetic(&parser, "10*C3"));
/// assert!(is_valid_arithmetic(&parser, "D4/2"));
/// assert!(!is_valid_arithmetic(&parser, "A1++")); // Invalid
/// ```
pub fn is_valid_arithmetic(parser: &Parser, expr: &str) -> bool {
    parser.is_valid_arithmetic(expr)
}

/// Check if a string is a valid function expression
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `expr` - Expression to check (e.g., "SUM(A1:B5)")
/// 
/// # Returns
/// 
/// `true` if the expression is a valid function, `false` otherwise
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, is_valid_function};
/// 
/// let parser = init_parser(10, 10);
/// assert!(is_valid_function(&parser, "SUM(A1:B5)"));
/// assert!(is_valid_function(&parser, "MIN(A1:A10)"));
/// assert!(is_valid_function(&parser, "MAX(A1:J10)"));
/// assert!(is_valid_function(&parser, "AVG(A1:C3)"));
/// assert!(is_valid_function(&parser, "SLEEP(500)"));
/// assert!(!is_valid_function(&parser, "FOO(A1:B5)")); // Unknown function
/// ```
pub fn is_valid_function(parser: &Parser, expr: &str) -> bool {
    parser.is_valid_function(expr)
}

/// Parse a command string and determine its type
/// 
/// # Arguments
/// 
/// * `parser` - Parser instance
/// * `input` - Command string to parse
/// 
/// # Returns
/// 
/// The type of the command
/// 
/// # Examples
/// 
/// ```
/// use spreadsheet_core::parser::{init_parser, parse_command, CommandType};
/// 
/// let parser = init_parser(10, 10);
/// 
/// assert_eq!(parse_command(&parser, "A1=5"), CommandType::Assignment);
/// assert_eq!(parse_command(&parser, "B2=A1+C3"), CommandType::Arithmetic);
/// assert_eq!(parse_command(&parser, "C3=SUM(A1:B5)"), CommandType::Function);
/// assert_eq!(parse_command(&parser, "w"), CommandType::Scroll);
/// assert_eq!(parse_command(&parser, "goto A1"), CommandType::ScrollTo);
/// assert_eq!(parse_command(&parser, "quit"), CommandType::Exit);
/// assert_eq!(parse_command(&parser, "invalid"), CommandType::Invalid);
/// ```
pub fn parse_command(parser: &Parser, input: &str) -> CommandType {
    parser.parse_command(input)
}
