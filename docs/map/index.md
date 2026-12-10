# Symbol map

- Each entry names a symbol, file:line, purpose, Uses: and Used by:.
- Bookmark and text anchor navigation, docs/map/bookmarks.md.
- Find/Change navigation, panel, focus and replacement continuation, docs/find-change-symbols.md.
- Canvas caret and inverse selection cache, docs/canvas-map.md.
- Interactive framework controls and custom destination choices, docs/interactive-panels.md.

# UI startup scale symbols

- DesignApp.root_env, crates/ui-egui/src/app/input.rs:25, supplies the saved UI scale with the same bounds as UI setup. Uses: RootEnv.scale, Scale.new. Used by: frame_input and raw_input_hook.
- host_frames_preserve_the_saved_ui_scale, crates/ui-egui/src/tests.rs:2032, drives startup and preference changes through real host frame ordering. Uses: install_framework, run_host_frame. Used by: UI regression tests.

# Merge integration symbols

- Document.ancestor_groups, crates/doc/src/edit.rs:225, follows the persistent top-level item list and nested group children. Uses: ItemList.get, Item.children. Used by: group selection tools.
- Document.parent_xf, crates/doc/src/edit.rs:243, accumulates ancestor transforms through persistent top-level and nested items. Uses: ItemList.get, Item.children. Used by: group edits, composition and PDF destinations.
- Item.bounds_in, crates/doc/src/item.rs:301, resolves group descendants in outer coordinates. Uses: bounds_under. Used by: object transformations.
- duplicate_placed_with_story_map, crates/engine/src/cmd/object.rs:1231, copies grouped selections with their parent transform and shared story identities. Uses: renumber_in, Document.parent_xf. Used by: duplicate_from_placed, duplicate_from_with_story_map.
- transform_resize, crates/engine/src/cmd/object.rs:1664, applies frame and content resizing in document or own coordinates through parent groups. Uses: conjugate_parent, scale_object, resize_container. Used by: transform.resize.
- apply_about_ref, crates/engine/src/cmd/object.rs:1964, transforms targets about a document-space reference point. Uses: Item.local_bounds, Document.parent_xf, conjugate_parent. Used by: rotate, flip, shear commands.
- log_dir, apps/designcraft/src/profile.rs:20, preserves XDG state logs while using shared profile roots and nightly isolation. Uses: log_dir_with, craft_nightly.current_root. Used by: native app logging.
- SelectionTool.group_pointer, crates/tools/src/select.rs:359, resolves group entry on a double-click without changing selection policy. Uses: ToolContext.hit_chain, resolve_click_index. Used by: SelectionTool.pointer.
