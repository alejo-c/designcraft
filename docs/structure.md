# Project structure

- apps/: native app, CLI and web app.
- assets/: bundled assets, fonts, hyphenation and ICC profiles.
- contributors/: contributor records.
- crates/: color, compose, doc, engine, epub, fonts, format, geom, idml, images, mcp, pdf, pptx, render, textimport, tools, ui-egui.
- crates/engine/src/cmd/: document commands, including text anchor management.
- crates/pdf/src/links.rs: PDF hyperlink destinations and bookmark outline ordering.
- crates/pdf/src/tests.rs: PDF export regressions, including parsed bookmark outline order.
- crates/ui-egui/src/panels/: application panels, including Text Anchors and Bookmarks.
- crates/ui-egui/src/dialogs/find_forms.rs: shared Find/Change dialog and docked search panel.
- crates/ui-egui/src/app/input.rs: host frame input and framework environment, including saved UI scale.
- docs/: detailed documentation; brand, images, user and map subdirectories.
- docs/map/: symbol map index and bookmark domain.
- docs/text-based-anchors-and-bookmarks.md: external integration contract for text destinations and bookmarks.
- licenses/: dependency and asset licenses.
- nix/: Nix configuration.
- packaging/: platform packaging.
- xtask/: repository quality and maintenance commands.
- TODO.md: pending work.
- PROGRESS.md: completed work.
# Directory tree
.
├── AGENTS.md
├── ASSETS.md
├── CLAUDE.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE-APACHE
├── LICENSE-MIT
├── NOTICE
├── PROGRESS.md
├── README.md
├── ROADMAP.md
├── TODO.md
├── apps
│   ├── designcraft
│   ├── designcraft-cli
│   └── designcraft-web
├── assets
│   ├── app-icon
│   ├── fonts
│   ├── hyphenation
│   └── icc
├── clippy.toml
├── contributors
│   ├── contributors.json
│   └── people.toml
├── crates
│   ├── color
│   ├── compose
│   ├── doc
│   ├── engine
│   ├── epub
│   ├── fonts
│   ├── format
│   ├── geom
│   ├── idml
│   ├── images
│   ├── mcp
│   ├── pdf
│   ├── pptx
│   ├── render
│   ├── textimport
│   ├── tools
│   └── ui-egui
├── docs
│   ├── agents.md
│   ├── arabic-typography.md
│   ├── architecture.md
│   ├── brand
│   ├── canvas-map.md
│   ├── cjk-typography.md
│   ├── cjk.md
│   ├── context
│   ├── contributors.md
│   ├── control-protocol.md
│   ├── egui-037-migration-plan.md
│   ├── file-format-parity.md
│   ├── find-change-symbols.md
│   ├── gaps.md
│   ├── graphic-layer-options.md
│   ├── hardware-parity.md
│   ├── images
│   ├── index.md
│   ├── interactive-panels.md
│   ├── linked-artwork.md
│   ├── localization-parity.md
│   ├── map
│   ├── mcp.md
│   ├── mojikumi.md
│   ├── multi-image-placement.md
│   ├── nightly-release-preparation.md
│   ├── parity-checklist.md
│   ├── pdf-backend.md
│   ├── pdf-layer-visibility.md
│   ├── roadmap-fragments
│   ├── roadmap.md
│   ├── structure.md
│   ├── target-app-parity.md
│   ├── testing-variable-fonts.md
│   ├── text-anchor-panel.md
│   ├── text-based-anchors-and-bookmarks.md
│   ├── typography-parity.md
│   ├── ui-parity.md
│   └── user
├── flake.lock
├── flake.nix
├── licenses
│   └── pdf-backend
├── nix
│   └── package.nix
├── packaging
│   ├── env.sh
│   ├── freebsd
│   ├── icons.sh
│   ├── install
│   ├── linux
│   ├── macos
│   ├── nightly-archive-tests.py
│   ├── nightly-archive.py
│   ├── nightly-common.sh
│   ├── nightly-launcher-tests.py
│   ├── nightly-release-tests.py
│   ├── nightly-tests.py
│   ├── nightly_paths.py
│   ├── web
│   └── windows
├── rustfmt.toml
├── sonar-project.properties
└── xtask
    ├── Cargo.toml
    └── src

47 directories, 64 files
