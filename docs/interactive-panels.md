# Hyperlinks and Bookmarks panels

- Install the framework runtime before the test harness starts its first pass. The existing framework_transform.install context setup provides it.
- Drive framework controls through the shared table_layout_kit input hook helpers and separate pointer press and release frames.
- Framework buttons paint a shortened string with an ellipsis; cropping tests inspect the painted prefix and bounds while retaining the full accessible name.

- hyperlinks, crates/ui-egui/src/panels/interactive.rs:163, dispatches framework controls with URL, Email, Page and Text Anchor destinations. Uses: hyperlink_panel, bottom_inset. Used by: dock panel dispatch.
- hyperlink_panel, crates/ui-egui/src/panels/interactive.rs:168, preserves destination drafts and cropped names beside per-row Edit and Delete icon buttons. Uses: Select, TextField, anchor.list, hyperlink.list, hyperlink.delete, hyperlink.goToSource, row_icon_action, dest_text, Dialog.new. Used by: framework.hyperlinks.
- bookmarks, crates/ui-egui/src/panels/interactive.rs:362, dispatches page and text bookmark controls. Uses: bookmark_panel, bottom_inset. Used by: dock panel dispatch.
- bookmark_panel, crates/ui-egui/src/panels/interactive.rs:367, retains hierarchy and unresolved-anchor guards beside per-row Rename and Delete icon buttons. Uses: bookmark.list, bookmark.delete, row_icon_action, go_to_anchor, canvas.go_to_page, Dialog.new. Used by: framework.bookmarks.
- bookmark_rename_dialog, crates/ui-egui/src/dialogs.rs:4160, edits a bookmark name in the framework modal dialog and confirms via confirm_bookmark_rename. Uses: FieldGroup, Field, TextField, bookmark.rename. Used by: dialogs.framework.form.
- hyperlink_edit_dialog, crates/ui-egui/src/dialogs.rs:4192, edits a hyperlink name and URL, Email, Page or Text Anchor destination in the framework modal dialog and confirms via confirm_hyperlink_edit. Uses: FieldGroup, Field, TextField, Select, anchor.list, hyperlink.edit. Used by: dialogs.framework.form.
- long_names_leave_delete_visible_in_bookmarks_and_hyperlinks, crates/ui-egui/src/panels/interactive.rs:1268, checks accessible full names, truncated drawing, visible Edit/Rename and Delete icon controls and deletion in narrow panels. Uses: egui_kittest.Harness, bookmarks, hyperlinks. Used by: UI crate unit tests.
