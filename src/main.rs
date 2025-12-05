// GPUI Biorhythms Application
// ===========================
// This application calculates and displays biorhythm cycles based on a user's birthdate.
//
// TUTORIAL: GPUI Fundamentals
// --------------------------
// GPUI is a GPU-accelerated UI framework for Rust that combines immediate and retained mode
// rendering.
// Key concepts demonstrated in this application:
//
// 1. ENTITIES & VIEWS: Structs that implement `Render` trait become views
// 2. CONTEXT: `Context<T>` provides access to app state and entity-specific methods
// 3. ELEMENTS: Buildingblocks of UI that implement `IntoElement` trait
// 4. RENDERING: The `render()` method describes what the UI should look like each frame
// 5. WINDOW MANAGEMENT: Creating and managing multiple windows with WindowHandle
// 6. EVNET HANDLING: Mouse, keyboard and action handlers for interactivity

use gpui::prelude::*; // Import common GPUI traits like Render, IntoElement
use gpui::*; // Import GPUI types and functions
use std::time::Instant; // Used for tracking cursor blink timing

// =======================================================================================
// ACTIONS
// =======================================================================================
//
// TUTORIAL: Actions in GPUI
// --------------------------
// Actions are user-triggered commands that can be invoked via keyboard shortcuts or menus.
// They provide a type-safe way to handle user input that's decoupled from specific UI elements.
//
// Key Concepts:
// - actions!() macro: Defines action types in a namespace
// - Action handlers: Functions that take the action and a context
// - Key bindings: Map keyboard shortcuts to actions
// - on_action(): Attach action handlers to views
//
// Define the Quit action in the "biorhythm" namespace
// This creates a zero-sized type that can be used as an action
actions!(biorhythm, [Quit]);

// Actions handler for the Quit action
// Takes a reference to the action (often unused) and mutable app context
fn quit(_: &Quit, cx: &mut App) {
    cx.quit(); // Terminate the application gracefully
}

// =======================================================================================
// BIORHYTHM CALCULATIONS
// =======================================================================================

fn calculate_biorhythm(days_since_birth: i32, cycle_length: f64) -> f64 {
    let angle = 2.0 * std::f64::consts::PI * (days_since_birth as f64) / cycle_length;
    angle.sin()
}

fn days_between_dates(year: i32, month: u32, day: u32) -> i32 {
    // Simplified calculation
    let birth_days = year * 365 + (month as i32) * 30 + day as i32;
    let current_year = 2025;
    let current_month = 11;
    let current_day = 20;
    let current_days = current_year * 365 + current_month * 30 + current_day;
    current_days - birth_days
}

// =======================================================================================
// DATE INPUT DIALOG
// =======================================================================================
//
// TUTORIAL: Entity State and View Management
// ------------------------------------------
// This struct represents the state for our date input dialog. In GPUI:
// - Any struct can become a view by implementing the `Render` trait
// - The struct holds all the state needed to render and interact with the view
// - State changes trigger re-renders via `cx.notify()`
// - FocusHandle allows tracking which input field has keyboard focus

struct DateInputDialog {
    // Input field values - stored as Strings for easy editing
    year: String,
    month: String,
    day: String,

    // Application state
    is_initial: bool, // Track if this is the first dialog (affects Cancel button behavior)
    chart_window: Option<WindowHandle<BiorhythmChart>>, // Handle to update the chart window

    // TUTORIAL: Focus Management
    // FocusHandle is GPUI's way of tracking keyboard focus. Each input field gets its own handle.
    // Use track_focus() to associate a handle with an element and focus() to move focus.
    year_focus: FocusHandle,
    month_focus: FocusHandle,
    day_focus: FocusHandle,

    // UI state
    validation_error: Option<String>, // Holds error message if validation fails

    // Cursor positions for each field (character index where caret appears)
    year_cursor: usize,
    month_cursor: usize,
    day_cursor: usize,

