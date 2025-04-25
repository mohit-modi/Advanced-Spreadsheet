//! # Utils Module
//! 
//! This module provides utility data structures and functions used throughout the spreadsheet.
//! 
//! The primary data structures are:
//! 
//! - `Stack`: A last-in-first-out (LIFO) collection used for formula evaluation and cycle detection
//! - `Queue`: A first-in-first-out (FIFO) collection used for breadth-first traversal
//! 
//! Both structures store `CellIndex` values, which are (row, column) tuples representing
//! cell coordinates in the spreadsheet.
//! 
//! ## Examples
//! 
//! ### Using the Stack
//! 
//! ```
//! use spreadsheet_core::utils::{create_stack, push, pop, is_stack_empty};
//! 
//! // Create a new stack
//! let mut stack = create_stack();
//! 
//! // Push cell coordinates onto the stack
//! push(&mut stack, (0, 0));  // Push A1
//! push(&mut stack, (0, 1));  // Push B1
//! 
//! // Pop from the stack (LIFO order)
//! assert_eq!(pop(&mut stack), Some((0, 1))); // B1
//! assert_eq!(pop(&mut stack), Some((0, 0))); // A1
//! assert_eq!(pop(&mut stack), None);         // Stack is empty
//! 
//! assert!(is_stack_empty(&stack));
//! ```
//! 
//! ### Using the Queue
//! 
//! ```
//! use spreadsheet_core::utils::{create_queue, enqueue, dequeue, is_queue_empty};
//! 
//! // Create a new queue
//! let mut queue = create_queue();
//! 
//! // Enqueue cell coordinates
//! enqueue(&mut queue, (0, 0));  // Enqueue A1
//! enqueue(&mut queue, (0, 1));  // Enqueue B1
//! 
//! // Dequeue from the queue (FIFO order)
//! assert_eq!(dequeue(&mut queue), Some((0, 0))); // A1
//! assert_eq!(dequeue(&mut queue), Some((0, 1))); // B1
//! assert_eq!(dequeue(&mut queue), None);         // Queue is empty
//! 
//! assert!(is_queue_empty(&queue));
//! ```

use std::collections::VecDeque;

/// Type alias for cell coordinates as (row, column) tuple
pub type CellIndex = (usize, usize);

/// A stack data structure for storing cell coordinates
/// 
/// Uses a vector as the underlying storage with LIFO (Last In, First Out) behavior
pub struct Stack {
    elements: Vec<CellIndex>,
}

/// A queue data structure for storing cell coordinates
/// 
/// Uses a VecDeque as the underlying storage with FIFO (First In, First Out) behavior
pub struct Queue {
    elements: VecDeque<CellIndex>,
}

// Stack implementations
impl Stack {
    /// Creates a new, empty stack
    pub fn new() -> Self {
        Stack {
            elements: Vec::new(),
        }
    }

    /// Pushes a cell coordinate onto the top of the stack
    /// 
    /// # Arguments
    /// 
    /// * `index` - Cell coordinates as (row, column) tuple
    pub fn push(&mut self, index: CellIndex) {
        self.elements.push(index);
    }

    /// Removes and returns the top element from the stack
    /// 
    /// # Returns
    /// 
    /// * `Some(CellIndex)` if the stack is not empty
    /// * `None` if the stack is empty
    pub fn pop(&mut self) -> Option<CellIndex> {
        self.elements.pop()
    }

    /// Checks if the stack is empty
    /// 
    /// # Returns
    /// 
    /// * `true` if the stack contains no elements
    /// * `false` otherwise
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

impl Default for Stack {
    /// Provides a default empty stack
    fn default() -> Self {
        Self::new()
    }
}

// Queue implementations
impl Queue {
    /// Creates a new, empty queue
    pub fn new() -> Self {
        Queue {
            elements: VecDeque::new(),
        }
    }

    /// Adds an element to the back of the queue
    /// 
    /// # Arguments
    /// 
    /// * `index` - Cell coordinates as (row, column) tuple
    pub fn enqueue(&mut self, index: CellIndex) {
        self.elements.push_back(index);
    }

    /// Removes and returns the front element from the queue
    /// 
    /// # Returns
    /// 
    /// * `Some(CellIndex)` if the queue is not empty
    /// * `None` if the queue is empty
    pub fn dequeue(&mut self) -> Option<CellIndex> {
        self.elements.pop_front()
    }

    /// Checks if the queue is empty
    /// 
    /// # Returns
    /// 
    /// * `true` if the queue contains no elements
    /// * `false` otherwise
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

impl Default for Queue {
    /// Provides a default empty queue
    fn default() -> Self {
        Self::new()
    }
}

/// Creates and returns a new stack
/// 
/// # Returns
/// 
/// An empty stack ready for use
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

/// Creates and returns a new queue
/// 
/// # Returns
/// 
/// An empty queue ready for use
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
