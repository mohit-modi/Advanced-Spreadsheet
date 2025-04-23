use leptos::*;
use crate::models::SheetModel;
use leptos::logging::log;
use std::rc::Rc; // Add this import

#[derive(Clone, Debug)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub match_entire_cell: bool,
    pub search_formulas: bool,
}

impl Default for FindOptions {
    fn default() -> Self {
        FindOptions {
            case_sensitive: false,
            match_entire_cell: false,
            search_formulas: false,
        }
    }
}

#[component]
pub fn FindReplace(sheet_model: SheetModel) -> impl IntoView {
    let (find_text, set_find_text) = create_signal("".to_string());
    let (replace_text, set_replace_text) = create_signal("".to_string());
    let (show_dialog, set_show_dialog) = create_signal(false);
    
    // Find options
    let (case_sensitive, set_case_sensitive) = create_signal(false);
    let (match_entire_cell, set_match_entire_cell) = create_signal(false);
    let (search_formulas, set_search_formulas) = create_signal(false);
    
    // Track the current search position
    let (current_match, set_current_match) = create_signal(None::<String>);
    
    // Toggle dialog
    let toggle_dialog = move |_| {
        set_show_dialog.update(|v| *v = !*v);
        if !show_dialog.get() {
            // Reset search when closing
            set_current_match.set(None);
        }
    };
    
    // Create a function to get current options
    let get_options = move || -> FindOptions {
        FindOptions {
            case_sensitive: case_sensitive.get(),
            match_entire_cell: match_entire_cell.get(),
            search_formulas: search_formulas.get(),
        }
    };
    
    // Create a reference-counted closure that can be shared
    let find_next_fn = {
        let find_model = sheet_model.clone();
        let search_text_signal = find_text.clone();
        let current_match_signal = current_match.clone();
        let set_current_match_signal = set_current_match.clone();
        let get_options = get_options.clone();
        
        // Wrap in Rc so it can be cloned and shared
        Rc::new(move || {
            let search_text = search_text_signal.get();
            if search_text.is_empty() {
                return;
            }
            
            log!("Finding next occurrence of: {}", search_text);
            let options = get_options();
            
            if let Some(cell_ref) = find_model.find_next(&search_text, &options) {
                log!("Found match in cell: {}", cell_ref);
                find_model.select_cell(&cell_ref);
                set_current_match_signal.set(Some(cell_ref.clone()));
                find_model.status_message().set(format!("Found match in cell {}", cell_ref));
            } else if current_match_signal.get().is_some() {
                // Reset search if we've found something before
                log!("No more matches, restarting search");
                set_current_match_signal.set(None);
                if let Some(cell_ref) = find_model.find_next(&search_text, &options) {
                    log!("Found match in cell: {}", cell_ref);
                    find_model.select_cell(&cell_ref);
                    set_current_match_signal.set(Some(cell_ref.clone()));
                    find_model.status_message().set(format!("Found match in cell {}", cell_ref));
                } else {
                    find_model.status_message().set(format!("No matches found for '{}'", search_text));
                }
            } else {
                find_model.status_message().set(format!("No matches found for '{}'", search_text));
            }
        })
    };
    
    // Create closures that use the shared function
    let find_next_click = {
        let find_fn = find_next_fn.clone();
        move |_: web_sys::MouseEvent| {
            find_fn();
        }
    };
    
    let find_next_keydown = {
        let find_fn = find_next_fn.clone();
        move |e: web_sys::KeyboardEvent| {
            if e.key() == "Enter" {
                e.prevent_default();
                find_fn();
            }
        }
    };
    
    // Replace current match
    let replace_single = {
        let replace_model = sheet_model.clone();
        let replacement_text = replace_text.clone();
        let current_match_signal = current_match.clone();
        let find_fn = find_next_fn.clone();
        
        move |_| {
            if let Some(cell_ref) = current_match_signal.get() {
                log!("Replacing match in {}", cell_ref);
                replace_model.replace_current(&cell_ref, &replacement_text.get());
                
                // Find next match after replacing
                find_fn();
            }
        }
    };
    
    // Replace all matches
    let replace_all = {
        let replace_all_model = sheet_model.clone();
        let search_text_signal = find_text.clone();
        let replacement_text = replace_text.clone();
        let set_current_match_signal = set_current_match.clone();
        
        move |_| {
            let search_text = search_text_signal.get();
            let repl_text = replacement_text.get();
            if search_text.is_empty() {
                return;
            }
            
            log!("Replacing all occurrences of '{}' with '{}'", search_text, repl_text);
            let options = get_options();
            let count = replace_all_model.replace_all(&search_text, &repl_text, &options);
            replace_all_model.status_message().set(format!("Replaced {} occurrence(s)", count));
            
            // Reset search after replacing all
            set_current_match_signal.set(None);
        }
    };
    
    // Add keyboard shortcuts
    let window_events = window_event_listener(ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.ctrl_key() && e.key() == "f" {
            e.prevent_default();
            set_show_dialog.set(true);
        } else if show_dialog.get() && e.key() == "Escape" {
            set_show_dialog.set(false);
        }
    });
    
    // Button to show dialog
    let toggle_button = view! {
        <button 
            class="find-button toolbar-button"
            title="Find and Replace (Ctrl+F)"
            on:click=toggle_dialog
        >
            "Find"
        </button>
    };
    
    // Dialog view
    let dialog = view! {
        <div class="find-dialog" class:visible=move || show_dialog.get()>
            <div class="find-dialog-content">
                <h3>"Find and Replace"</h3>
                
                <div class="find-row">
                    <label>"Find:"</label>
                    <input 
                        type="text" 
                        prop:value=find_text
                        on:input=move |ev| set_find_text.set(event_target_value(&ev))
                        on:keydown=find_next_keydown
                    />
                    <button on:click=find_next_click title="Find Next (Enter)">
                        "Find Next"
                    </button>
                </div>
                
                <div class="replace-row">
                    <label>"Replace with:"</label>
                    <input 
                        type="text" 
                        prop:value=replace_text
                        on:input=move |ev| set_replace_text.set(event_target_value(&ev))
                    />
                    <button on:click=replace_single>
                        "Replace"
                    </button>
                    <button on:click=replace_all>
                        "Replace All"
                    </button>
                </div>
                
                <div class="options-row">
                    <div class="find-option">
                        <input 
                            type="checkbox" 
                            id="case-sensitive"
                            prop:checked=case_sensitive
                            on:change=move |ev| set_case_sensitive.set(event_target_checked(&ev))
                        />
                        <label for="case-sensitive">"Case sensitive"</label>
                    </div>
                    
                    <div class="find-option">
                        <input 
                            type="checkbox" 
                            id="match-entire-cell"
                            prop:checked=match_entire_cell
                            on:change=move |ev| set_match_entire_cell.set(event_target_checked(&ev))
                        />
                        <label for="match-entire-cell">"Match entire cell content"</label>
                    </div>
                    
                    <div class="find-option">
                        <input 
                            type="checkbox" 
                            id="search-formulas"
                            prop:checked=search_formulas
                            on:change=move |ev| set_search_formulas.set(event_target_checked(&ev))
                        />
                        <label for="search-formulas">"Search in formulas"</label>
                    </div>
                </div>
                
                <button class="close-button" on:click=toggle_dialog>
                    "Close"
                </button>
            </div>
        </div>
    };
    
    view! {
        <>
            {toggle_button}
            {dialog}
        </>
    }
}