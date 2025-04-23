use std::collections::HashMap;

// Constants
pub const MAX_INPUT_US: usize = 256;
pub const MAX_CELL_NAME: usize = 10;
pub const MAX_EXPRESSION: usize = 256;
pub const MAX_ROW: usize = 999;
pub const MAX_COL: usize = 18278;

// Command type enum
#[derive(Debug, PartialEq, Eq)]
pub enum CommandType {
    Invalid,         // Generic invalid command
    InvalidRange,    // Invalid range in function
    Scroll,          // w,a,s,d commands
    ScrollTo,        // scroll_to command
    Assignment,      // Simple assignment (cell = value)
    StringAssignment, // Add new command type
    Arithmetic,      // Any arithmetic operation (+,-,*,/)
    Function,        // Any function (MIN,MAX,AVG,SUM,STDEV,SLEEP,SIN,COS,TAN,ASIN,ACOS,ATAN)
    Control,         // enable/disable output
    Validate,        // validate cell type command
    NameRange,       // name range command
    Exit,            // quit command
    Export,          // New command type for CSV export
}

// Parser state
pub struct Parser {
    max_rows: usize,
    max_cols: usize,
    pub output_enabled: bool,
    named_ranges: HashMap<String, bool>, // Just track existence, details stored in Sheet
}

impl Parser {
    pub fn new(rows: usize, cols: usize) -> Self {
        let rows = if rows > 0 && rows <= MAX_ROW { rows } else { MAX_ROW };
        let cols = if cols > 0 && cols <= MAX_COL { cols } else { MAX_COL };
        
        Parser {
            max_rows: rows,
            max_cols: cols,
            output_enabled: true,
            named_ranges: HashMap::new(),
        }
    }
    