    // TUTORIAL: Cursor Blinking Implementation
    // To create a blinking caret, we track when it started and use elapsed time
    // to toggle visibility every 500ms.
    caret_visible: bool, // Current visibility state (unused but kept for clarity)
    last_blink: Instant, // Timestamp when blinking started - used to calculate visibility
}

impl DateInputDialog {
    // TUTORIAL: Entity Constructor Pattern
    // ------------------------------------
    // The constructor takes a Context<Self> which provides access to GPUI functionality.
    // Common pattern: Create FocusHandles via cx.focus_handle() during initialization.
    fn new(
        is_initial: bool,
        chart_window: Option<WindowHandle<BiorhythmChart>>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            // Initialize with default values
            year: String::from("1990"),
            month: String::from("01"),
            day: String::from("01"),
            is_initial,
            chart_window,

            // Create focus handles - each input field needs its own handle
            // to track and manage keyboard focus independently.
            year_focus: cx.focus_handle(),
            month_focus: cx.focus_handle(),
            day_focus: cx.focus_handle(),

            validation_error: None,

            // Position cursors at the end of each default value
            year_cursor: 4,  // After "1990"
            month_cursor: 2, // After "01"
            day_cursor: 2,   // After "01"

            caret_visible: true,
            last_blink: Instant::now(), // Start the blink timer
        }
    }

    fn validate_date(&mut self) -> bool {
        // Parse the date values
        let year = match self.year.parse::<i32>() {
            Ok(y) => y,
            Err(_) => {
                self.validation_error = Some("Year must be a valid number".to_string());
                return false;
            }
        };

        let month = match self.month.parse::<u32>() {
            Ok(m) => m,
            Err(_) => {
                self.validation_error = Some("Month must be a valid number".to_string());
                return false;
            }
        };

        let day = match self.day.parse::<u32>() {
            Ok(d) => d,
            Err(_) => {
                self.validation_error = Some("Day must be a valid number".to_string());
                return false;
            }
        };

        // Validate ranges
        if year < 1900 || year > 2100 {
            self.validation_error = Some("Year must be between 1900 and 2100".to_string());
            return false;
        }

        if month < 1 || month > 12 {
            self.validation_error = Some("Month must be between 1 and 12".to_string());
            return false;
        }

        if day < 1 || day > 31 {
            self.validation_error = Some("Day must be between 1 and 31".to_string());
            return false;
        }

        // Additional validation for days in month
        let max_days = match month {
            2 => {
                // Leap year check
                if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                    29
                } else {
                    28
                }
            }
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };

        if day > max_days {
            self.validation_error = Some(format!(
                "Invalid day for month {}. Max is {}.",
                month, max_days
            ));
            return false;
        }

        self.validation_error = None; // Clear any previous errors
        true
    }

    fn submit_date(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Validate the date
        if self.validate_date() {
            // Parse the validated date
            let year = self.year.parse::<i32>().unwrap();
            let month = self.month.parse::<u32>().unwrap();
            let day = self.day.parse::<u32>().unwrap();

            // Update the chart window with the new birthdate
            if let Some(chart_window) = &self.chart_window {
                chart_window
                    .update(cx, |chart, _window, cx| {
                        chart.update_birthdate(year, month, day, cx);
                    })
                    .ok();
            }

            // Close the dialog window - the chart window will automatically gain focus
            window.remove_window();
        } else {
            // Re-render to show validation error
            cx.notify();
        }
    }

    fn on_ok_clicked(&mut self, _: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.submit_date(window, cx);
    }

    fn on_cancel_clicked(&mut self, _: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_initial {
            // If this is the initial dialog and user cancels, quit the app
            cx.quit();
        } else {
            // Close the dialog window - the chart window will automatically gain focus
            window.remove_window();
        }
    }
}

// TUTORIAL: The Render Trait
// ------------------------------------------
// Implementing Render makes your struct a view that GPUI can display.
// the render() method is called every time the view needs to be redrawn:
// - When cx.notify() is called
// - When window events occur (resize, focus, etc.)
// - When parent views re-render
//
// Key Principles:
// - Describe what the UI should look like RIGHT NOW based on current state
// - Don't mutate state in render() (except for derived calculations)
// - Return elements that implement IntoElement
// - GPUI compares old and new descriptions and updates only what changed

