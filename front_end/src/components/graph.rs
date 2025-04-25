use crate::models::SheetModel;
use leptos::html::Div;
use leptos::*;
use wasm_bindgen::JsCast;
use web_sys::SvgsvgElement;

#[derive(Clone, Copy, PartialEq)]
pub enum GraphType {
    Line,
    Bar,
    Scatter,
}

impl GraphType {
    #[allow(dead_code)]
    pub fn as_str(&self) -> &str {
        match self {
            GraphType::Line => "Line",
            GraphType::Bar => "Bar",
            GraphType::Scatter => "Scatter",
        }
    }
}

#[component]
pub fn Graph(
    sheet_model: SheetModel,
    x_range: String,
    y_range: String,
    graph_type: GraphType,
    #[prop(optional)] width: Option<u32>,
    #[prop(optional)] height: Option<u32>,
    #[prop(optional)] title: Option<String>,
) -> impl IntoView {
    let width = width.unwrap_or(600);
    let height = height.unwrap_or(400);
    let svg_ref = create_node_ref::<Div>();

    // Clone sheet_model for each closure
    let sheet_model_for_x = sheet_model.clone();
    let sheet_model_for_y = sheet_model.clone();

    let x_values = create_memo(move |_| extract_range_values(&sheet_model_for_x, &x_range));

    let y_values = create_memo(move |_| extract_range_values(&sheet_model_for_y, &y_range));

    // Calculate graph dimensions
    let margin = 50;
    let graph_width = width - 2 * margin;
    let graph_height = height - 2 * margin;

    // Generate the graph when component mounts
    create_effect(move |_| {
        if let Some(div) = svg_ref.get() {
            // Clear any previous content
            div.set_inner_html("");

            // Create SVG element
            if let Ok(svg) = create_svg_element(width, height) {
                // Add the graph title if provided
                if let Some(title_text) = title.clone() {
                    add_title(&svg, &title_text, width);
                }

                let x_data = x_values.get();
                let y_data = y_values.get();

                if !x_data.is_empty() && !y_data.is_empty() && x_data.len() == y_data.len() {
                    // Add the graph elements based on graph type
                    match graph_type {
                        GraphType::Line => draw_line_graph(
                            &svg,
                            &x_data,
                            &y_data,
                            margin,
                            graph_width,
                            graph_height,
                        ),
                        GraphType::Bar => draw_bar_graph(
                            &svg,
                            &x_data,
                            &y_data,
                            margin,
                            graph_width,
                            graph_height,
                        ),
                        GraphType::Scatter => draw_scatter_graph(
                            &svg,
                            &x_data,
                            &y_data,
                            margin,
                            graph_width,
                            graph_height,
                        ),
                    }
                } else {
                    // Display error message
                    add_error_message(&svg, width, height, "Invalid or mismatched data ranges");
                }

                // Append the SVG to the div
                div.append_child(&svg).ok();
            }
        }
    });

    view! {
        <div class="graph-container" node_ref=svg_ref></div>
    }
}

fn extract_range_values(sheet_model: &SheetModel, range: &str) -> Vec<f64> {
    let mut values = Vec::new();

    // Parse the range (e.g., "A1:A10")
    if let Some((start, end)) = parse_range(range) {
        let data = sheet_model.get_range_data(&start, &end);

        // Convert cell values to numbers
        for cell in data {
            if let Ok(value) = cell.parse::<f64>() {
                values.push(value);
            }
        }
    }

    values
}

fn parse_range(range: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = range.split(':').collect();
    if parts.len() == 2 {
        Some((parts[0].to_string(), parts[1].to_string()))
    } else {
        None
    }
}

fn create_svg_element(width: u32, height: u32) -> Result<SvgsvgElement, &'static str> {
    let window = web_sys::window().ok_or("No window found")?;
    let document = window.document().ok_or("No document found")?;

    let svg = document
        .create_element_ns(Some("http://www.w3.org/2000/svg"), "svg")
        .map_err(|_| "Failed to create SVG element")?
        .dyn_into::<SvgsvgElement>()
        .map_err(|_| "Failed to cast to SVG element")?;

    svg.set_attribute("width", &width.to_string()).ok();
    svg.set_attribute("height", &height.to_string()).ok();

    Ok(svg)
}

