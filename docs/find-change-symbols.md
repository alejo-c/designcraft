# Find/Change symbols

- FindContext, crates/engine/src/cmd/find.rs:395, retains the original search domain and whether the current selection was replaced. Uses: Selection, Matcher, Target. Used by: scope, change, find_next, find_previous.
- FindContext::after_change, crates/engine/src/cmd/find.rs:422, adjusts search bounds and continuation after a replacement. Uses: DocState. Used by: change.
- FindContext::restart, crates/engine/src/cmd/find.rs:444, restarts a matcher without retaining replacement state. Uses: target_text. Used by: scope.
- scope, crates/engine/src/cmd/find.rs:499, captures or reuses search bounds and continuation. Uses: FindContext. Used by: find, change, find_next, find_previous.
- change, crates/engine/src/cmd/find.rs:613, replaces matches and advances repeated single replacements. Uses: scope, find_next, reveal_match, FindContext::after_change. Used by: find.change.
- find_next, crates/engine/src/cmd/find.rs:762, selects the next match with optional wrapping. Uses: scope, select_find_hit. Used by: find.next, change.
- find_previous, crates/engine/src/cmd/find.rs:808, selects the previous match with optional wrapping. Uses: scope, select_find_hit. Used by: find.previous.
- select_find_hit, crates/engine/src/cmd/find.rs:851, retains search continuation and reveals either navigation direction. Uses: reveal_match, FindContext.acknowledge. Used by: find_next, find_previous.
- reveal_match, crates/engine/src/cmd/find.rs:871, resolves the containing frame and requests navigation to composed match coordinates. Uses: caret, cell_caret, note_caret, PathTextMap, UiRequest::View. Used by: select_find_hit, change.
- apply_view_request, crates/ui-egui/src/canvas/view.rs:416, centers matches clear of the current framework dialog while preserving zoom and rotation. Uses: framework.current_rect, CanvasLayout, Xf. Used by: DesignApp::after_engine.
- text_page, crates/ui-egui/src/dialogs/find_forms.rs:185, focuses Find, handles Enter and renders style selectors and bidirectional navigation. Uses: registered find commands, framework widgets. Used by: FIND_CHANGE, panel.
- panel, crates/ui-egui/src/dialogs/find_forms.rs:104, retains the docked form draft. Uses: UiState.find_panel. Used by: dock.panel_body.
- repeated_change_advances_past_replacements_in_the_original_selection, crates/engine/src/cmd/find/tests.rs:1058, guards repeated replacements, deletion, unchanged replacements and exhaustion. Uses: scope_session, scope_select, scope_hit. Used by: engine tests.
- find_change_form_change_and_change_find_change_the_found_text, crates/ui-egui/src/dialogs/successor_dialog_tests.rs:596, guards dialog actions, repeated keyboard replacement, retained focus and accessible feedback. Uses: Harness. Used by: UI tests.
- find_next_centres_the_match_on_its_threaded_page_and_preserves_zoom, crates/ui-egui/src/dialogs/tests.rs:3491, guards cross-page navigation at rotated views. Uses: CanvasLayout, Xf. Used by: UI tests.
