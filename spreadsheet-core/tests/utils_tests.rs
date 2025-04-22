use spreadsheet_backend::utils::{
    create_stack, push, pop, is_stack_empty,
    create_queue, enqueue, dequeue, is_queue_empty
};

#[test]
fn test_stack_operations() {
    let mut stack = create_stack();
    assert!(is_stack_empty(&stack));
    
    // Push elements
    push(&mut stack, (1, 2));
    push(&mut stack, (3, 4));
    push(&mut stack, (5, 6));
    
    assert!(!is_stack_empty(&stack));
    
    // Pop elements in LIFO order
    assert_eq!(pop(&mut stack), Some((5, 6)));
    assert_eq!(pop(&mut stack), Some((3, 4)));
    assert_eq!(pop(&mut stack), Some((1, 2)));
    
    // Stack should be empty now
    assert!(is_stack_empty(&stack));
    assert_eq!(pop(&mut stack), None);
}

#[test]
fn test_queue_operations() {
    let mut queue = create_queue();
    assert!(is_queue_empty(&queue));
    
    // Enqueue elements
    enqueue(&mut queue, (1, 2));
    enqueue(&mut queue, (3, 4));
    enqueue(&mut queue, (5, 6));
    
    assert!(!is_queue_empty(&queue));
    
    // Dequeue elements in FIFO order
    assert_eq!(dequeue(&mut queue), Some((1, 2)));
    assert_eq!(dequeue(&mut queue), Some((3, 4)));
    assert_eq!(dequeue(&mut queue), Some((5, 6)));
    
    // Queue should be empty now
    assert!(is_queue_empty(&queue));
    assert_eq!(dequeue(&mut queue), None);
}

#[test]
fn test_stack_edge_cases() {
    let mut stack = create_stack();
    
    // Test empty stack
    assert!(is_stack_empty(&stack));
    assert_eq!(pop(&mut stack), None);
    
    // Test with one element
    push(&mut stack, (0, 0));
    assert!(!is_stack_empty(&stack));
    assert_eq!(pop(&mut stack), Some((0, 0)));
    assert!(is_stack_empty(&stack));
    
    // Test multiple push and pop operations
    for i in 0..100 {
        push(&mut stack, (i, i));
    }
    assert!(!is_stack_empty(&stack));
    
    // Pop in reverse order
    for i in (0..100).rev() {
        assert_eq!(pop(&mut stack), Some((i, i)));
    }
    assert!(is_stack_empty(&stack));
}

#[test]
fn test_queue_edge_cases() {
    let mut queue = create_queue();
    
    // Test empty queue
    assert!(is_queue_empty(&queue));
    assert_eq!(dequeue(&mut queue), None);
    
    // Test with one element
    enqueue(&mut queue, (0, 0));
    assert!(!is_queue_empty(&queue));
    assert_eq!(dequeue(&mut queue), Some((0, 0)));
    assert!(is_queue_empty(&queue));
    
    // Test multiple enqueue and dequeue operations
    for i in 0..100 {
        enqueue(&mut queue, (i, i));
    }
    assert!(!is_queue_empty(&queue));
    
    // Dequeue in FIFO order
    for i in 0..100 {
        assert_eq!(dequeue(&mut queue), Some((i, i)));
    }
    assert!(is_queue_empty(&queue));
}

#[test]
fn test_stack_operations_advanced() {
    let mut stack = create_stack();
    
    // Test empty stack properties
    assert!(is_stack_empty(&stack));
    assert_eq!(pop(&mut stack), None);
    
    // Test with large number of elements
    for i in 0..1000 {
        push(&mut stack, (i, i));
    }
    
    assert!(!is_stack_empty(&stack));
    
    // Test popping in LIFO order
    for i in (0..1000).rev() {
        assert_eq!(pop(&mut stack), Some((i, i)));
    }
    
    assert!(is_stack_empty(&stack));
}

#[test]
fn test_queue_operations_advanced() {
    let mut queue = create_queue();
    
    // Test empty queue properties
    assert!(is_queue_empty(&queue));
    assert_eq!(dequeue(&mut queue), None);
    
    // Test with large number of elements
    for i in 0..1000 {
        enqueue(&mut queue, (i, i));
    }
    
    assert!(!is_queue_empty(&queue));
    
    // Test dequeuing in FIFO order
    for i in 0..1000 {
        assert_eq!(dequeue(&mut queue), Some((i, i)));
    }
    
    assert!(is_queue_empty(&queue));
}