fn add_title(svg: &SvgsvgElement, title: &str, width: u32) {
    let window = web_sys::window().expect("No window found");
    let document = window.document().expect("No document found");

    if let Ok(text_element) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "text")
    {
        text_element
            .set_attribute("x", &(width / 2).to_string())
            .ok();
        text_element.set_attribute("y", "30").ok();
        text_element.set_attribute("text-anchor", "middle").ok();
        text_element.set_attribute("font-size", "18").ok();
        text_element.set_attribute("class", "graph-title").ok();
        text_element.set_text_content(Some(title));

        svg.append_child(&text_element).ok();
    }
}

fn add_error_message(svg: &SvgsvgElement, width: u32, height: u32, message: &str) {
    let window = web_sys::window().expect("No window found");
    let document = window.document().expect("No document found");

    if let Ok(text_element) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "text")
    {
        text_element
            .set_attribute("x", &(width / 2).to_string())
            .ok();
        text_element
            .set_attribute("y", &(height / 2).to_string())
            .ok();
        text_element.set_attribute("text-anchor", "middle").ok();
        text_element.set_attribute("font-size", "14").ok();
        text_element.set_attribute("class", "graph-error").ok();
        text_element.set_text_content(Some(message));

        svg.append_child(&text_element).ok();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_axes(
    svg: &SvgsvgElement,
    margin: u32,
    graph_width: u32,
    graph_height: u32,
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
) {
    let window = web_sys::window().expect("No window found");
    let document = window.document().expect("No document found");

    // X-axis
    if let Ok(x_axis) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "line") {
        x_axis.set_attribute("x1", &margin.to_string()).ok();
        x_axis
            .set_attribute("y1", &(margin + graph_height).to_string())
            .ok();
        x_axis
            .set_attribute("x2", &(margin + graph_width).to_string())
            .ok();
        x_axis
            .set_attribute("y2", &(margin + graph_height).to_string())
            .ok();
        x_axis.set_attribute("stroke", "var(--text-color)").ok();
        x_axis.set_attribute("stroke-width", "1").ok();

        svg.append_child(&x_axis).ok();
    }

    // Y-axis
    if let Ok(y_axis) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "line") {
        y_axis.set_attribute("x1", &margin.to_string()).ok();
        y_axis.set_attribute("y1", &margin.to_string()).ok();
        y_axis.set_attribute("x2", &margin.to_string()).ok();
        y_axis
            .set_attribute("y2", &(margin + graph_height).to_string())
            .ok();
        y_axis.set_attribute("stroke", "var(--text-color)").ok();
        y_axis.set_attribute("stroke-width", "1").ok();

        svg.append_child(&y_axis).ok();
    }

    // X-axis labels
    for i in 0..=5 {
        let value = min_x + (max_x - min_x) * (i as f64) / 5.0;
        let x = margin + (graph_width * i) / 5;

        if let Ok(text) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "text") {
            text.set_attribute("x", &x.to_string()).ok();
            text.set_attribute("y", &(margin + graph_height + 20).to_string())
                .ok();
            text.set_attribute("text-anchor", "middle").ok();
            text.set_attribute("class", "graph-label").ok();
            text.set_text_content(Some(&format!("{:.1}", value)));

            svg.append_child(&text).ok();
        }
    }

    // Y-axis labels
    for i in 0..=5 {
        let value = min_y + (max_y - min_y) * (5.0 - i as f64) / 5.0;
        let y = margin + (graph_height * i) / 5;

        if let Ok(text) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "text") {
            text.set_attribute("x", &(margin - 10).to_string()).ok();
            text.set_attribute("y", &y.to_string()).ok();
            text.set_attribute("text-anchor", "end").ok();
            text.set_attribute("alignment-baseline", "middle").ok();
            text.set_attribute("class", "graph-label").ok();
            text.set_text_content(Some(&format!("{:.1}", value)));

            svg.append_child(&text).ok();
        }
    }
}

