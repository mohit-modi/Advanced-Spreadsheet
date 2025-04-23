use leptos::*;
use spreadsheet_backend::sheet::{Sheet, create_sheet, scroll_viewport, scroll_to_cell};
use spreadsheet_backend::parser::{CommandType, init_parser, parse_command, add_named_range};
use spreadsheet_backend::formula::{evaluate_assignment, evaluate_arithmetic, evaluate_function, define_named_range, validate_cells};
use spreadsheet_backend::cell::CellValue;
use spreadsheet_backend::Cell; // Add this import
use std::rc::Rc;
use std::cell::RefCell;
use leptos::logging::log;
use wasm_bindgen::JsCast; // Add this import
use crate::components::find_replace::FindOptions;

const MAX_VIEW_ROWS: usize = 10;
const MAX_VIEW_COLS: usize = 10;

// Helper function to get current time in milliseconds
fn now_ms() -> f64 {
    let window = web_sys::window().expect("should have a window");
    let performance = window
        .performance()
        .expect("performance should be available");
    performance.now()
}

#[derive(Clone)]
pub struct SheetModel {
    sheet: Rc<RefCell<Sheet>>,
    selected_cell: RwSignal<Option<String>>,
    status_message: RwSignal<String>,
    view_row: RwSignal<usize>,
    view_col: RwSignal<usize>,
    found_cell: RwSignal<Option<String>>,
    dialog_open: RwSignal<bool>, // New field to track dialog state
    rows: usize,
    cols: usize,
    parser: Rc<RefCell<spreadsheet_backend::parser::Parser>>,
    last_execution_time: RwSignal<f64>,
    sheet_version: RwSignal<u64>,
    undo_stack: RwSignal<Vec<Sheet>>,    // Previous versions for undo
    redo_stack: RwSignal<Vec<Sheet>>,    // Future versions for redo
    max_history_size: usize,             // Limit history to 15 versions
}

impl SheetModel {
    fn save_state_for_undo(&self) {
        let current_sheet = self.sheet.borrow().clone();
        
        self.undo_stack.update(|stack| {
            stack.push(current_sheet);
            
            // Trim history if it exceeds max size
            if stack.len() > self.max_history_size {
                stack.remove(0);  // Remove oldest entry
            }
        });
        
        // Clear redo stack when a new action occurs
        self.redo_stack.update(|stack| stack.clear());
    }

    pub fn new(rows: usize, cols: usize) -> Self {
        let sheet = create_sheet(rows, cols).expect("Failed to create sheet");
        let parser = init_parser(rows, cols);
        
        SheetModel {
            sheet: Rc::new(RefCell::new(sheet)),
            selected_cell: create_rw_signal(None),
            status_message: create_rw_signal("Ready".to_string()),
            view_row: create_rw_signal(0),
            view_col: create_rw_signal(0),
            found_cell: create_rw_signal(None),
            dialog_open: create_rw_signal(false), // Initialize to false
            rows,
            cols,
            parser: Rc::new(RefCell::new(parser)),
            last_execution_time: create_rw_signal(0.0),
            sheet_version: create_rw_signal(0),
            undo_stack: create_rw_signal(Vec::new()),
            redo_stack: create_rw_signal(Vec::new()),
            max_history_size: 15, // Default to 15 history states
        }
    }

    pub fn from_sheet(sheet: Sheet) -> Self {
        let (rows, cols) = sheet.get_dimensions();
        let parser = init_parser(rows, cols);
        
        SheetModel {
            sheet: Rc::new(RefCell::new(sheet)),
            selected_cell: create_rw_signal(None),
            status_message: create_rw_signal("Ready".to_string()),
            view_row: create_rw_signal(0),
            view_col: create_rw_signal(0),
            found_cell: create_rw_signal(None),
            dialog_open: create_rw_signal(false), // Initialize to false
            rows,
            cols,
            parser: Rc::new(RefCell::new(parser)),
            last_execution_time: create_rw_signal(0.0),
            sheet_version: create_rw_signal(0),
            undo_stack: create_rw_signal(Vec::new()),
            redo_stack: create_rw_signal(Vec::new()),
            max_history_size: 15, // Default to 15 history states
        }
    }

