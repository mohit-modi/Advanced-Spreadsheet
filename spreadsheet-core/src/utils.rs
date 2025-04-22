use std::collections::VecDeque;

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

impl Default for Stack {
    fn default() -> Self {
        Self::new()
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

impl Default for Queue {
    fn default() -> Self {
        Self::new()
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