impl Render for DateInputDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // TUTORIAL: Implementing Cursor Blink Animation
        // ---------------------------------------------
        // To create a blinking cursor that toggles every 500ms:
        //
        // 1. Calculate elapsed time since last_blink occurred
        // 2. Divide by blink interval (500ms) and check if result is even/odd
        //      - elapsed_ms / 500 gives number of completed 500ms periods
        //      - % 2 gives 0 (even) or 1 (odd)
        //      - When even, caret is visible; when odd (1), caret is hidden
        //
        // Example timeline:
        // 0-499ms:    elapsed/500 = 0, 0%2 = 0 -> visible
        // 500-999ms:  elapsed/500 = 1, 1%2 = 1 -> hidden
        // 1000-1499ms: elapsed/500 = 2, 2%2 = 0 -> visible
        let elapsed_ms = self.last_blink.elapsed().as_millis();
        let caret_visible = (elapsed_ms / 500) % 2 == 0;

        // TUTORIAL: Continuous Animation with on_next_frame()
        // ---------------------------------------------------
        // Problem: The render method only runs when something triggers it (events, notify, etc)
        // Solution: Schedule a notification for the next frame to create a continuous render loop
        //
        // on_next_frame() schedules a callback to run on the next animation frame (similar to
        // requestAnimationFrame in web browsers). This ensures our caret continues blinking
        // even when the user isn't interacting with the dialog.
        //
        // Without this, the caret would only blink when the user types or moves focus!
        cx.on_next_frame(
            window,
            |_this: &mut DateInputDialog,
             _window: &mut Window,
             cx: &mut Context<DateInputDialog>| {
                cx.notify(); // Trigger a re-render on the next frame
            },
        );

        let year_value = self.year.clone();
        let month_value = self.month.clone();
        let day_value = self.day.clone();

        // TUTORIAL: Building UI with Elements
        // ------------------------------------------
        // GPUI uses a builder pattern for constructing UI elements. Key concepts:
        //
        // 1. div() creates a basic container element (like a <div> in HTML)
        // 2. Methods can be chained to configure the element (flex, bg, p_6, etc)
        // 3. .child() adds child elements (can be called multiple times)
        // 4. Style methods follow CSS-like naming conventions (flex, flex_col, gap, padding, etc)
        // 5. Event handlers are attached with .on_* methods
        //
        // Flexbox layout:
        // - .flex(): Enables flexbox layout
        // - .flex_col(): Arranges children in a column
        // - .gap_4(): Adds spacing between children
        // - .size_full(): Makes element fill available space
        div()
            .flex() // Enabled flexbox layout
            .flex_col() // Stack children vertically
            .size_full() // Fill the window
            .bg(rgb(0xF5F5F5)) // Light gray background
            .p_6() // Padding on all sides (6 units)
            .gap_4() // Space between children (4 units)
            // TUTORIAL: Key contexts and actions
            // ------------------------------------------
            // key_context() defines a scope for keyboard shortcuts. Actions bound within
            // this context will only work when this view or its children have focus.
            .key_context("DateInputDialog")
            // TUTORIAL: Action Handlers with cx.listener()
            // ------------------------------------------
            // cx.listener() creates a hanlder that has access to the view's state (this).
            // The handler sighnature is: | this: &mut Self, action: &Action, window, cx|
            // This is the primary way to respond to actions in GPUI.
            .on_action(cx.listener(|_this, _action: &Quit, _window, cx| {
                cx.quit(); // Quit the app when Quit action is triggered
            }))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0x000000))
                    .child("Enter your Birthdate"),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.editable_input_field(
                        "Year",
                        &self.year_focus.clone(),
                        &year_value,
                        self.year_cursor,
                        caret_visible,
                        window,
                        cx,
                    ))
                    .child(self.editable_input_field(
                        "Month",
                        &self.month_focus.clone(),
                        &month_value,
                        self.month_cursor,
                        caret_visible,
                        window,
                        cx,
                    ))
                    .child(self.editable_input_field(
                        "Day",
                        &self.day_focus.clone(),
                        &day_value,
                        self.day_cursor,
                        caret_visible,
                        window,
                        cx,
                    )),
            )
            .when_some(self.validation_error.clone(), |el, error| {
                el.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(0xCC0000))
                        .child(error),
                )
            })
            .child(
                div()
                    .flex()
                    .gap_3()
                    .justify_end()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px_6()
                            .h(px(32.0))
                            .bg(rgb(0xFFFFFF))
                            .text_color(rgb(0x000000))
                            .text_size(px(13.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(0xB8B8B8))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0xF8F8F8)))
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_cancel_clicked))
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px_6()
                            .h(px(32.0))
                            .bg(rgb(0x007AFF))
                            .text_color(rgb(0xFFFFFF))
                            .text_size(px(13.0))
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0x0068DB)))
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_ok_clicked))
                            .child("Ok"),
                    ),
            )
    }
}

