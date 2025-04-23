// This file contains the main application logic for the Leptos spreadsheet GUI. 
// It sets up the Leptos framework and the main rendering loop.

use leptos::*;
use spreadsheet_backend::{Sheet, Cell};
use crate::components::StartupDialog;
use crate::components::grid::Grid;
use crate::components::toolbar::Toolbar;
use crate::components::command_box::CommandBox;
use crate::components::status_box::StatusBox;
use crate::components::formula_bar::FormulaBar;
use crate::models::SheetModel;
use crate::components::help_menu::HelpMenu; // Import HelpMenu
use leptos::logging::log;

#[component]
pub fn App() -> impl IntoView {
    // State to control whether to show the startup dialog
    let (show_startup, set_show_startup) = create_signal(true);
    
    // Create a signal for the spreadsheet data
    let (sheet, set_sheet) = create_signal(None::<Sheet>);
    
    // Handle creating an empty spreadsheet
    let handle_create_empty = move |(rows, cols): (usize, usize)| {
        // Sheet::new returns Option<Sheet>, so we need to handle that
        if let Some(new_sheet) = Sheet::new(rows, cols) {
            set_sheet.set(Some(new_sheet));
            set_show_startup.set(false);
        } else {
            log!("Failed to create sheet with dimensions {}x{}", rows, cols);
        }
    };

    // Handle importing a CSV
    let handle_import_csv = move |data: Vec<Vec<String>>| {
        if data.is_empty() {
            return;
        }
        
        let rows = data.len();
        let cols = data.iter().map(|row| row.len()).max().unwrap_or(0);
        
        // Create a new sheet with the dimensions from the CSV
        if let Some(mut new_sheet) = Sheet::new(rows, cols) {
            // Fill the sheet with the CSV data
            for (r, row) in data.iter().enumerate() {
                for (c, value) in row.iter().enumerate() {
                    // Cell::new requires row and column indices, not just the value
                    let mut cell = Cell::new(r as i32, c as i32);
                    
                    // Set the cell value based on your Cell API
                    // This depends on how your Cell struct works
                    // For example, it might be something like:
                    if let Some(target_cell) = new_sheet.get_cell_mut(r, c) {
                        // Update the value of the existing cell
                        target_cell.value = if let Ok(int_val) = value.parse::<i32>() {
                            spreadsheet_backend::cell::CellValue::Integer(int_val)
                        } else if let Ok(float_val) = value.parse::<f64>() {
                            spreadsheet_backend::cell::CellValue::Float(float_val)
                        } else {
                            // Handle as a string value
                            // If it's quoted in the CSV, the quotes should already be handled by the CSV parser
                            spreadsheet_backend::cell::CellValue::String(value.clone())
                        };
                    }
                }
            }
            
            set_sheet.set(Some(new_sheet));
            set_show_startup.set(false);
        }
    };
    
    // Theme state
    let (theme, set_theme) = create_signal("light".to_string());
    
    // Initialize theme from localStorage if available
    create_effect(move |_| {
        // Try to get theme from localStorage
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(saved_theme)) = storage.get_item("spreadsheet_theme") {
                    // Check if it's dark theme before moving the string
                    let is_dark = &saved_theme == "dark";
                    
                    // Set the theme state
                    set_theme.set(saved_theme);
                    
                    // Apply theme to document
                    if let Some(document) = window.document() {
                        if let Some(html) = document.document_element() {
                            if is_dark {
                                let _ = html.set_attribute("data-theme", "dark");
                            } else {
                                let _ = html.remove_attribute("data-theme");
                            }
                        }
                    }
                }
            }
        }
    });
    
    // Toggle theme handler
    let toggle_theme = move |_| {
        let current = theme.get();
        let new_theme = if current == "light" { "dark" } else { "light" };
        
        // Update theme state - convert &str to String
        set_theme.set(new_theme.to_string());  // Convert &str to String
        
        // Apply theme to document
        if let Some(window) = web_sys::window() {
            // Save to localStorage
            if let Ok(Some(storage)) = window.local_storage() {
                // localStorage.setItem accepts &str directly
                let _ = storage.set_item("spreadsheet_theme", new_theme);
            }
            
            // Update data-theme attribute
            if let Some(document) = window.document() {
                if let Some(html) = document.document_element() {
                    if new_theme == "dark" {
                        let _ = html.set_attribute("data-theme", "dark");
                    } else {
                        let _ = html.remove_attribute("data-theme");
                    }
                }
            }
        }
        
        log!("Theme switched to: {}", new_theme);
    };
    
    view! {
        <div class="app-container">
            // Show the startup dialog only when needed
            {move || show_startup.get().then(|| view! {
                <StartupDialog
                    on_create_empty=Callback::from(handle_create_empty)
                    on_import_csv=Callback::from(handle_import_csv)
                />
            })}
            
            // Only show the spreadsheet when the startup dialog is dismissed
            {move || (!show_startup.get() && sheet.get().is_some()).then(|| view! {
                <div class="container">
                    <h1>"Spreadsheet"</h1>
                     
                    <button 
                        class="export-csv-button" 
                        on:click=move |_| {
                            log!("Export CSV button clicked!");
                            // Get a model instance to call export
                            if let Some(sheet_instance) = sheet.get() {
                                let shared_model = SheetModel::from_sheet(sheet_instance);
                                shared_model.export_sheet();
                            }
                        }
                        title="Export spreadsheet as CSV"
                    >
                        "EXPORT CSV"
                    </button>
                    <HelpMenu />

                    <button 
                        class="theme-toggle" 
                        on:click=toggle_theme 
                        title="Toggle light/dark mode"
                    >
                        {move || if theme.get() == "dark" { "☀️" } else { "🌙" }}
                    </button>
                    
                    // Create a single SheetModel that uses the dimensions from the user's sheet
                    {move || {
                        let sheet_instance = sheet.get().unwrap();
                        let (rows, cols) = sheet_instance.get_dimensions();
                        let shared_model = SheetModel::from_sheet(sheet_instance);
                        
                        view! {
                            <CommandBox sheet_model=shared_model.clone() />
                            <FormulaBar sheet_model=shared_model.clone() />
                            <StatusBox sheet_model=shared_model.clone() />
                            <Toolbar sheet_model=shared_model.clone() />
                            <Grid sheet_model=shared_model />
                        }
                    }}
                </div>
            })}
        </div>
    }
}