    // Convert column letters (A-ZZZ) to 0-based index
    pub fn column_to_number(col_ref: &str) -> usize {
        let mut index = 0;
        for c in col_ref.chars() {
            index = index * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1);
        }
        index  // 1-based index as per C code
    }
    
    // Helper method to convert column index to reference
    pub fn index_to_column_ref(&self, index: usize) -> String {
        let mut result = String::new();
        let mut idx = index;
        
        loop {
            let remainder = idx % 26;
            result.push((b'A' + remainder as u8) as char);
            idx = idx / 26;
            if idx == 0 {
                break;
            }
            idx -= 1; // Adjust for 0-based indexing
        }
        
        // Reverse the string since we built it backwards
        result.chars().rev().collect()
    }
    
    // Check if a string represents a valid signed constant (integer or float)
    pub fn is_valid_signed_constant(&self, s: &str) -> bool {
        let s = s.trim();
        if s.is_empty() {
            return false;
        }
        
        // Check if it's a valid float
        if let Ok(_) = s.parse::<f64>() {
            return true;
        }
        
        // Check if it's a valid integer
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
    
    // Determine if a string is a float constant
    pub fn is_float(&self, s: &str) -> bool {
        let s = s.trim();
        if s.is_empty() {
            return false;
        }
        
        // If it contains a decimal point and can be parsed as f64, it's a float
        s.contains('.') && s.parse::<f64>().is_ok()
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
        
        // First check if it could be a named range
        if !range.contains(':') && 
           !range.is_empty() && 
           range.chars().all(|c| c.is_alphanumeric() || c == '_') &&
           !range.chars().next().unwrap().is_ascii_digit() {
            // Check if this is a registered named range
            return self.has_named_range(range);
        }
        
        // Standard range validation for A1:B2 format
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
        let second_term = &expr[op_pos+1..].trim();
        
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
        let valid_second = if second_char.is_ascii_alphabetic() {
            self.is_valid_cell(second_term)
        } else {
            self.is_valid_signed_constant(second_term)
        };
        
        valid_second
    }
    
    // Check if function is valid
    pub fn is_valid_function(&self, expr: &str) -> bool {
        // Check if it's a function call
        if expr.contains('(') && expr.contains(')') {
            let open_paren = expr.find('(').unwrap();
            let func_name = &expr[..open_paren];
            
            // Add the new trigonometric functions to the valid functions list
            match func_name {
                "MIN" | "MAX" | "SUM" | "AVG" | "STDEV" | "SLEEP" | 
                "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" => {
                    // Check if the argument is a valid reference or constant
                    let close_paren = expr.rfind(')').unwrap();
                    let arg = &expr[open_paren+1..close_paren].trim();
                    
                    // For most functions, we expect a range like A1:B2
                    if func_name == "MIN" || func_name == "MAX" || 
                       func_name == "SUM" || func_name == "AVG" || 
                       func_name == "STDEV" {
                        return self.is_valid_range(arg) || self.has_named_range(arg);
                    } 
                    // For trigonometric functions and SLEEP, we expect a single cell or constant
                    else if func_name == "SIN" || func_name == "COS" || 
                            func_name == "TAN" || func_name == "ASIN" || 
                            func_name == "ACOS" || func_name == "ATAN" || 
                            func_name == "SLEEP" {
                        return self.is_valid_cell(arg) || 
                               self.is_valid_signed_constant(arg) ||
                               self.has_named_range(arg);
                    }
                },
                _ => return false // Unknown function
            }
        }
        
        false
    }
    
    // Add a method to register a named range
    pub fn add_named_range(&mut self, name: &str) {
        self.named_ranges.insert(name.to_string(), true);
    }

    // Add a method to check if a named range exists
    pub fn has_named_range(&self, name: &str) -> bool {
        self.named_ranges.contains_key(name)
    }

    // Add a method to detect string literals
    pub fn is_string_literal(&self, s: &str) -> bool {
        // Check if the string is enclosed in quotes (either ' or ")
        (s.starts_with('"') && s.ends_with('"')) || 
        (s.starts_with('\'') && s.ends_with('\''))
    }
    
    // Add a method to extract the content of a string literal
    pub fn extract_string_content(&self, s: &str) -> Option<String> {
        if self.is_string_literal(s) {
            // Extract the content between quotes
            Some(s[1..s.len()-1].to_string())
        } else {
            None
        }
    }

    // Parse the input command
    pub fn parse_command(&mut self, input: &str) -> CommandType {
        let input = input.trim();
        if input.is_empty() {
            return CommandType::Invalid;
        }
        
        // Handle basic commands first
        if input == "q" {
            return CommandType::Exit;
        } else if input == "enable_output" || input == "disable_output" {
            return CommandType::Control;
        } else if input.starts_with("scroll_to") {
            return CommandType::ScrollTo;
        } else if input == "w" || input == "a" || input == "s" || input == "d" {
            return CommandType::Scroll;
        }

        // Handle export command
        if input.starts_with("EXPORT") {
            return CommandType::Export;
        }
        
        // Handle validation command
        if input.starts_with("VALIDATE ") {
            let args = input[9..].trim();
            let parts: Vec<&str> = args.split_whitespace().collect();
            
            // Ensure we have exactly 2 parts (target and validation type)
            if parts.len() == 2 {
                let target = parts[0].trim();
                let validation_type = parts[1].trim();
                
                // Check if target is a cell range (contains ':')
                if target.contains(':') && self.is_valid_range(target) {
                    // Range validation - check validation type
                    if validation_type == "INT" || validation_type == "FLOAT" || 
                       validation_type == "STRING" || validation_type == "NONE" {
                        return CommandType::Validate;
                    }
                    
                    // Check for range validation (0..100)
                    if validation_type.contains("..") {
                        let range_parts: Vec<&str> = validation_type.split("..").collect();
                        if range_parts.len() == 2 && 
                           range_parts[0].parse::<f64>().is_ok() && 
                           range_parts[1].parse::<f64>().is_ok() {
                            return CommandType::Validate;
                        }
                    }
                }
                // Check if target is a single cell
                else if self.is_valid_cell(target) {
                    // Type validation (int, float, or string)
                    if validation_type == "INT" || validation_type == "FLOAT" || 
                       validation_type == "STRING" || validation_type == "NONE" {
                        return CommandType::Validate;
                    }
                    
                    // Range validation (0..100)
                    if validation_type.contains("..") {
                        let range_parts: Vec<&str> = validation_type.split("..").collect();
                        if range_parts.len() == 2 && 
                           range_parts[0].parse::<f64>().is_ok() && 
                           range_parts[1].parse::<f64>().is_ok() {
                            return CommandType::Validate;
                        }
                    }
                }
                // Check if target is a named range
                else if self.has_named_range(target) {
                    // Type validation (int, float, or string)
                    if validation_type == "INT" || validation_type == "FLOAT" || 
                       validation_type == "STRING" || validation_type == "NONE" {
                        return CommandType::Validate;
                    }
                    
                    // Range validation (0..100)
                    if validation_type.contains("..") {
                        let range_parts: Vec<&str> = validation_type.split("..").collect();
                        if range_parts.len() == 2 && 
                           range_parts[0].parse::<f64>().is_ok() && 
                           range_parts[1].parse::<f64>().is_ok() {
                            return CommandType::Validate;
                        }
                    }
                }
            }
            
            return CommandType::Invalid;
        }
        
        // Handle named range command
        if input.starts_with("NAME ") {
            let args = input[5..].trim();
            let parts: Vec<&str> = args.split_whitespace().collect();
            if parts.len() == 2 && self.is_valid_range(parts[0]) {
                // Check if name is valid (alphanumeric, not a cell reference)
                let name = parts[1];
                if !name.is_empty() && 
                   name.chars().all(|c| c.is_alphanumeric() || c == '_') &&
                   !name.chars().next().unwrap().is_ascii_digit() &&
                   !self.is_valid_cell(name) {
                    // Register the named range in our HashMap
                    self.add_named_range(name);
                    return CommandType::NameRange;
                }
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
            let expr = &input[equals_pos+1..].trim();
            
            // Check for function calls - standard library functions
            let function_prefixes = ["MIN(", "MAX(", "AVG(", "SUM(", "STDEV(", "SLEEP(", "SIN(", "COS(", "TAN(", "ASIN(", "ACOS(", "ATAN("];
            
            for &prefix in &function_prefixes {
                if expr.starts_with(prefix) {
                    // Check for proper function syntax (must have closing parenthesis)
                    if !expr.ends_with(')') {
                        return CommandType::Invalid;
                    }
                    
                    // For functions that require a range (all except SLEEP and trigonometric functions)
                    let func_name = &prefix[..prefix.len()-1]; // Remove the trailing '('
                    
                    if func_name == "SLEEP" || func_name == "SIN" || func_name == "COS" || func_name == "TAN" || func_name == "ASIN" || func_name == "ACOS" || func_name == "ATAN" {
                        // SLEEP and trigonometric functions require a cell reference or constant, not a range
                        let arg = &expr[func_name.len()+1..expr.len()-1].trim();
                        
                        // Ensure no colon (which would indicate a range)
                        if arg.contains(':') {
                            return CommandType::Invalid;
                        }
                    } else {
                        // Functions like MIN, MAX, AVG, SUM, STDEV require a valid range
                        let open_pos = expr.find('(').unwrap();
                        let close_pos = expr.rfind(')');
                        
                        if let Some(close_pos) = close_pos {
                            let range = &expr[open_pos+1..close_pos].trim();
                            
                            // Valid function name but invalid range
                            if !self.is_valid_range(range) {
                                return CommandType::InvalidRange;
                            }
                        }
                    }
                    
                    // Verify full function syntax with is_valid_function
                    if !self.is_valid_function(expr) {
                        return CommandType::Invalid;
                    }
                    
                    return CommandType::Function;
                }
            }
            
            // Check for arithmetic
            let arithmetic_ops = ['+', '-', '*', '/'];
            for op in arithmetic_ops.iter() {
                if expr.contains(*op) {
                    if self.is_valid_arithmetic(expr) {
                        return CommandType::Arithmetic;
                    } else {
                        return CommandType::Invalid;
                    }
                }
            }
            
            // Simple assignment
            if self.is_valid_signed_constant(expr) || self.is_valid_cell(expr) {
                return CommandType::Assignment;
            }
            
            // Check if it's a string assignment (enclosed in quotes)
            if self.is_string_literal(expr) {
                return CommandType::StringAssignment;
            }
        }
        
        CommandType::Invalid
    }
}

// Public API functions that match the C API
pub fn init_parser(rows: usize, cols: usize) -> Parser {
    Parser::new(rows, cols)
}

pub fn column_to_number(col_ref: &str) -> usize {
    Parser::column_to_number(col_ref)
}

pub fn is_valid_cell(parser: &Parser, cell: &str) -> bool {
    parser.is_valid_cell(cell)
}

pub fn is_valid_range(parser: &Parser, range: &str) -> bool {
    parser.is_valid_range(range)
}

pub fn is_valid_range_order(parser: &Parser, start_cell: &str, end_cell: &str) -> bool {
    parser.is_valid_range_order(start_cell, end_cell)
}

pub fn is_valid_signed_constant(parser: &Parser, s: &str) -> bool {
    parser.is_valid_signed_constant(s)
}

pub fn is_float(parser: &Parser, s: &str) -> bool {
    parser.is_float(s)
}

pub fn is_valid_arithmetic(parser: &Parser, expr: &str) -> bool {
    parser.is_valid_arithmetic(expr)
}

pub fn is_valid_function(parser: &Parser, expr: &str) -> bool {
    parser.is_valid_function(expr)
}

pub fn parse_command(parser: &mut Parser, input: &str) -> CommandType {
    parser.parse_command(input)
}

pub fn add_named_range(parser: &mut Parser, name: &str) {
    parser.add_named_range(name);
}

pub fn has_named_range(parser: &Parser, name: &str) -> bool {
    parser.has_named_range(name)
}