use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Write};
use crate::sheet::Sheet;
use crate::cell::CellValue;

// Define CellIndex to replace CellRef
pub type CellIndex = (usize, usize);

// Stack implementation
pub struct Stack {
    elements: Vec<CellIndex>,
}

// Queue implementation
pub struct Queue {
    elements: VecDeque<CellIndex>,
}

// Stack implementations
impl Stack {
    pub fn new() -> Self {
        Stack { elements: Vec::new() }
    }
    
    pub fn push(&mut self, index: CellIndex) {
        self.elements.push(index);
    }
    
    pub fn pop(&mut self) -> Option<CellIndex> {
        self.elements.pop()
    }
    
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

// Queue implementations
impl Queue {
    pub fn new() -> Self {
        Queue { elements: VecDeque::new() }
    }
    
    pub fn enqueue(&mut self, index: CellIndex) {
        self.elements.push_back(index);
    }
    
    pub fn dequeue(&mut self) -> Option<CellIndex> {
        self.elements.pop_front()
    }
    
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

// Public API functions
pub fn create_stack() -> Stack {
    Stack::new()
}

pub fn push(stack: &mut Stack, index: CellIndex) {
    stack.push(index);
}

pub fn pop(stack: &mut Stack) -> Option<CellIndex> {
    stack.pop()
}

pub fn is_stack_empty(stack: &Stack) -> bool {
    stack.is_empty()
}

pub fn create_queue() -> Queue {
    Queue::new()
}

pub fn enqueue(queue: &mut Queue, index: CellIndex) {
    queue.enqueue(index);
}

pub fn dequeue(queue: &mut Queue) -> Option<CellIndex> {
    queue.dequeue()
}

pub fn is_queue_empty(queue: &Queue) -> bool {
    queue.is_empty()
}

// Add this new function for CSV export
pub fn export_to_csv(sheet: &Sheet, filename: &str) -> io::Result<()> {
    let mut file = File::create(filename)?;
    
    // Get sheet dimensions
    let (rows, cols) = sheet.get_dimensions();
    
    // Write each row as a CSV line
    for row in 0..rows {
        let mut line = String::new();
        
        for col in 0..cols {
            // Add comma separator (except for first column)
            if col > 0 {
                line.push(',');
            }
            
            // Get cell value and format it properly for CSV
            if let Some(cell) = sheet.get_cell(row, col) {
                if cell.is_valid_value {
                    match &cell.value {
                        CellValue::Integer(i) => line.push_str(&i.to_string()),
                        CellValue::Float(f) => line.push_str(&f.to_string()),
                    }
                } else if cell.has_formula {
                    // For invalid cells with formulas, we could output an error indicator
                    line.push_str("#ERROR");
                }
                // Handle empty cells by just leaving the value empty between commas
            }
        }
        
        // Add newline and write to file
        line.push('\n');
        file.write_all(line.as_bytes())?;
    }
    
    Ok(())
}