    fn mark_sheet_changed(&self) {
        log!("Sheet changed - updating version");
        self.sheet_version.update(|v| *v += 1);
    }
    
    pub fn execute_command(&self, command: &str) {
        log!("Executing command: {}", command);

        self.save_state_for_undo();
        // Use web-based timing
        let start_time = now_ms();
        
        let mut parser = self.parser.borrow_mut();
        let command_type = parse_command(&mut *parser, command);
        log!("Command type: {:?}", command_type);
        
        let mut status = "(ok)".to_string();
        
        // IMPORTANT: Create a limited scope for mutable borrowing
        {
            let mut sheet = self.sheet.borrow_mut();
            
            match command_type {
                CommandType::Scroll => {
                    log!("Processing scroll command");
                    if let Some(c) = command.chars().next() {
                        scroll_viewport(&mut sheet, c);
                        // Note: we update view position AFTER releasing borrow
                    }
                },
                CommandType::ScrollTo => {
                    log!("Processing scroll_to command");
                    let cell_ref = command[10..].trim();
                    scroll_to_cell(&mut sheet, cell_ref);
                    // Note: we update view position AFTER releasing borrow
                },
                CommandType::Assignment => {
                    log!("Processing assignment command");
                    if !evaluate_assignment(&mut *sheet, command, false) {
                        status = "(cyclic dependency)".to_string();
                    }
                },
                CommandType::Arithmetic => {
                    log!("Processing arithmetic command");
                    if !evaluate_arithmetic(&mut *sheet, command, false) {
                        status = "(cyclic dependency)".to_string();
                    }
                },
                CommandType::Function => {
                    log!("Processing function command");
                    if !evaluate_function(&mut *sheet, command, false) {
                        status = "(cyclic dependency)".to_string();
                    }
                },
                CommandType::StringAssignment => {
                    log!("Processing string assignment command");
                    if !spreadsheet_backend::formula::evaluate_string_assignment(&mut *sheet, command, false) {
                        status = "(cyclic dependency)".to_string();
                    }
                },
                CommandType::Control => {
                    log!("Processing control command");
                    if command == "enable_output" {
                        status = "(output enabled)".to_string();
                    } else {
                        status = "(output disabled)".to_string();
                    }
                },
                CommandType::Exit => {
                    log!("Processing exit command");
                    status = "(exit requested)".to_string();
                },
                CommandType::Invalid => {
                    log!("Invalid command");
                    
                    status = "(unrecognised cmd)".to_string();
                },
                CommandType::InvalidRange => {
                    log!("Invalid range");
                    status = "(invalid range)".to_string();
                },
                CommandType::Validate => {
                    log!("Processing validation command");
                    if !validate_cells(&mut sheet, command) {
                        status = "(invalid validation)".to_string();
                    } else {
                        status = "(validation applied)".to_string();
                    }
                },
                CommandType::NameRange => {
                    log!("Processing named range command");
                    if !define_named_range(&mut sheet, command) {
                        status = "(invalid named range)".to_string();
                    } else {
                        // Extract the name from the command
                        let name = command.split_whitespace().nth(2).unwrap_or("");
                        // Register in parser (need a separate borrow scope)
                        add_named_range(&mut *parser, name);
                        
                        status = format!("(named range '{}' defined)", name);
                    }
                },
                CommandType::Export => {
                    log!("Processing export command");
                    self.export_sheet();
                },
            }
            
            // Now update our internal view position state
            // while we still have the sheet borrowed
            if matches!(command_type, CommandType::Scroll | CommandType::ScrollTo) {
                self.view_row.set(sheet.get_view_row());
                self.view_col.set(sheet.get_view_col());
            }
        } // Sheet borrow is released here
        
        // Calculate elapsed time
        let elapsed_ms = now_ms() - start_time;
        self.last_execution_time.set(elapsed_ms / 1000.0);
        
        // Update status message
        let status_text = format!("[{:.1}ms] {}", elapsed_ms, status);
        self.status_message.set(status_text);
        
        // Mark sheet changed to trigger UI updates
        // Now safe because sheet borrow has been released
        self.mark_sheet_changed();
    }
    
    
    pub fn scroll(&self, direction: char) {
        log!("Scrolling: {}", direction);
        
        // IMPORTANT: Use a smaller scope for the mutable borrow
        let (new_row, new_col) = {
            let mut sheet = self.sheet.borrow_mut();
            scroll_viewport(&mut sheet, direction);
            
            // Extract the values we need before dropping the mutable borrow
            let row = sheet.get_view_row();
            let col = sheet.get_view_col();
            (row, col)
        }; // mutable borrow ends here
        
        // Now update the signals outside the mutable borrow scope
        self.view_row.set(new_row);
        self.view_col.set(new_col);
        
        // Update status message
        self.status_message.set(format!("Scrolled {}", match direction {
            'w' => "up",
            's' => "down",
            'a' => "left",
            'd' => "right",
            _ => "unknown direction"
        }));
        
        // Mark sheet changed outside the mutable borrow scope
        self.mark_sheet_changed();
    }
    
