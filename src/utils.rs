use std::rc::Rc;
use std::cell::RefCell;
use std::collections::VecDeque;
use crate::cell::Cell;
use crate::sheet::Sheet;

// Type aliases
pub type CellRef = Rc<RefCell<Cell>>;

// Node structure (needed for compatibility with other code)
pub struct Node {
    pub cell: CellRef,
    pub next: Option<Box<Node>>,
}

// Stack implementation
pub struct Stack {
    elements: Vec<CellRef>,
}

// Queue implementation
pub struct Queue {
    elements: VecDeque<CellRef>,
}

// Stack implementations
impl Stack {
    pub fn new() -> Self {
        Stack { elements: Vec::new() }
    }
    
    pub fn push(&mut self, cell: CellRef) {
        self.elements.push(cell);
    }
    
    pub fn pop(&mut self) -> Option<CellRef> {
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
    
    pub fn enqueue(&mut self, cell: CellRef) {
        self.elements.push_back(cell);
    }
    
    pub fn dequeue(&mut self) -> Option<CellRef> {
        self.elements.pop_front()
    }
    
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

// Public API functions that match the C API
pub fn create_stack() -> Stack {
    Stack::new()
}

pub fn push(stack: &mut Stack, cell: CellRef) {
    stack.push(cell);
}

pub fn pop(stack: &mut Stack) -> Option<CellRef> {
    stack.pop()
}

pub fn is_stack_empty(stack: &Stack) -> bool {
    stack.is_empty()
}

pub fn free_stack(_stack: &mut Stack) {
    // No action needed - memory will be freed automatically
}

pub fn create_queue() -> Queue {
    Queue::new()
}

pub fn enqueue(queue: &mut Queue, cell: CellRef) {
    queue.enqueue(cell);
}

pub fn dequeue(queue: &mut Queue) -> Option<CellRef> {
    queue.dequeue()
}

pub fn is_queue_empty(queue: &Queue) -> bool {
    queue.is_empty()
}

pub fn free_queue(_queue: &mut Queue) {
    // No action needed - memory will be freed automatically
}

pub fn free_sheet(_sheet: &mut Sheet) {
    // No action needed - memory will be freed automatically
}