use leptos::*;
use crate::models::SheetModel;
use leptos::logging::log;
use crate::components::find_replace::FindReplace; // Add this import

#[component]
pub fn Toolbar(sheet_model: SheetModel) -> impl IntoView {
    // Create separate clones for each button
    let up_model = sheet_model.clone();
    let down_model = sheet_model.clone();
    let left_model = sheet_model.clone();
    let right_model = sheet_model.clone();
    let goto_model = sheet_model.clone();
    let export_model = sheet_model.clone();
    
    // Create a signal for the cell navigation input
    let (cell_input, set_cell_input) = create_signal("".to_string());
    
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
    
    // Handler for the export button
    let handle_export = move |_| {
        log!("Export button clicked!");
        export_model.export_sheet();
    };
    
    view! {
        <div class="toolbar">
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
                        class="goto-input"
                    />
                    <button type="submit" class="goto-button">Go</button>
                </form>
            </div>
            
            <FindReplace sheet_model={sheet_model.clone()} />
            
            <div class="export-container">
                <button 
                    class="export-button"
                    on:click=handle_export
                >
                    "Export"
                </button>
            </div>
        </div>
    }
}