    pub fn select_cell(&self, cell_ref: &str) {
        let current = self.selected_cell.get();
        
        if current.as_ref().map_or(false, |c| c == cell_ref) {
            self.selected_cell.set(None);
            self.status_message.set("Cell deselected".to_string());
        } else {
            self.selected_cell.set(Some(cell_ref.to_string()));
            self.status_message.set(format!("Selected cell: {}", cell_ref));
        }
    }
    
    pub fn get_viewport_data(&self) -> Vec<Vec<CellData>> {
        // Read version to establish reactivity dependency
        let version = self.sheet_version.get();
        log!("Getting viewport data (version: {})", version);
        
        // Create a local copy of the data to avoid borrowing issues
        let view_data = {
            let sheet = self.sheet.borrow(); // Immutable borrow
            let view_row = self.view_row.get();
            let view_col = self.view_col.get();
            
            let mut result = Vec::with_capacity(MAX_VIEW_ROWS);
            
            for r in view_row..(view_row + MAX_VIEW_ROWS) {
                if r >= self.rows {
                    break;
                }
                
                let mut row_data = Vec::with_capacity(MAX_VIEW_COLS);
                
                for c in view_col..(view_col + MAX_VIEW_COLS) {
                    if c >= self.cols {
                        break;
                    }
                    
                    if let Some(cell) = sheet.get_cell(r, c) {
                        let cell_ref = format!("{}{}", Self::column_to_letter(c), r + 1);
                        
                        row_data.push(CellData {
                            cell_ref,
                            value: cell.value.clone(),
                            is_valid: cell.is_valid_value,
                            is_validation_error: cell.is_invalid_due_to_validation,
                            has_formula: cell.has_formula,
                            validation_rule: cell.validation_rule.clone(),
                        });
                    }
                }
                
                result.push(row_data);
            }
            
            result
        };
        
        view_data
    }
    
    pub fn column_to_letter(col: usize) -> String {
        if col < 26 {
            return String::from((b'A' + col as u8) as char);
        } else if col < 26 * 26 + 26 {
            let first = (b'A' + (col / 26) as u8 - 1) as char;
            let second = (b'A' + (col % 26) as u8) as char;
            return format!("{}{}", first, second);
        } else {
            let first = (b'A' + ((col - 26 - (26 * 26)) / (26 * 26)) as u8) as char;
            let second = (b'A' + ((col - 26) % (26 * 26) / 26) as u8) as char;
            let third = (b'A' + (col % 26) as u8) as char;
            return format!("{}{}{}", first, second, third);
        }
    }
    
