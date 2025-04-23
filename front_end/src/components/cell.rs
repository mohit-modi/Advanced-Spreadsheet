use leptos::*;
use crate::models::SheetModel;
use spreadsheet_backend::cell::CellValue;
use leptos::html::Input;

#[component]
pub fn Cell(
    #[prop(into)] cell_ref: String,
    #[prop(into)] value: CellValue,
    #[prop(into)] is_valid: bool,
    #[prop(into)] is_validation_error: bool,
    #[prop(into)] has_formula: bool,
    #[prop(into)] validation_rule: Option<String>,
    sheet_model: SheetModel
) -> impl IntoView {
    // Clone the value before using it in closures
    let value_for_display = value.clone();
    let value_for_string_check = value.clone();
    
    // Format the value based on its type
    let display = move || {
        if !is_valid || is_validation_error {
            return "ERR".to_string();
        }
        
        match &value_for_display {
            CellValue::Integer(i) => i.to_string(),
            CellValue::Float(f) => {
                // Format float with up to 6 decimal places, removing trailing zeros
                let formatted = format!("{:.6}", f);
                formatted.trim_end_matches('0').trim_end_matches('.').to_string()
            },
            CellValue::String(s) => s.clone()
        }
    };
    
    // Check if the cell contains a string value
    let is_string_value = move || {
        match &value_for_string_check {
            CellValue::String(_) => true,
            _ => false
        }
    };
    
    // Clone everything needed before using in closures
    let cell_ref_for_memo = cell_ref.clone();
    let sheet_model_for_memo = sheet_model.clone();
    
    // Track if this cell is selected
    let selected_cell = create_memo(move |_| {
        sheet_model_for_memo.selected_cell().get()
            .map_or(false, |sc| sc == cell_ref_for_memo)
    });
    
    // Create new clones for found cell check
    let cell_ref_for_found = cell_ref.clone();
    let sheet_model_for_found = sheet_model.clone();
    
    // Check if this cell is the found cell from search
    let is_found_cell = create_memo(move |_| {
        sheet_model_for_found.is_found_cell(&cell_ref_for_found)
    });
    
    // Create new clones for click handler
    let cell_ref_for_click = cell_ref.clone();
    let sheet_model_for_click = sheet_model.clone();
    
    let on_click = move |_| {
        sheet_model_for_click.select_cell(&cell_ref_for_click);
    };
    
    view! {
        <div 
            class="cell"
            class:selected={move || selected_cell.get()}
            class:has-formula={has_formula}
            class:validation-error={is_validation_error}
            class:cell-string={is_string_value}
            class:found-match={move || is_found_cell.get()}
            on:click=on_click
            title={move || {
                if is_validation_error {
                    match &validation_rule {
                        Some(rule) => format!("Validation error: {}", rule),
                        None => "Validation error".to_string(),
                    }
                } else if has_formula {
                    "Has formula".to_string()
                } else {
                    "".to_string()
                }
            }}
        >
            {display}
        </div>
    }
}
