use crate::models::SheetModel;
use leptos::logging::log;
use leptos::*;

#[component]
pub fn FormulaBar(sheet_model: SheetModel) -> impl IntoView {
    // Clone sheet_model for the formula memo
    let formula_model = sheet_model.clone();

    // Create a memo to reactively track the current formula
    let formula = create_memo(move |_| {
        // Get the selected cell reference
        // Also read the sheet_version to create a dependency on sheet changes
        let sheet_version = formula_model.sheet_version().get();

        if let Some(cell_ref) = formula_model.selected_cell().get() {
            // Get the cell's formula from the sheet model
            let cell_formula = formula_model.get_cell_formula(&cell_ref);
            log!(
                "Displaying formula for {} (sheet version {}): {}",
                cell_ref,
                sheet_version,
                cell_formula
            );
            cell_formula
        } else {
            // No cell selected
            "".to_string()
        }
    });

    // Clone again for cell reference display
    let ref_model = sheet_model.clone();

    view! {
        <div class="formula-bar">
            <div class="cell-reference">
                {move || ref_model.selected_cell().get().unwrap_or_default()}
            </div>
            <div class="formula-display">
                {move || formula.get()}
            </div>
        </div>
    }
}
