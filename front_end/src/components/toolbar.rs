use leptos::*;
use crate::models::SheetModel;
use leptos::logging::log;
use crate::components::find_replace::FindReplace;
use crate::components::graph::GraphDialog; // Add this import

#[component]
pub fn Toolbar(sheet_model: SheetModel) -> impl IntoView {
    // Create separate clones for each button
    let up_model = sheet_model.clone();
    let down_model = sheet_model.clone();
    let left_model = sheet_model.clone();
    let right_model = sheet_model.clone();
    let goto_model = sheet_model.clone();
    
    // Create separate clones for undo/redo actions and disabled properties
    let undo_click_model = sheet_model.clone();
    let undo_disabled_model = sheet_model.clone();
    let redo_click_model = sheet_model.clone();
    let redo_disabled_model = sheet_model.clone();
    
    // Create a signal for the cell navigation input
    let (cell_input, set_cell_input) = create_signal("".to_string());
    
    // Create signals to track if the goto input is active
    let goto_model_for_focus = goto_model.clone();
    let goto_model_for_blur = goto_model.clone();
    
    // Handler for input focus event - set dialog open state
    let on_goto_focus = move |_| {
        goto_model_for_focus.set_dialog_open(true);
    };
    
    // Handler for input blur event - reset dialog open state
    let on_goto_blur = move |_| {
        goto_model_for_blur.set_dialog_open(false);
    };
    
    // Handler for the cell navigation form submission
    let handle_goto = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        
        let target_cell = cell_input.get().trim().to_uppercase();
        if !target_cell.is_empty() {
            log!("Navigating to cell: {}", target_cell);
            goto_model.scroll_to_cell_gui(&target_cell);
            set_cell_input.set("".to_string()); // Clear the input after navigation
        }
    };
    
    view! {
        <div class="toolbar">
            <button class="button" 
                on:click=move |_| {
                    log!("UNDO button clicked!");
                    undo_click_model.undo();
                }
                prop:disabled={move || !undo_disabled_model.can_undo()}
                title="Undo (Ctrl+Z)"
            >
                "↩ Undo"
            </button>
            
            <button class="button" 
                on:click=move |_| {
                    log!("REDO button clicked!");
                    redo_click_model.redo();
                }
                prop:disabled={move || !redo_disabled_model.can_redo()}
                title="Redo (Ctrl+Y)"
            >
                "↪ Redo"
            </button>

            <button class="button" 
                on:click=move |_| {
                    log!("UP button clicked!");
                    up_model.scroll('w');
                }
            >
                "↑ Up"
            </button>
            <button class="button" 
                on:click=move |_| {
                    log!("DOWN button clicked!");
                    down_model.scroll('s');
                }
            >
                "↓ Down"
            </button>
            <button class="button" 
                on:click=move |_| {
                    log!("LEFT button clicked!");
                    left_model.scroll('a');
                }
            >
                "← Left"
            </button>
            <button class="button" 
                on:click=move |_| {
                    log!("RIGHT button clicked!");
                    right_model.scroll('d');
                }
            >
                "→ Right"
            </button>
            
            <div class="goto-container">
                <form on:submit=handle_goto class="goto-form">
                    <input 
                        type="text"
                        placeholder="Go to cell (e.g., A1)"
                        prop:value=cell_input
                        on:input=move |ev| set_cell_input.set(event_target_value(&ev))
                        on:focus=on_goto_focus
                        on:blur=on_goto_blur
                        class="goto-input"
                    />
                    <button type="submit" class="goto-button">Go</button>
                </form>
            </div>

            <FindReplace sheet_model={sheet_model.clone()} />
            <GraphDialog sheet_model={sheet_model.clone()} /> 
            
        </div>
    }
}