impl DateInputDialog {
    // TUTORIAL: Creating Reusable Input Components
    // ------------------------------------------
    // This method demonstrates building a custom input field with:
    // - Focus tracking and visual feedback
    // - Cursor positioning and blinking
    // -Keyboard event handling
    // -Mouse interaction
    //
    // Pattern: Helper methods like this keep render() clean and promote reusability
    fn editable_input_field(
        &mut self,
        label: &'static str,
        focus_handle: &FocusHandle,
        value: &str,
        cursor_pos: usize,
        caret_visible: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Check if this field currently has keyboard focus
        let is_focused = focus_handle.is_focused(window);

        // TUTORIAL: Implementing Cursor Display
        // ------------------------------------------
        // To show a blinking cursor in the text:
        // 1. Convert string to Vec<char> for easy manipulation
        // 2. Insert a '|' character at the cursor position
        // 3. Only show cursor when field is focused AND caret should be visible
        //
        // This is a simple text-based cursor. More sophisticated implementations
        // might use overlay elements or custom rendering.
        let display_text = if is_focused && caret_visible {
            let mut chars: Vec<char> = value.chars().collect();
            let safe_cursor = cursor_pos.min(chars.len()); // Prevent out-of-bounds
            chars.insert(safe_cursor, '|'); // Insert cursor character
            chars.into_iter().collect::<String>()
        } else {
            value.to_string() // No cursor when not focused or not visible
        };

        let focus_handle_for_mouse = focus_handle.clone();

        div()
            .flex()
            .flex_col()
            .gap_1()
            .flex_1()
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(0x666666))
                    .child(label),
            )
            .child(
                div()
                    .id(label)
                    .px_2()
                    .py_1()
                    .bg(rgb(0xFFFFFF))
                    .border_1()
                    .border_color(if is_focused {
                        rgb(0x007AFF)
                    } else {
                        rgb(0xCCCCCC)
                    })
                    .rounded(px(4.0))
                    .cursor_text() // Show text cursor when hovering
                    // TUTORIAL: Focus Tracking
                    // ------------------------
                    // track_focus() associates this element with a FocusHandle.
                    // This allows the element to receive keyboard events and enables
                    // is_focused() checks for visual feedback.
                    .track_focus(&focus_handle)
                    // TUTORIAL: Mouse Event Handling
                    // ------------------------------
                    // on_mouse_down() attaches a handler for mouse click events.
                    // Pattern: Clone handles into the closure to avoid lifetime issues.
                    .on_mouse_down(
                        MouseButton::Left,
                        move |_event: &MouseDownEvent, window, cx| {
                            // Give this field keyboard focus
                            focus_handle_for_mouse.focus(window);

                            // Set cursor to end of field when clicked
                            // In a more advanced implementation, you'd calculate the
                            // click position to place the cursor at the clicked character.
                            cx.stop_propagation();
                        },
                    )
                    // TUTORIAL: Keyboard Event Handling
                    // ---------------------------------
                    // on_key_down() receives keyboard events when this element has focus.
                    // event.keystroke.key contains the key name as a string.
                    //
                    // Supported keyboard shortcuts in this input field:
                    // - 0-9: Type digits (max length enforced per field)
                    // - BACKSPACE: Delete last character
                    // - TAB: Move to next field (Year -> Month -> Day -> Year)
                    // - SHIFT+TAB: Move to previous field (Day -> Month -> Year -> Day)
                    // - ENTER: Submit the form (validate and update chart)
                    //
                    // Pattern: Use match on keystroke.key for readable key handling.
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        // Get mutable references to the current field's data
                        let (field_value, cursor) = match label {
                            "Year" => (&mut this.year, &mut this.year_cursor),
                            "Month" => (&mut this.month, &mut this.month_cursor),
                            "Day" => (&mut this.day, &mut this.day_cursor),
                            _ => return,
                        };

                        // Handle different key presses
                        match event.keystroke.key.as_str() {
                            "backspace" => {
                                if *cursor > 0 && !field_value.is_empty() {
                                    field_value.pop();
                                    *cursor = field_value.len();
                                    this.caret_visible = true;
                                    cx.notify();
                                }
                            }
                            key if key.len() == 1 && key.chars().all(|c| c.is_ascii_digit()) => {
                                // Limit length based on field
                                let max_length = match label {
                                    "Year" => 4,
                                    "Month" | "Day" => 2,
                                    _ => 4,
                                };
                                if field_value.len() < max_length {
                                    field_value.push_str(key);
                                    *cursor = field_value.len();
                                    this.caret_visible = true; // Show caret immediately on input
                                    cx.notify();
                                }
                            }
                            // TUTORAL: Tab Navigation Between Fields
                            // ------------------------------------------
                            // TAB moves forward through fields: Year -> Month -> Day -> Year (wraps)
                            // SHIFT+TAB moves backward: Day -> Month -> Year -> Day (wraps)
                            // This creates intuitive keyboard navigation without reaching for the
                            // mouse.
                            "tab" => {
                                // Move to next field (forward), wrapping from last to first
                                match label {
                                    "Year" => this.month_focus.focus(window),
                                    "Month" => this.day_focus.focus(window),
                                    "Day" => this.year_focus.focus(window),
                                    _ => {}
                                }
                            }
                            "shift+tab" => {
                                // Move to previous field (backward), wrapping from first to last
                                match label {
                                    "Year" => this.day_focus.focus(window),
                                    "Month" => this.year_focus.focus(window),
                                    "Day" => this.month_focus.focus(window),
                                    _ => {}
                                }
                            }
                            "enter" => {
                                // Submit the date (validate, update chart, close dialog)
                                this.submit_date(window, cx);
                            }
                            _ => {}
                        }
                        cx.stop_propagation();
                    }))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb(0x000000))
                            .child(display_text),
                    ),
            )
    }
}

