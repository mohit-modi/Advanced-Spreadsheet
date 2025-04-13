use std::cmp::max;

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
    Arithmetic,      // Any arithmetic operation (+,-,*,/)
    Function,        // Any function (MIN,MAX,AVG,SUM,STDEV,SLEEP)
    Control,         // enable/disable output
    Exit,            // quit command
}

// Parser state
pub struct Parser {
    max_rows: usize,
    max_cols: usize,
    pub output_enabled: bool,
}

impl Parser {
    pub fn new(rows: usize, cols: usize) -> Self {
        let rows = if rows > 0 && rows <= MAX_ROW { rows } else { MAX_ROW };
        let cols = if cols > 0 && cols <= MAX_COL { cols } else { MAX_COL };
        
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
        index  // 1-based index as per C code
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
        let arg = &expr[open_paren_pos.unwrap()+1..close_paren_pos.unwrap()].trim();
        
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
        if func_name == "MIN" || func_name == "MAX" || func_name == "AVG" || 
           func_name == "SUM" || func_name == "STDEV" {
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
        
        if input.starts_with("scroll_to ") {
            let cell_ref = &input[10..].trim();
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
            let expr = &input[equals_pos+1..].trim();
            
            // Case: Function calls
            if expr.contains("MIN(") || expr.contains("MAX(") || 
               expr.contains("AVG(") || expr.contains("SUM(") || 
               expr.contains("STDEV(") {
                
                // Extract range
                let open_paren_pos = expr.find('(');
                let close_paren_pos = expr.rfind(')');
                
                if open_paren_pos.is_none() || close_paren_pos.is_none() || 
                   close_paren_pos.unwrap() <= open_paren_pos.unwrap() {
                    return CommandType::Invalid;
                }
                
                let range = &expr[open_paren_pos.unwrap()+1..close_paren_pos.unwrap()].trim();
                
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
            if first_char.is_ascii_alphabetic() {
                if !expr.contains('+') && !expr.contains('-') && 
                   !expr.contains('*') && !expr.contains('/') {
                    if self.is_valid_cell(expr) {
                        return CommandType::Assignment;
                    }
                    return CommandType::Invalid;
                }
            }
            
            // Assignment with signed constant
            if (first_char == '+' || first_char == '-') && 
               expr.chars().skip(1).all(|c| c.is_ascii_digit()) {
                return CommandType::Assignment;
            }
            
            // Assignment with unsigned constant
            if first_char.is_ascii_digit() && 
               expr.chars().all(|c| c.is_ascii_digit()) {
                return CommandType::Assignment;
            }
            
            // Case: Arithmetic operation
            if expr.contains('+') || expr.contains('-') || 
               expr.contains('*') || expr.contains('/') {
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

pub fn is_valid_arithmetic(parser: &Parser, expr: &str) -> bool {
    parser.is_valid_arithmetic(expr)
}

pub fn is// filepath: /home/cs1230286_home/rust_lab/src/parser.rs
use std::cmp::max;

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
    Arithmetic,      // Any arithmetic operation (+,-,*,/)
    Function,        // Any function (MIN,MAX,AVG,SUM,STDEV,SLEEP)
    Control,         // enable/disable output
    Exit,            // quit command
}

// Parser state
pub struct Parser {
    max_rows: usize,
    max_cols: usize,
    pub output_enabled: bool,
}

impl Parser {
    pub fn new(rows: usize, cols: usize) -> Self {
        let rows = if rows > 0 && rows <= MAX_ROW { rows } else { MAX_ROW };
        let cols = if cols > 0 && cols <= MAX_COL { cols } else { MAX_COL };
        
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
        index  // 1-based index as per C code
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
        let arg = &expr[open_paren_pos.unwrap()+1..close_paren_pos.unwrap()].trim();
        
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
        if func_name == "MIN" || func_name == "MAX" || func_name == "AVG" || 
           func_name == "SUM" || func_name == "STDEV" {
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
        
        if input.starts_with("scroll_to ") {
            let cell_ref = &input[10..].trim();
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
            let expr = &input[equals_pos+1..].trim();
            
            // Case: Function calls
            if expr.contains("MIN(") || expr.contains("MAX(") || 
               expr.contains("AVG(") || expr.contains("SUM(") || 
               expr.contains("STDEV(") {
                
                // Extract range
                let open_paren_pos = expr.find('(');
                let close_paren_pos = expr.rfind(')');
                
                if open_paren_pos.is_none() || close_paren_pos.is_none() || 
                   close_paren_pos.unwrap() <= open_paren_pos.unwrap() {
                    return CommandType::Invalid;
                }
                
                let range = &expr[open_paren_pos.unwrap()+1..close_paren_pos.unwrap()].trim();
                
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
            if first_char.is_ascii_alphabetic() {
                if !expr.contains('+') && !expr.contains('-') && 
                   !expr.contains('*') && !expr.contains('/') {
                    if self.is_valid_cell(expr) {
                        return CommandType::Assignment;
                    }
                    return CommandType::Invalid;
                }
            }
            
            // Assignment with signed constant
            if (first_char == '+' || first_char == '-') && 
               expr.chars().skip(1).all(|c| c.is_ascii_digit()) {
                return CommandType::Assignment;
            }
            
            // Assignment with unsigned constant
            if first_char.is_ascii_digit() && 
               expr.chars().all(|c| c.is_ascii_digit()) {
                return CommandType::Assignment;
            }
            
            // Case: Arithmetic operation
            if expr.contains('+') || expr.contains('-') || 
               expr.contains('*') || expr.contains('/') {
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

pub fn is_valid_arithmetic(parser: &Parser, expr: &str) -> bool {
    parser.is_valid_arithmetic(expr)
}

pub fn is