fn draw_line_graph(
    svg: &SvgsvgElement,
    x_data: &[f64],
    y_data: &[f64],
    margin: u32,
    graph_width: u32,
    graph_height: u32,
) {
    let window = web_sys::window().expect("No window found");
    let document = window.document().expect("No document found");

    // Find min/max values
    let min_x = x_data.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    let max_x = x_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
    let min_y = y_data.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    let max_y = y_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));

    // Draw axes
    draw_axes(
        svg,
        margin,
        graph_width,
        graph_height,
        min_x,
        max_x,
        min_y,
        max_y,
    );

    // Create path for the line
    if let Ok(path) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "path") {
        let mut d = String::new();

        for (i, (&x, &y)) in x_data.iter().zip(y_data.iter()).enumerate() {
            let x_pos = margin as f64 + (x - min_x) * graph_width as f64 / (max_x - min_x);
            let y_pos = (margin + graph_height) as f64
                - (y - min_y) * graph_height as f64 / (max_y - min_y);

            if i == 0 {
                d.push_str(&format!("M{},{} ", x_pos, y_pos));
            } else {
                d.push_str(&format!("L{},{} ", x_pos, y_pos));
            }
        }

        path.set_attribute("d", &d).ok();
        path.set_attribute("fill", "none").ok();
        path.set_attribute("stroke", "var(--selected-cell-border)")
            .ok();
        path.set_attribute("stroke-width", "2").ok();

        svg.append_child(&path).ok();
    }

    // Add points
    for (&x, &y) in x_data.iter().zip(y_data.iter()) {
        let x_pos = margin as f64 + (x - min_x) * graph_width as f64 / (max_x - min_x);
        let y_pos =
            (margin + graph_height) as f64 - (y - min_y) * graph_height as f64 / (max_y - min_y);

        if let Ok(circle) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "circle")
        {
            circle.set_attribute("cx", &x_pos.to_string()).ok();
            circle.set_attribute("cy", &y_pos.to_string()).ok();
            circle.set_attribute("r", "4").ok();
            circle
                .set_attribute("fill", "var(--selected-cell-border)")
                .ok();

            svg.append_child(&circle).ok();
        }
    }
}

fn draw_bar_graph(
    svg: &SvgsvgElement,
    x_data: &[f64],
    y_data: &[f64],
    margin: u32,
    graph_width: u32,
    graph_height: u32,
) {
    let window = web_sys::window().expect("No window found");
    let document = window.document().expect("No document found");

    // Find min/max values
    let min_x = x_data.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    let max_x = x_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
    let min_y = 0.0; // For bar charts, usually start from 0
    let max_y = y_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)) * 1.1; // Add 10% padding

    // Draw axes
    draw_axes(
        svg,
        margin,
        graph_width,
        graph_height,
        min_x,
        max_x,
        min_y,
        max_y,
    );

    // Draw bars
    let bar_width = (graph_width as f64 / x_data.len() as f64) * 0.8; // 80% of available width

    for (&x, &y) in x_data.iter().zip(y_data.iter()) {
        let x_pos =
            margin as f64 + (x - min_x) * graph_width as f64 / (max_x - min_x) - (bar_width / 2.0);
        let y_pos =
            (margin + graph_height) as f64 - (y - min_y) * graph_height as f64 / (max_y - min_y);
        let bar_height = (y - min_y) * graph_height as f64 / (max_y - min_y);

        if let Ok(rect) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "rect") {
            rect.set_attribute("x", &x_pos.to_string()).ok();
            rect.set_attribute("y", &y_pos.to_string()).ok();
            rect.set_attribute("width", &bar_width.to_string()).ok();
            rect.set_attribute("height", &bar_height.to_string()).ok();
            rect.set_attribute("fill", "var(--selected-cell-border)")
                .ok();
            rect.set_attribute("opacity", "0.7").ok();

            svg.append_child(&rect).ok();
        }
    }
}

fn draw_scatter_graph(
    svg: &SvgsvgElement,
    x_data: &[f64],
    y_data: &[f64],
    margin: u32,
    graph_width: u32,
    graph_height: u32,
) {
    let window = web_sys::window().expect("No window found");
    let document = window.document().expect("No document found");

    // Find min/max values
    let min_x = x_data.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    let max_x = x_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
    let min_y = y_data.iter().fold(f64::INFINITY, |a, &b| a.min(b));
    let max_y = y_data.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));

    // Draw axes
    draw_axes(
        svg,
        margin,
        graph_width,
        graph_height,
        min_x,
        max_x,
        min_y,
        max_y,
    );

    // Draw points
    for (&x, &y) in x_data.iter().zip(y_data.iter()) {
        let x_pos = margin as f64 + (x - min_x) * graph_width as f64 / (max_x - min_x);
        let y_pos =
            (margin + graph_height) as f64 - (y - min_y) * graph_height as f64 / (max_y - min_y);

        if let Ok(circle) = document.create_element_ns(Some("http://www.w3.org/2000/svg"), "circle")
        {
            circle.set_attribute("cx", &x_pos.to_string()).ok();
            circle.set_attribute("cy", &y_pos.to_string()).ok();
            circle.set_attribute("r", "5").ok();
            circle
                .set_attribute("fill", "var(--selected-cell-border)")
                .ok();
            circle.set_attribute("opacity", "0.8").ok();

            svg.append_child(&circle).ok();
        }
    }
}