// =======================================================================================
// BIORHYTHM CHART WINDOW
// =======================================================================================
//

struct BiorhythmChart {
    birthdate: Option<(i32, u32, u32)>,
    self_handle: Option<WindowHandle<BiorhythmChart>>,
}

impl BiorhythmChart {
    fn new() -> Self {
        Self {
            birthdate: Some((1990, 1, 1)),
            self_handle: None,
        }
    }

    fn set_handle(&mut self, handle: WindowHandle<BiorhythmChart>) {
        self.self_handle = Some(handle);
    }

    fn update_birthdate(&mut self, year: i32, month: u32, day: u32, cx: &mut Context<Self>) {
        self.birthdate = Some((year, month, day));
        cx.notify(); // Trigger re-render to update chart
    }

    fn on_double_click(
        &mut self,
        _event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Open the date input dialog and pass this chart window's handle
        let bounds = Bounds::centered(None, size(px(320.0), px(240.0)), cx);
        let chart_handle = self.self_handle.clone();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Enter Birthdate")),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                focus: true,
                show: true,
                kind: WindowKind::Normal,
                is_movable: true,
                ..Default::default()
            },
            move |_, cx| cx.new(|cx| DateInputDialog::new(false, chart_handle, cx)),
        )
        .ok();
    }
}