    pub fn status_message(&self) -> RwSignal<String> {
        self.status_message
    }

    pub fn selected_cell(&self) -> ReadSignal<Option<String>> {
        self.selected_cell.read_only()
    }

    pub fn get_cell_formula(&self, cell_ref: &str) -> String {
        // Safely get the cell's formula from the backend
        let sheet = self.sheet.borrow();
        
        // Parse cell reference to get row and column indices
        if let Some((row, col)) = self.parse_cell_reference(cell_ref) {
            // Make sure row and col are non-negative before converting to usize
            if row >= 0 && col >= 0 {
                // Convert i32 to usize safely
                let row_usize = row as usize;
                let col_usize = col as usize;
                
                // Access the cell (now with direct reference)
                if let Some(cell) = sheet.get_cell(row_usize, col_usize) {
                    // Return the formula if it exists
                    if cell.has_formula {
                        return cell.formula.as_ref().unwrap_or(&"".to_string()).clone();
                    } else {
                        // Convert the CellValue to string based on its type
                        return match &cell.value {
                            spreadsheet_backend::cell::CellValue::Integer(i) => i.to_string(),
                            spreadsheet_backend::cell::CellValue::Float(f) => f.to_string(),
                            spreadsheet_backend::cell::CellValue::String(s) => format!("\"{}\"", s),
                        };
                    }
                }
            }
        }
        
        // Return empty string if cell ref is invalid
        "".to_string()
    }
    
    fn parse_cell_reference(&self, cell_ref: &str) -> Option<(i32, i32)> {
        // Use the backend's parse_cell_ref function and convert to i32
        if let Some((row, col)) = spreadsheet_backend::sheet::parse_cell_ref(cell_ref) {
            return Some((row as i32, col as i32));
        }
        None
    }

    pub fn scroll_to_cell_gui(&self, cell_ref: &str) {
        log!("GUI scrolling to cell: {}", cell_ref);
        
        // Parse the cell reference using the backend's function
        if let Some((row, col)) = spreadsheet_backend::sheet::parse_cell_ref(cell_ref) {
            log!("Target position: row={}, col={}", row, col);
            
            // Set view position directly in the model
            self.view_row.set(row);
            self.view_col.set(col);
            
            // Update status message
            self.status_message.set(format!("Scrolled to {}", cell_ref));
            
            // Trigger UI update
            self.mark_sheet_changed();
        } else {
            self.status_message.set(format!("Invalid cell reference: {}", cell_ref));
        }
    }

    pub fn sheet_version(&self) -> ReadSignal<u64> {
        self.sheet_version.read_only()
    }

    pub fn navigate_selected_cell(&self, direction: &str) {
        // First, check if we have a selected cell
        let current_cell = match self.selected_cell.get() {
            Some(cell) => cell,
            None => return,
        };
        
        // Parse the current cell reference to get row and column
        if let Some((row, col)) = self.parse_cell_reference(&current_cell) {
            // Convert to usize for calculations (we know they're non-negative already)
            let row = row as usize;
            let col = col as usize;
            
            // Calculate the new cell position based on direction
            let (new_row, new_col) = match direction {
                "up" => {
                    if row > 0 {
                        (row - 1, col)
                    } else {
                        return // Already at top
                    }
                },
                "down" => {
                    if row < self.rows - 1 {
                        (row + 1, col)
                    } else {
                        return // Already at bottom
                    }
                },
                "left" => {
                    if col > 0 {
                        (row, col - 1)
                    } else {
                        return // Already at leftmost
                    }
                },
                "right" => {
                    if col < self.cols - 1 {
                        (row, col + 1)
                    } else {
                        return // Already at rightmost
                    }
                },
                _ => return,
            };
            
            // Generate the new cell reference
            let new_cell_ref = format!("{}{}", Self::column_to_letter(new_col), new_row + 1);
            
            // Log the navigation
            log!("Navigating from {} to {}", current_cell, new_cell_ref);
            
            // Select the new cell
            self.select_cell(&new_cell_ref);
            
            // If the new cell is outside the viewport, scroll to it
            let view_row = self.view_row.get();
            let view_col = self.view_col.get();
            
            if new_row < view_row || new_row >= view_row + MAX_VIEW_ROWS ||
               new_col < view_col || new_col >= view_col + MAX_VIEW_COLS {
                self.scroll_to_cell_gui(&new_cell_ref);
            }
        }
    }

