use leptos::*;
use crate::models::SheetModel;
use spreadsheet_backend::cell::{CellValue, ValidationRule};
use leptos::logging::log;

#[component]
pub fn Cell(
    #[prop(into)] cell_ref: String,
    #[prop(into)] value: CellValue,
    #[prop(into)] is_valid: bool,
    #[prop(into)] is_validation_error: bool,
    #[prop(into)] has_formula: bool,
    #[prop(into)] validation_rule: ValidationRule,
    sheet_model: SheetModel
) -> impl IntoView {
    // Format the value based on its type
    let display = move || {
        if !is_valid || is_validation_error {
            return "ERR".to_string();
        }
        
        match &value {
            CellValue::Integer(i) => i.to_string(),
            CellValue::Float(f) => {
                // Format float with up to 6 decimal places, removing trailing zeros
                let formatted = format!("{:.6}", f);
                formatted.trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
    };
    
    // Clone cell_ref for the memo closure
    let cell_ref_for_memo = cell_ref.clone();
    let model_for_memo = sheet_model.clone();
    
    // Track if this cell is selected
    let selected_cell = create_memo(move |_| {
        model_for_memo.selected_cell().get()
            .map_or(false, |sc| sc == cell_ref_for_memo)
    });
    
    let on_click = move |_| {
        log!("Cell clicked: {}", cell_ref);
        sheet_model.select_cell(&cell_ref);
    };
    
    view! {
        <div 
            class="cell"
            class:selected={move || selected_cell.get()}
            class:has-formula={has_formula}
            class:validation-error={is_validation_error}
            on:click=on_click
            title={move || {
                if is_validation_error {
                    match validation_rule {
                        ValidationRule::None => "Validation error".to_string(),
                        ValidationRule::Integer => "Must be an integer".to_string(),
                        ValidationRule::Float => "Must be a float".to_string(),
                        ValidationRule::Range(min, max) => format!("Value must be between {} and {}", min, max),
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