impl Render for BiorhythmChart {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (days_since_birth, birthdate_str) = if let Some((year, month, day)) = self.birthdate {
            (
                days_between_dates(year, month, day),
                format!("Birth: {}/{}/{}", month, day, year),
            )
        } else {
            (0, "Birthdate not set".to_string())
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0xFFFFFF))
            .key_context("BiorhythmChart")
            .on_action(cx.listener(|_this, _action: &Quit, _window, cx| {
                cx.quit();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if event.click_count == 2 {
                        this.on_double_click(event, window, cx);
                    }
                }),
            )
            .child(
                // Title bar
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(40.0))
                    .px_4()
                    .border_b_1()
                    .border_color(rgb(0xE0E0E0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0x000000))
                            .child("Biorhythm Chart"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(0x000000))
                            .child(birthdate_str),
                    ),
            )
            .child(
                // Chart area
                div()
                    .flex()
                    .flex_1()
                    .p_4()
                    .child(self.render_chart(days_since_birth)),
            )
            .child(
                // Legend
                div()
                    .flex()
                    .gap_4()
                    .justify_center()
                    .h(px(40.0))
                    .px_4()
                    .border_t_1()
                    .border_color(rgb(0xE0E0E0))
                    .child(self.legend_item("Physical (23 days)".to_string(), rgb(0xFF0000).into()))
                    .child(
                        self.legend_item("Emotional (28 days)".to_string(), rgb(0x00AA00).into()),
                    )
                    .child(
                        self.legend_item(
                            "Intellectual (33 days)".to_string(),
                            rgb(0x0000FF).into(),
                        ),
                    ),
            )
    }
}

impl BiorhythmChart {
    fn legend_item(&self, label: String, color: Hsla) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().w(px(16.0)).h(px(16.0)).bg(color).rounded(px(2.0)))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(0x333333))
                    .child(label),
            )
    }

    fn render_chart(&self, days_since_birth: i32) -> impl IntoElement {
        let chart_width = 600.0;
        let chart_height = 300.0;
        let days_to_show = 30;

        div()
            .flex()
            .relative()
            .w(px(chart_width))
            .h(px(chart_height))
            .bg(rgb(0xF8F8F8))
            .border_1()
            .border_color(rgb(0xE0E0E0))
            .rounded(px(4.0))
            // Draw center line
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(chart_height / 2.0))
                    .w(px(chart_width))
                    .h(px(1.0))
                    .bg(rgb(0xCCCCCC)),
            )
            // Draw vertical grid lines
            .children((0..=days_to_show).map(|day| {
                let x = (day as f32 / days_to_show as f32) * chart_width;
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(0.0))
                    .w(px(1.0))
                    .h(px(chart_height))
                    .bg(rgb(0xEEEEEE))
            }))
            // Draw biorhythm points
            .children(self.render_biorhythm_points(
                days_since_birth,
                days_to_show,
                chart_width,
                chart_height,
                23.0,
                rgb(0xFF0000).into(),
            ))
            .children(self.render_biorhythm_points(
                days_since_birth,
                days_to_show,
                chart_width,
                chart_height,
                28.0,
                rgb(0x00AA00).into(),
            ))
            .children(self.render_biorhythm_points(
                days_since_birth,
                days_to_show,
                chart_width,
                chart_height,
                33.0,
                rgb(0x0000FF).into(),
            ))
    }

    fn render_biorhythm_points(
        &self,
        days_since_birth: i32,
        days_to_show: i32,
        chart_width: f32,
        chart_height: f32,
        cycle_length: f64,
        color: Hsla,
    ) -> Vec<impl IntoElement> {
        (0..=days_to_show)
            .map(|day_offset| {
                let current_day = days_since_birth + day_offset;
                let value = calculate_biorhythm(current_day, cycle_length);
                let x = (day_offset as f32 / days_to_show as f32) * chart_width;
                let y = chart_height / 2.0 - (value as f32 * chart_height / 2.5);

                div()
                    .absolute()
                    .left(px(x - 3.0))
                    .top(px(y - 3.0))
                    .w(px(6.0))
                    .h(px(6.0))
                    .bg(color)
                    .rounded(px(3.0))
            })
            .collect()
    }
}

