# Canvas caret

- start_id, crates/ui-egui/src/canvas/caret.rs:7, blink timestamp storage key. Uses: egui::Id. Used by: reset, visible.
- caret_id, crates/ui-egui/src/canvas/caret.rs:11, previous selection storage key. Uses: egui::Id. Used by: visible.
- reset, crates/ui-egui/src/canvas/caret.rs:15, restart the visible phase after existing input actions. Uses: start_id, egui input time. Used by: canvas/input.rs, canvas/tests.rs.
- visible, crates/ui-egui/src/canvas/caret.rs:20, determine visibility and schedule the next blink only for a focused window. Uses: start_id, caret_id, until_flip, TextSel, egui::Context. Used by: canvas/text_overlay.rs, canvas/tests.rs.
- until_flip, crates/ui-egui/src/canvas/caret.rs:43, delay until the next blink boundary. Uses: BLINK_HZ. Used by: visible, canvas/tests.rs.
- the_caret_blink_restarts_on_input_and_caret_changes, crates/ui-egui/src/canvas/tests.rs:4121, preserve existing restart behavior. Uses: reset, visible, until_flip. Used by: cargo test.
- the_caret_stops_requesting_repaints_in_an_unfocused_window, crates/ui-egui/src/canvas/tests.rs:4152, verify inactive windows schedule no caret redraws and active windows resume them. Uses: visible, egui::Context::repaint_causes. Used by: cargo test.
- draw_inverse_highlight, crates/ui-egui/src/canvas/text_overlay.rs:194, caches inverse selections by document, pane, display pixels and fallback text transform. Uses: CanvasTexture, Xf.affine. Used by: text overlay painting.
- current_rect, crates/ui-egui/src/dialogs/framework.rs:178, exposes only the currently presented framework dialog bounds. Uses: Opening, Context.cumulative_pass_nr. Used by: canvas.apply_view_request.
