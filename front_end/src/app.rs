// This file contains the main application logic for the Leptos spreadsheet GUI. 
// It sets up the Leptos framework and the main rendering loop.

use leptos::*;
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
    let sheet_model = SheetModel::new(100, 26); // 100 rows, 26 columns (A-Z)
    log!("App initializing with new sheet model");
    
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
        <div class="container">
            <h1>"Spreadsheet"</h1>
             
            <HelpMenu />

            <button 
                class="theme-toggle" 
                on:click=toggle_theme 
                title="Toggle light/dark mode"
            >
                {move || if theme.get() == "dark" { "☀️" } else { "🌙" }}
            </button>
            
            <CommandBox sheet_model=sheet_model.clone() />
            <FormulaBar sheet_model=sheet_model.clone() />
            <StatusBox sheet_model=sheet_model.clone() />
            <Toolbar sheet_model=sheet_model.clone() />
            <Grid sheet_model=sheet_model.clone() />
        </div>
    }
}