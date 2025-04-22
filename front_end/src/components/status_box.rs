use leptos::*;
use crate::models::SheetModel;
use leptos::logging::log;

#[component]
pub fn StatusBox(sheet_model: SheetModel) -> impl IntoView {
    // Create a memo to react to status changes
    let status = create_memo(move |_| {
        let msg = sheet_model.status_message().get();
        log!("Status updated: {}", msg);
        msg
    });
    
    view! {
        <div class="status-box">
            <span>{move || status.get()}</span>
        </div>
    }
}