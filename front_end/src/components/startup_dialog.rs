use leptos::*;
use wasm_bindgen::JsCast;
use web_sys::{File, HtmlInputElement, Url, FileReader, Event, ProgressEvent};
use js_sys::{ArrayBuffer, Uint8Array};
use std::rc::Rc;
// Add the missing import for Closure
use wasm_bindgen::closure::Closure;

#[component]
pub fn StartupDialog(
    on_create_empty: Callback<(usize, usize)>,
    on_import_csv: Callback<Vec<Vec<String>>>,
) -> impl IntoView {
    let (show_rows_cols, set_show_rows_cols) = create_signal(false);
    let (rows, set_rows) = create_signal(10);
    let (cols, set_cols) = create_signal(10);
    let (error_message, set_error_message) = create_signal(String::new());
    let (loading, set_loading) = create_signal(false);
    
    let file_input_ref = create_node_ref::<html::Input>();
    
    // Add string signals to hold the raw input values
    let (rows_input, set_rows_input) = create_signal("10".to_string());
    let (cols_input, set_cols_input) = create_signal("10".to_string());
    
    let handle_file_change = move |_| {
        if let Some(input) = file_input_ref.get() {
            if let Some(files) = input.files() {
                if let Some(file) = files.get(0) {
                    set_loading.set(true);
                    set_error_message.set(String::new());
                    
                    let reader = FileReader::new().unwrap();
                    let reader_clone = reader.clone();
                    
                    // Create callbacks for the reader
                    let onload = Closure::wrap(Box::new(move |_e: ProgressEvent| {
                        set_loading.set(false);
                        
                        if let Ok(result) = reader_clone.result() {
                            if let Some(array_buffer) = result.dyn_ref::<ArrayBuffer>() {
                                let uint8_array = Uint8Array::new(array_buffer);
                                let len = uint8_array.length() as usize;
                                let mut data = vec![0; len];
                                uint8_array.copy_to(&mut data[..]);
                                
                                // Convert to string and parse CSV
                                if let Ok(csv_content) = String::from_utf8(data) {
                                    let parsed = parse_csv(&csv_content);
                                    if !parsed.is_empty() {
                                        on_import_csv.call(parsed);
                                    } else {
                                        set_error_message.set("The CSV file appears to be empty".to_string());
                                    }
                                } else {
                                    set_error_message.set("Failed to parse file as UTF-8 text".to_string());
                                }
                            }
                        } else {
                            set_error_message.set("Failed to read file".to_string());
                        }
                    }) as Box<dyn FnMut(ProgressEvent)>);
                    
                    let onerror = Closure::wrap(Box::new(move |_: Event| {
                        set_loading.set(false);
                        set_error_message.set("Error reading the file".to_string());
                    }) as Box<dyn FnMut(Event)>);
                    
                    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                    reader.set_onerror(Some(onerror.as_ref().unchecked_ref()));
                    
                    // Start reading the file
                    if let Err(_) = reader.read_as_array_buffer(&file) {
                        set_loading.set(false);
                        set_error_message.set("Failed to start reading the file".to_string());
                    }
                    
                    // Forget the closures to prevent them from being dropped
                    onload.forget();
                    onerror.forget();
                }
            }
        }
    };
    
    let create_with_dimensions = move |_| {
        on_create_empty.call((rows.get(), cols.get()));
    };
    
    view! {
        <div class="startup-dialog-overlay">
            <div class="startup-dialog">
                <h2>"Welcome to Spreadsheet"</h2>
                
                {move || error_message.get().is_empty().then(|| view! {
                    <p>"Please choose one of the following options:"</p>
                })}
                
                {move || (!error_message.get().is_empty()).then(|| view! {
                    <p class="error">{error_message.get()}</p>
                })}
                
                {move || loading.get().then(|| view! {
                    <p class="loading">"Loading your spreadsheet data..."</p>
                })}
                
                <div class="startup-options">
                    <div class="option">
                        <h3>"Option 1: Import CSV File"</h3>
                        <input 
                            type="file" 
                            accept=".csv" 
                            node_ref=file_input_ref
                            on:change=handle_file_change
                        />
                        <p class="option-hint">"Select a CSV file to import"</p>
                    </div>
                    
                    <div class="option">
                        <h3>"Option 2: Create New Spreadsheet"</h3>
                        {move || (!show_rows_cols.get()).then(|| view! {
                            <button 
                                class="primary-button"
                                on:click=move |_| set_show_rows_cols.set(true)
                            >
                                "Enter dimensions"
                            </button>
                        })}
                        
                        {move || show_rows_cols.get().then(|| view! {
                            <div class="dimensions-input">
                                <div class="input-group">
                                    <label for="rows">"Rows:"</label>
                                    <input 
                                        type="text" 
                                        id="rows"
                                        on:input=move |ev| {
                                            // Just store the raw input as a string
                                            set_rows_input.set(event_target_value(&ev));
                                        }
                                        prop:value={rows_input.get()}
                                        on:blur=move |_| {
                                            // Parse and validate on blur (when focus leaves the input)
                                            let parsed = rows_input.get().parse::<usize>().unwrap_or(10);
                                            let clamped = parsed.max(1).min(999);
                                            
                                            // Update both the display value and the actual row count
                                            set_rows_input.set(clamped.to_string());
                                            set_rows.set(clamped);
                                        }
                                    />
                                    <span class="limit-hint">"(1-999)"</span>
                                </div>
                                <div class="input-group">
                                    <label for="cols">"Columns:"</label>
                                    <input 
                                        type="text" 
                                        id="cols"
                                        on:input=move |ev| {
                                            // Just store the raw input as a string
                                            set_cols_input.set(event_target_value(&ev));
                                        }
                                        prop:value={cols_input.get()}
                                        on:blur=move |_| {
                                            // Parse and validate on blur (when focus leaves the input)
                                            let parsed = cols_input.get().parse::<usize>().unwrap_or(10);
                                            let clamped = parsed.max(1).min(18278);
                                            
                                            // Update both the display value and the actual column count
                                            set_cols_input.set(clamped.to_string());
                                            set_cols.set(clamped);
                                        }
                                    />
                                    <span class="limit-hint">"(1-18278)"</span>
                                </div>
                                <button 
                                    class="primary-button"
                                    on:click=move |ev| {
                                        // Final validation before creating the spreadsheet
                                        let r = rows_input.get().parse::<usize>().unwrap_or(10).max(1).min(999);
                                        let c = cols_input.get().parse::<usize>().unwrap_or(10).max(1).min(18278);
                                        
                                        // Update the actual dimension values
                                        set_rows.set(r);
                                        set_cols.set(c);
                                        
                                        create_with_dimensions(ev);  // Pass the event object
                                    }
                                >
                                    "Create Spreadsheet"
                                </button>
                            </div>
                        })}
                    </div>
                </div>
            </div>
        </div>
    }
}

// Helper function to parse CSV content
fn parse_csv(content: &str) -> Vec<Vec<String>> {
    let mut result = Vec::new();
    
    for line in content.lines() {
        let row = line
            .split(',')
            .map(|s| s.trim().to_string())
            .collect::<Vec<String>>();
        
        if !row.is_empty() {
            result.push(row);
        }
    }
    
    result
}