// =======================================================================================
// MAIN FUNCTION
// =======================================================================================
//
// TUTORIAL: Application Entry Point
// ------------------------------------------
// The main function initilaizes GPUI and creates the initial window.
// The application::new().run() method starts the event loop and runs until quit.

fn main() {
    // TUTORIAL: Application::new().run() and Application Lifecycle
    // ------------------------------------------
    // Application::new().run() is the entry point for GPUI applications. It:
    // 1. Initalizes the GPUI runtime and platform layer
    // 2. Sets up the event loop#
    // 3. Calls the provided closure to set up initial state
    // 4. Runs the event loop until cx.quit() is called
    //
    // The closure receives an AppContext which is used to:
    // - Open windows
    // - Register global actions and handlers
    // - Manage app-level state
    Application::new().run(move |cx: &mut App| {
        // TUTORIAL: Registering Global Actions
        // ------------------------------------------
        // on action() makes an action available throughout the app.
        // The handler receives the action and an AppContext.
        // This is used for app-level commands like quit.
        cx.on_action(quit);

        // TUTORIAL: Binding Actions to Keyboard Shortcuts
        // ------------------------------------------
        // bind_keys() maps keyboard shortcuts to actions.
        // Multiple shortcuts can map to the same action.
        // Platform-specific modifiers (cmd on macOS, ctrl on Windows/Linux)
        // can be specified with Modifers.
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);

        // TUTORIAL: Creating Windows
        // ------------------------------------------
        // open_window() creates a new window and returns a WindowHandle.
        // WindowOptions configures window properties:
        // - window_bounds: Initial size and position
        // - titlebar: Window title and appearance
        // - focus: Whether window should gain focus
        // - show: Whether window should be visible
        // - kind: Window type (Normal, Popup, etc).
        //
        // First, create and open the chart window
        let chart_window_handle = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(800.0), px(600.0)),
                        cx,
                    ))),
                    titlebar: Some(TitlebarOptions {
                        title: Some(SharedString::from("Biorhythm Chart")),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    focus: false, // Don't focus yet, we want the dialog to have focus
                    show: true,
                    kind: WindowKind::Normal,
                    is_movable: true,
                    ..Default::default()
                },
                |_, cx| {
                    // TUTORIAL: Entity Creation with cx.new()
                    // ------------------------------------------
                    // cx.new() creates a new entity and returns a handle to it.
                    // The closure receives a Context<T> for the new entity.
                    // This is where you call the entity's constructor.
                    cx.new(|_cx| BiorhythmChart::new())
                },
            )
            .unwrap();

        // TUTORIAL: Updating Entities via WindowHandle
        // ------------------------------------------
        // WindowHandle::update() allows you to modify the entity in a window.
        // It takes a closure that receives:
        // - &mut T: Mutable reference to the entity
        // - &mut Window: Mutable reference to the window
        // - &mut Context<T>: Context for the entity
        //
        // This is how cross-window communication works: one window can update another
        chart_window_handle
            .update(cx, |chart, _window, _cx| {
                chart.set_handle(chart_window_handle.clone());
            })
            .ok();

        // Now create and open the initial date input dialog
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(320.0), px(240.0)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Enter Birthdate")),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                focus: true,
                show: true,
                kind: WindowKind::Normal,
                is_movable: true,
                ..Default::default()
            },
            move |_, cx| {
                // Pass true for is_initial and the chart window handle
                cx.new(|cx| DateInputDialog::new(true, Some(chart_window_handle), cx))
            },
        )
        .ok();
    })
}
