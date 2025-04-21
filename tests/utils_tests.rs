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