#[component]
pub fn GraphDialog(sheet_model: SheetModel) -> impl IntoView {
    let (visible, set_visible) = create_signal(false);
    let (x_range, set_x_range) = create_signal(String::new());
    let (y_range, set_y_range) = create_signal(String::new());
    let (graph_title, set_graph_title) = create_signal(String::new());
    let (graph_type, set_graph_type) = create_signal(GraphType::Line);
    let (show_graph, set_show_graph) = create_signal(false);

    // Clone for toggle_visible closure
    let sheet_model_for_toggle = sheet_model.clone();
    let toggle_visible = move |_| {
        set_visible.update(|v| {
            let new_value = !*v;
            sheet_model_for_toggle.set_dialog_open(new_value);
            *v = new_value
        });

        if !visible.get() {
            // Reset form when closed
            set_x_range.set(String::new());
            set_y_range.set(String::new());
            set_graph_title.set(String::new());
            set_graph_type.set(GraphType::Line);
            set_show_graph.set(false);
        }
    };

    // Clone for close_button_click closure
    let sheet_model_for_close = sheet_model.clone();
    let close_button_click = move |_| {
        // When closing, update both the visibility and the dialog state
        set_visible.set(false);
        sheet_model_for_close.set_dialog_open(false);
    };

    let create_graph = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if !x_range.get().is_empty() && !y_range.get().is_empty() {
            set_show_graph.set(true);
        }
    };

    let set_type = move |new_type: GraphType| {
        set_graph_type.set(new_type);
    };

    // Clone for the graph view
    let sheet_model_for_graph = sheet_model.clone();

    view! {
        <div>
            <button
                class="button"
                on:click=toggle_visible
                title="Create graph"
            >
                "📊 Graph"
            </button>

            <div class="modal-overlay" class:visible=visible>
                <div class="graph-dialog">
                    <h2>"Create Graph"</h2>

                    <form on:submit=create_graph>
                        <div class="input-row">
                            <label for="x-range">"X-Axis Range:"</label>
                            <input
                                type="text"
                                id="x-range"
                                placeholder="e.g., A1:A10"
                                prop:value=x_range
                                on:input=move |ev| set_x_range.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="input-row">
                            <label for="y-range">"Y-Axis Range:"</label>
                            <input
                                type="text"
                                id="y-range"
                                placeholder="e.g., B1:B10"
                                prop:value=y_range
                                on:input=move |ev| set_y_range.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="input-row">
                            <label for="graph-title">"Graph Title:"</label>
                            <input
                                type="text"
                                id="graph-title"
                                placeholder="(Optional)"
                                prop:value=graph_title
                                on:input=move |ev| set_graph_title.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="graph-type-selector">
                            <label>"Graph Type:"</label>
                            <div class="graph-type-options">
                                <button
                                    type="button"
                                    class="graph-type-button"
                                    class:selected=move || graph_type.get() == GraphType::Line
                                    on:click=move |_| set_type(GraphType::Line)
                                >
                                    "Line"
                                </button>
                                <button
                                    type="button"
                                    class="graph-type-button"
                                    class:selected=move || graph_type.get() == GraphType::Bar
                                    on:click=move |_| set_type(GraphType::Bar)
                                >
                                    "Bar"
                                </button>
                                <button
                                    type="button"
                                    class="graph-type-button"
                                    class:selected=move || graph_type.get() == GraphType::Scatter
                                    on:click=move |_| set_type(GraphType::Scatter)
                                >
                                    "Scatter"
                                </button>
                            </div>
                        </div>

                        <div class="button-row">
                            <button type="submit" class="primary-button">"Create Graph"</button>
                            <button type="button" class="cancel-button" on:click=close_button_click>"Close"</button>
                        </div>
                    </form>

                    {move || show_graph.get().then(|| view! {
                        <div class="graph-result">
                            <Graph
                                sheet_model=sheet_model_for_graph.clone()
                                x_range=x_range.get()
                                y_range=y_range.get()
                                graph_type=graph_type.get()
                                title=(!graph_title.get().is_empty()).then(|| graph_title.get()).unwrap_or_default()
                            />
                        </div>
                    })}
                </div>
            </div>
        </div>
    }
}
