# Hyperlinks and Bookmarks panels

- Install the framework runtime before the test harness starts its first pass. The existing framework_transform.install context setup provides it.
- Drive framework controls through the shared table_layout_kit input hook helpers and separate pointer press and release frames.
- Framework buttons paint a shortened string with an ellipsis; cropping tests inspect the painted prefix and bounds while retaining the full accessible name.

- hyperlinks, crates/ui-egui/src/panels/interactive.rs:159, dispatches framework controls with URL, Email, Page and Text Anchor destinations. Uses: hyperlink_panel, bottom_inset. Used by: dock panel dispatch.
- hyperlink_panel, crates/ui-egui/src/panels/interactive.rs:164, preserves destination drafts and cropped names beside accessible deletion controls. Uses: Select, TextField, anchor.list, hyperlink.list, hyperlink.delete, hyperlink.goToSource, dest_text. Used by: framework.hyperlinks.
- bookmarks, crates/ui-egui/src/panels/interactive.rs:333, dispatches page and text bookmark controls. Uses: bookmark_panel, bottom_inset. Used by: dock panel dispatch.
- bookmark_panel, crates/ui-egui/src/panels/interactive.rs:338, retains hierarchy, rename drafts and unresolved-anchor guards on framework row actions. Uses: bookmark.list, bookmark.delete, bookmark.rename, go_to_anchor, canvas.go_to_page. Used by: framework.bookmarks.
- long_names_leave_delete_visible_in_bookmarks_and_hyperlinks, crates/ui-egui/src/panels/interactive.rs:1212, checks accessible full names, truncated drawing, visible deletion controls and deletion in narrow panels. Uses: egui_kittest.Harness, bookmarks, hyperlinks. Used by: UI crate unit tests.