    pub fn export_sheet(&self) {
        // 1. Generate CSV content from the current sheet data
        let csv_content = self.generate_csv_content();
        log!("Generated CSV content: {}", csv_content);
        
        // 2. Create a Blob with the CSV content
        let window = web_sys::window().expect("No global window exists");
        let document = window.document().expect("No document exists");
        
        // Use JavaScript interop to create a downloadable link
        let blob = web_sys::Blob::new_with_str_sequence(
            &js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&csv_content))
        ).expect("Could not create blob");
        
        let url = web_sys::Url::create_object_url_with_blob(&blob)
            .expect("Could not create object URL");
        
        // Create and click a download link
        let a = document.create_element("a").expect("Could not create anchor element");
        a.set_attribute("href", &url).expect("Could not set href");
        a.set_attribute("download", "spreadsheet.csv").expect("Could not set download attribute");
        a.set_attribute("style", "display: none").expect("Could not set style");
        
        document.body().expect("No body exists").append_child(&a).expect("Could not append anchor");
        let a: web_sys::HtmlElement = a.dyn_into().expect("Not an HTML element");
        a.click();
        
        // Clean up
        document.body().expect("No body exists").remove_child(&a).expect("Could not remove anchor");
        web_sys::Url::revoke_object_url(&url).expect("Could not revoke object URL");
        
        log!("Exported spreadsheet to CSV");
        self.status_message.set("Spreadsheet exported to CSV".to_string());
    }

    fn generate_csv_content(&self) -> String {
        let mut csv = String::new();
        let sheet = self.sheet.borrow();
        
        // Get the full sheet dimensions 
        let rows = self.rows;
        let cols = self.cols;
        
        // Generate CSV for all cells in the sheet
        for r in 0..rows {
            let mut row_values = Vec::new();
            
            for c in 0..cols {
                if let Some(cell) = sheet.get_cell(r, c) {
                    if cell.is_valid_value {
                        match &cell.value {
                            spreadsheet_backend::cell::CellValue::Integer(i) => row_values.push(i.to_string()),
                            spreadsheet_backend::cell::CellValue::Float(f) => row_values.push(f.to_string()),
                            spreadsheet_backend::cell::CellValue::String(s) => row_values.push(format!("\"{}\"", s)),
                        }
                    } else {
                        row_values.push("ERROR".to_string());
                    }
                } else {
                    row_values.push("".to_string());
                }
            }
            
            csv.push_str(&row_values.join(","));
            csv.push_str("\n");
        }
        
        csv
    }

    // Add a method to determine if a value is a string
    pub fn is_string_value(&self, value: &str) -> bool {
        value.starts_with('"') && value.ends_with('"')
    }
    
    // Add a method to get the proper display class for a cell
    pub fn get_cell_type_class(&self, value: &str) -> String {
        if value.starts_with('=') {
            "cell-formula".to_string()
        } else if self.is_string_value(value) {
            "cell-string".to_string()
        } else {
            "cell-number".to_string()
        }
    }

    // Find the next occurrence of text in the spreadsheet
    pub fn find_next(&self, search_text: &str, options: &FindOptions) -> Option<String> {
        if search_text.is_empty() {
            return None;
        }

        let sheet = self.sheet.borrow();
        let current_cell = self.selected_cell.get();
        
        // Determine starting position for search
        let (start_row, start_col) = if let Some(cell_ref) = &current_cell {
            if let Some((r, c)) = self.parse_cell_reference(cell_ref) {
                (r as usize, c as usize + 1) // Start from next cell
            } else {
                (0, 0)
            }
        } else {
            (0, 0)
        };
        
        // Search from current position to end
        for r in start_row..self.rows {
            let col_start = if r == start_row { start_col } else { 0 };
            for c in col_start..self.cols {
                if let Some(cell) = sheet.get_cell(r, c) {
                    if self.cell_matches(cell, search_text, options) {
                        let cell_ref = format!("{}{}", Self::column_to_letter(c), r + 1);
                        return Some(cell_ref);
                    }
                }
            }
        }
        
        // If not found and we didn't start from beginning, search from beginning to current position
        if start_row > 0 || start_col > 0 {
            for r in 0..=start_row {
                let col_limit = if r == start_row { start_col } else { self.cols };
                for c in 0..col_limit {
                    if let Some(cell) = sheet.get_cell(r, c) {
                        if self.cell_matches(cell, search_text, options) {
                            let cell_ref = format!("{}{}", Self::column_to_letter(c), r + 1);
                            return Some(cell_ref);
                        }
                    }
                }
            }
        }
        
        None
    }
    
    // Check if a cell matches the search criteria
    fn cell_matches(&self, cell: &Cell, search_text: &str, options: &FindOptions) -> bool {
        // Get cell value as string for comparison
        let cell_text = match &cell.value {
            CellValue::Float(f) => f.to_string(),
            CellValue::String(s) => s.clone(),
            CellValue::Integer(i) => i.to_string(),
        };
        
        // If searching in formulas and cell has formula
        let formula_text = if options.search_formulas && cell.has_formula {
            cell.formula.clone()
        } else {
            None
        };
        
        // Compare based on options
        let search_in = |text: &str| {
            if options.match_entire_cell {
                if options.case_sensitive {
                    text == search_text
                } else {
                    text.to_lowercase() == search_text.to_lowercase()
                }
            } else {
                if options.case_sensitive {
                    text.contains(search_text)
                } else {
                    text.to_lowercase().contains(&search_text.to_lowercase())
                }
            }
        };
        
        search_in(&cell_text) || formula_text.map_or(false, |f: String| search_in(&f))
    }
    
    // Replace current selected cell value with new text
    pub fn replace_current(&self, cell_ref: &str, replace_text: &str) {
        // Format command to update the cell with quotes if it's a string
        let formatted_text = if replace_text.parse::<f64>().is_err() && 
                               !replace_text.starts_with('=') {
            format!("{}=\"{}\"", cell_ref, replace_text)
        } else {
            format!("{}={}", cell_ref, replace_text)
        };
        
        // Execute the command and mark sheet as changed
        self.execute_command(&formatted_text);
        self.mark_sheet_changed();
    }
    
    // Replace all occurrences of search_text with replace_text
    pub fn replace_all(&self, search_text: &str, replace_text: &str, options: &FindOptions) -> usize {
        if search_text.is_empty() {
            return 0;
        }
        
        // Save current selection to restore later
        let current_selected = self.selected_cell.get();
        
        // First pass: collect all matches to avoid modifying while iterating
        let mut matches = Vec::new();
        let sheet = self.sheet.borrow();
        
        for r in 0..self.rows {
            for c in 0..self.cols {
                if let Some(cell) = sheet.get_cell(r, c) {
                    if self.cell_matches(cell, search_text, options) {
                        matches.push(format!("{}{}", Self::column_to_letter(c), r + 1));
                    }
                }
            }
        }
        
        // Second pass: replace all matches
        let count = matches.len();
        for cell_ref in matches {
            self.replace_current(&cell_ref, replace_text);
        }
        
        // Restore original selection if possible
        if let Some(cell_ref) = current_selected {
            self.select_cell(&cell_ref);
        }
        
        count
    }

    pub fn set_found_cell(&self, cell_ref: &str) {
        self.found_cell.set(Some(cell_ref.to_string()));
        self.mark_sheet_changed();
    }
    
    pub fn clear_found_cell(&self) {
        self.found_cell.set(None);
        self.mark_sheet_changed();
    }
    
    pub fn is_found_cell(&self, cell_ref: &str) -> bool {
        self.found_cell.get().as_ref().map_or(false, |c| c == cell_ref)
    }

    pub fn set_dialog_open(&self, open: bool) {
        self.dialog_open.set(open);
    }
    
    pub fn is_dialog_open(&self) -> bool {
        self.dialog_open.get()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.get().is_empty()
    }
    
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.get().is_empty()
    }
    
    pub fn undo(&self) {
        if self.undo_stack.get().is_empty() {
            return;
        }
        
        // Save current state to redo stack
        let current_sheet = self.sheet.borrow().clone();
        self.redo_stack.update(|stack| stack.push(current_sheet));
        
        // Get a mutable copy of the undo stack
        let mut undo_stack = self.undo_stack.get();
        
        // Pop the last element (previous sheet state)
        if let Some(previous_sheet) = undo_stack.pop() {
            // Update the stack signal
            self.undo_stack.set(undo_stack);
            
            // Apply the previous state
            *self.sheet.borrow_mut() = previous_sheet;
            self.mark_sheet_changed();
        }
    }
    
    pub fn redo(&self) {
        if self.redo_stack.get().is_empty() {
            return;
        }
        
        // Save current state to undo stack
        let current_sheet = self.sheet.borrow().clone();
        self.undo_stack.update(|stack| {
            stack.push(current_sheet);
            if stack.len() > self.max_history_size {
                stack.remove(0);
            }
        });
        
        // Get a mutable copy of the redo stack
        let mut redo_stack = self.redo_stack.get();
        
        // Pop the last element (next sheet state)
        if let Some(next_sheet) = redo_stack.pop() {
            // Update the stack signal
            self.redo_stack.set(redo_stack);
            
            // Apply the next state
            *self.sheet.borrow_mut() = next_sheet;
            self.mark_sheet_changed();
        }
    }

    // New method to get data from a range
    pub fn get_range_data(&self, start_cell: &str, end_cell: &str) -> Vec<String> {
        let mut result = Vec::new();
        
        // Parse cell references
        if let (Some((start_row, start_col)), Some((end_row, end_col))) = 
            (self.parse_cell_reference(start_cell), self.parse_cell_reference(end_cell)) {
            
            // Convert to usize for indexing
            let start_row = start_row as usize;
            let start_col = start_col as usize;
            let end_row = end_row as usize;
            let end_col = end_col as usize;
            
            // Ensure start coordinates are not greater than end coordinates
            let row_min = start_row.min(end_row);
            let row_max = start_row.max(end_row);
            let col_min = start_col.min(end_col);
            let col_max = start_col.max(end_col);
            
            // Get immutable reference to the sheet
            let sheet = self.sheet.borrow();
            
            // Iterate through the range and collect cell values
            for row in row_min..=row_max {
                for col in col_min..=col_max {
                    if let Some(cell) = sheet.get_cell(row, col) {
                        if cell.is_valid_value {
                            // Convert cell value to string
                            let value_str = match &cell.value {
                                spreadsheet_backend::cell::CellValue::Integer(i) => i.to_string(),
                                spreadsheet_backend::cell::CellValue::Float(f) => f.to_string(),
                                spreadsheet_backend::cell::CellValue::String(s) => s.clone(),
                            };
                            result.push(value_str);
                        } else {
                            // Invalid cell values are represented as empty strings
                            result.push(String::new());
                        }
                    }
                }
            }
        }
        
        result
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CellData {
    pub cell_ref: String,
    pub value: spreadsheet_backend::cell::CellValue,
    pub is_valid: bool,
    pub is_validation_error: bool,
    pub has_formula: bool,
    pub validation_rule: spreadsheet_backend::cell::ValidationRule,
}