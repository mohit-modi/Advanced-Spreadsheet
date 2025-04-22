use leptos::*;

#[component]
pub fn HelpMenu() -> impl IntoView {
    let (show, set_show) = create_signal(false);
    
    let toggle_help = move |_| {
        set_show.update(|show| *show = !*show);
    };
    
    let close_help = move |_| {
        set_show.set(false);
    };
    
    view! {
        <>
            <button 
                class="help-button" 
                on:click=toggle_help
                title="Help"
            >
                "Help"
            </button>
            
            <div class="help-overlay" class:visible=move || show.get() on:click=close_help>
                <div class="help-content" on:click=move |e| e.stop_propagation()>
                    <div class="help-header">
                        <h2>"Spreadsheet Help"</h2>
                        <button class="close-help" on:click=close_help>"×"</button>
                    </div>
                    
                    <div class="help-body">
                        <h3>"Navigation"</h3>
                        <ul>
                            <li>"Use arrow buttons in the toolbar to scroll the sheet view"</li>
                            <li>"Enter a cell reference (e.g., A1) in the 'Go to cell' box to jump to that cell"</li>
                            <li>"Click on any cell to select it"</li>
                            <li>"Use arrow keys to navigate between cells when a cell is selected"</li>
                        </ul>
                        
                        <h3>"Editing Cells"</h3>
                        <ul>
                            <li>"Click a cell to select it, then type to edit its value"</li>
                            <li>"Type directly in the command box to enter a value for the selected cell"</li>
                            <li>"To enter a formula, start with an equals sign (e.g., =A1+B1)"</li>
                            <li>"Press Enter or click Execute to confirm your input"</li>
                        </ul>
                        
                        <h3>"Formulas"</h3>
                        <ul>
                            <li>"Basic operations: =A1+B1, =C1-D1, =E1*F1, =G1/H1"</li>
                            <li>"Functions: =SUM(A1:A10), =AVG(B1:B5), =MIN(C1:C5), =MAX(D1:D5), =STDEV(E1:E10)"</li>
                            <li>"Cell references automatically update when used in formulas"</li>
                        </ul>
                        
                        <h3>"Commands"</h3>
                        <ul>
                            <li>"To set a cell value directly: A1=10 or B2=\"Hello\""</li>
                            <li>"To clear a cell: A1="</li>
                        </ul>
                        
                        <h3>"Keyboard Shortcuts"</h3>
                        <ul>
                            <li>"Arrow keys: Navigate between cells"</li>
                            <li>"Enter: Confirm cell input"</li>
                            <li>"Escape: Cancel cell editing"</li>
                        </ul>
                    </div>
                </div>
            </div>
        </>
    }
}