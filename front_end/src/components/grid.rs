use leptos::*;
use crate::models::SheetModel;
use crate::components::cell::Cell;
use leptos::logging::log;

#[component]
pub fn Grid(sheet_model: SheetModel) -> impl IntoView {
    // Clone for the memo
    let sheet_model_for_memo = sheet_model.clone();
    
    // This memo will now only recompute when sheet_model's internals change
    // through the sheet_version signal (not on a timer)
    let viewport_data = create_memo(move |_| {
        log!("Recomputing viewport data");
        sheet_model_for_memo.get_viewport_data()
    });
    
    view! {
        <div class="grid-container">
            <div class="grid">
                <div class="header-row">
                    <div class="corner-cell"></div>
                    {move || {
                        let data = viewport_data.get();
                        if data.is_empty() || data[0].is_empty() {
                            return view! { <></> }.into_view();
                        }
                        
                        // Extract column headers from the first row's cell references
                        let col_headers: Vec<_> = data[0]
                            .iter()
                            .map(|cell| {
                                let chars: Vec<_> = cell.cell_ref.chars().collect();
                                let col_part: String = chars.iter()
                                    .take_while(|c| c.is_alphabetic())
                                    .collect();
                                
                                view! {
                                    <div class="header-cell">{col_part}</div>
                                }
                            })
                            .collect();
                        
                        col_headers.into_view()
                    }}
                </div>
                
                {move || {
                    viewport_data.get().iter().enumerate().map(|(_row_idx, row)| {
                        let row_num = row.first().map(|cell| {
                            let chars: Vec<_> = cell.cell_ref.chars().collect();
                            let row_part: String = chars.iter()
                                .skip_while(|c| c.is_alphabetic())
                                .collect();
                            row_part
                        }).unwrap_or_default();
                        
                        view! {
                            <div class="row">
                                <div class="row-header">{row_num}</div>
                                {row.iter().map(|cell| {
                                    let cell_model = sheet_model.clone();
                                    view! {
                                        <Cell
                                            cell_ref={cell.cell_ref.clone()}
                                            value={cell.value.clone()}  // Add .clone() here
                                            is_valid={cell.is_valid}
                                            is_validation_error={cell.is_validation_error}
                                            has_formula={cell.has_formula}
                                            validation_rule={cell.validation_rule.clone()}
                                            sheet_model={cell_model}
                                        />
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                        }
                    }).collect::<Vec<_>>()
                }}
            </div>        
    </div>    }
}