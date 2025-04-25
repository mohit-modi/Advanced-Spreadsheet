use crate::cell::CellValue;
use crate::sheet::Sheet;
use std::collections::VecDeque;

// Define CellIndex to replace CellRef
pub type CellIndex = (usize, usize);

// Stack implementation
pub struct Stack {
    elements: Vec<CellIndex>,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

// Queue implementation
pub struct Queue {
    elements: VecDeque<CellIndex>,
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

// Stack implementations
impl Stack {
    pub fn new() -> Self {
        Stack {
            elements: Vec::new(),
        }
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
        Queue {
            elements: VecDeque::new(),
        }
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
pub fn export_to_csv(sheet: &Sheet, filename: &str) -> Result<(), std::io::Error> {
    use std::fs::File;
    use std::io::Write;

    let mut file = File::create(filename)?;
    let (rows, cols) = sheet.get_dimensions();
    for r in 0..rows {
        let mut row_str = String::new();

        for c in 0..cols {
            if c > 0 {
                row_str.push(',');
            }

            if let Some(cell) = sheet.get_cell(r, c) {
                if !cell.is_valid_value {
                    row_str.push_str("ERROR");
                } else {
                    match &cell.value {
                        CellValue::Integer(i) => row_str.push_str(&i.to_string()),
                        CellValue::Float(f) => row_str.push_str(&f.to_string()),
                        CellValue::String(s) => {
                            // Properly escape quotes in CSV format
                            let escaped = s.replace("\"", "\"\"");
                            row_str.push_str(&format!("\"{}\"", escaped));
                        }
                    }
                }
            } else {
                row_str.push('0');
            }
        }

        writeln!(file, "{}", row_str)?;
    }

    Ok(())
}
