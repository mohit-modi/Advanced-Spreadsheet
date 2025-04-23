use leptos::*;
use crate::models::SheetModel;
use leptos::html::Input;
use leptos::logging::log;
use leptos::ev; // Import event descriptors

#[component]
pub fn CommandBox(sheet_model: SheetModel) -> impl IntoView {
    let (command, set_command) = create_signal("".to_string());
    let input_ref = create_node_ref::<Input>();
    
    // Keep track of the previous selected cell to detect changes
    let (prev_selected_cell, set_prev_selected_cell) = create_signal(None::<String>);
    
    // Clone for each closure to avoid ownership issues
    let sheet_model_for_memo = sheet_model.clone();
    
    // Track when a cell is selected to modify command behavior
    let selected_cell = create_memo(move |_| {
        sheet_model_for_memo.selected_cell().get()
    });
    
    // This effect executes commands when switching cells
    let sheet_model_for_cell_change = sheet_model.clone();
    let command_for_cell_change = command.clone();
    
    create_effect(move |_| {
        // Get the current selected cell
        let current_selected = selected_cell.get();
        let previous_selected = prev_selected_cell.get();
        
        // Check if we're changing cells and not just selecting initially
        if let (Some(prev), Some(current)) = (previous_selected.clone(), current_selected.clone()) {
            // Only proceed if the cell actually changed
            if prev != current {
                // Check if there's a command to execute
                let cmd = command_for_cell_change.get();
                if !cmd.trim().is_empty() {
                    // Execute the command for the PREVIOUS cell before changing
                    let formatted_cmd = format!("{}={}", prev, cmd);
                    log!("Auto-executing on cell change: {}", formatted_cmd);
                    sheet_model_for_cell_change.execute_command(&formatted_cmd);
                    
                    // Clear the command after execution
                    set_command.set("".to_string());
                }
            }
        }
        
        // Update prev_selected_cell with the current selection
        if current_selected != previous_selected {
            set_prev_selected_cell.set(current_selected);
        }
    });
    
    // Clone for effect closure
    let _sheet_model_for_effect = sheet_model.clone();
    let selected_cell_for_effect = selected_cell.clone();
    
    // Effect to focus the input when a cell is selected
    create_effect(move |_| {
        // This will re-run whenever selected_cell changes
        let _ = selected_cell_for_effect.get();
        
        // When a cell becomes selected, focus the input
        if selected_cell_for_effect.get().is_some() {
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        }
    });
    
    // Clone for keydown handler
    let sheet_model_for_keydown = sheet_model.clone();
    let selected_cell_for_keydown = selected_cell.clone();
    let command_for_keydown = command.clone();
    
    // Global key event listener to focus on command box when cell is selected
    let on_window_keydown = move |e: web_sys::KeyboardEvent| {
        // Skip if find/replace dialog is open
        if sheet_model_for_keydown.is_dialog_open() {
            return; // Don't interfere with dialog input
        }
        
        // Only handle keys when a cell is selected
        if selected_cell_for_keydown.get().is_some() {
            // Handle arrow keys for cell navigation
            match e.key().as_str() {
                "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" => {
                    // Prevent default scrolling behavior
                    e.prevent_default();
                    
                    // Navigate to adjacent cell based on arrow key
                    let direction = match e.key().as_str() {
                        "ArrowUp" => "up",
                        "ArrowDown" => "down",
                        "ArrowLeft" => "left",
                        "ArrowRight" => "right",
                        _ => unreachable!(),
                    };
                    
                    // Use the sheet model to navigate
                    sheet_model_for_keydown.navigate_selected_cell(direction);
                    return;
                },
                _ => {}
            }
                
            // Don't interfere with normal input handling if we're already focused
            if document_active_element_tag() == "INPUT" {
                return; // Let normal input handling work
            }
                
            // Handle regular keys
            if e.key().len() == 1 || e.key() == "Backspace" || e.key() == "Delete" {
                // Focus the input element
                if let Some(input) = input_ref.get() {
                    let _ = input.focus();
                    
                    // For the first keystroke, we need to set the value manually
                    // since the focus happens after the keystroke
                    if e.key().len() == 1 {
                        // Manually append the key to avoid losing the first character
                        let current = command_for_keydown.get();
                        set_command.set(format!("{}{}", current, e.key()));
                        e.prevent_default(); // Prevent double character
                    }
                }
            }
        }
    };
    
    // Add the event listener when the component is mounted
    window_event_listener(ev::keydown, on_window_keydown);
    
    // Clone for submit handler
    let sheet_model_for_submit = sheet_model.clone();
    let selected_cell_for_submit = selected_cell.clone();
    
    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        
        let cmd = command.get();
        if cmd.trim().is_empty() {
            return;
        }
        
        // Format command based on whether a cell is selected
        let formatted_cmd = if let Some(cell_ref) = selected_cell_for_submit.get() {
            // Cell is selected - format as cell assignment
            format!("{}={}", cell_ref, cmd)
        } else {
            // No cell selected - use command as-is
            cmd
        };
        
        log!("Executing command: {}", formatted_cmd);
        sheet_model_for_submit.execute_command(&formatted_cmd);
        
        // Clear the input after execution
        set_command.set("".to_string());
        
        // Keep focus in the input field
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
        }
    };
    
    // Display value for command - when showing value from a selected cell,
    // strip quotes from string values for easier editing
    let display_value = create_memo(move |_| {
        let cmd = command.get();
        
        // If this is just viewing (not editing) a string value, strip the quotes
        if selected_cell.get().is_some() && 
           sheet_model.is_string_value(&cmd) && 
           cmd.len() >= 2 {
            // Strip the quotes for display
            cmd[1..cmd.len()-1].to_string()
        } else {
            cmd
        }
    });
    
    view! {
        <form 
            class="command-box" 
            class:cell-edit-mode={move || selected_cell.get().is_some()}
            on:submit=on_submit
        >
            <input
                type="text"
                placeholder={move || if selected_cell.get().is_some() {
                    format!("Enter value for cell {}", selected_cell.get().unwrap())
                } else {
                    "Enter command".to_string()
                }}
                prop:value={move || display_value.get()}
                on:input=move |ev| {
                    // Just set the raw input value with no processing
                    set_command.set(event_target_value(&ev));
                }
                node_ref=input_ref
            />
            <button type="submit">Execute</button>
        </form>
    }
}

// Helper to check if the active element is an input
fn document_active_element_tag() -> String {
    let window = web_sys::window().expect("should have a window");
    let document = window.document().expect("should have a document");
    document
        .active_element()
        .map(|e| e.tag_name().to_lowercase())
        .unwrap_or_else(|| String::from(""))
}