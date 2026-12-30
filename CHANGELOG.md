# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.4.1] - 2026-12-31

### Changed
- Upgraded `gpui-kit` from 0.11.0 to 1.2.0 and switched remote image loading to a local `reqwest`-based HTTP client.
- Prepared Flatpak packaging for Flathub: normalized the Linux app ID to `io.github.vidhan31.Downmark`, updated desktop/AppStream metadata and license installation, refreshed offline Cargo sources, and updated app icons and screenshots.
- Updated Settings to direct Flatpak users to system settings when setting Downmark as the default Markdown app.

### Fixed
- Watch global instruction directories non-recursively in the filesystem watcher to avoid unnecessary recursive watches.
- Report unknown default-app status inside Flatpak sandboxes instead of inspecting the sandboxed `mimeapps.list`.

## [1.4.0] - 2026-11-28

### Added
- Agent Workflow Hub and Skill Catalog. The home tab now includes a sidebar and category bar to browse agent skills, rules, and Markdown workflows across workspace and global directories, with project filtering.
- Native filesystem watching. Replaced the 2-second polling loop with OS filesystem notifications for open files, recent files, and agent directories. Rescanning now removes missing files, missing folders, and broken symlinks.
- Find bar search options. Added toggles for case-sensitive, whole-word, and regular expression matching, with match collection running off the UI thread.
- Copy active file path shortcut. Added a menu action and `Ctrl+Shift+C` shortcut, or `Cmd+Shift+C` on macOS, to copy the active document's path.

### Changed
- Upgraded `gpui-kit` to 0.11.0, `resvg` to 0.50, and `fontdb` to 0.24.
- External files now open in standard layout by default instead of Glance mode.
- Added a rescan progress spinner to the home bar and updated the About dialog.

### Fixed
- Find input shortcut interception. Preview shortcuts no longer intercept keystrokes while typing in the Find bar.
- Click activation on mouse release. Interactive buttons, tabs, and hub rows now trigger on mouse release over the same element instead of on mouse press.
- Workspace tab icon. Removed the default document icon from workspace tabs.

## [1.3.0] - 2026-11-16

### Added
- Interactive task list checkboxes. Clicking task list checkboxes (`- [ ]`, `- [x]`) in preview updates the source text in all modes, including Preview and Glance modes, and records undo history.
- Search match markers on scrollbars. When search is active, colored tick marks appear on the scrollbar track in Preview, Editor, and Split modes to indicate match locations, with a distinct highlight for the active match.
- Native link tooltips. Hovering over a link displays its destination type and address (headings, documents, external URLs, emails) using native tooltips.
- Reference link resolution. Reference-style links (`[text][ref]`) and image references resolve destination URLs and titles in preview and table overlay views.
- Heading search match highlights. The heading picker palette highlights matching query text in results.

### Changed
- Upgraded `gpui-kit` to 0.10.0 and aligned HTTP client dependencies.
- Migrated GitHub alert callouts (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`) to native block surfaces.

### Removed
- Status bar link preview text on hover. Native tooltips replace the bottom status bar target display.

### Fixed
- Empty tooltips when hovering reference-style links without inline URLs.
- Adjacent image layout in preview. Markdown badge rows and adjacent images now render side by side on one line instead of stacking vertically.
- HTML code blocks. The preview now renders raw `<pre>` blocks as monospace code blocks.
- Editor caret movement and deletion for multi-codepoint characters. Arrow keys, Backspace, and Delete now operate on Unicode grapheme clusters instead of single code points, preventing broken emoji and accents.
- Editor hit-testing with line numbers enabled. Clicking or querying text positions on lines after the first now resolves to the correct character offset.
- Copy shortcut with an empty selection. Pressing Ctrl+C or Cmd+C in a focused editor with no text selected now copies the active text selection from the preview pane.

## [1.2.1] - 2026-11-05

### Fixed
- Window drag text selection. Fixed an issue where dragging the window by holding the title bar and then moving the mouse into the document view inadvertently started or resumed text selection.

## [1.2.0] - 2026-11-04

### Added
- Command-line interface with options to select the view layout (`--preview`, `--editor`, `--split`), jump to a line number (`--line`, `file:line`, or `file +line`), and jump to a heading (`--heading`).
- Single-instance window reuse. Opening a document from the terminal or file manager brings the active window forward and creates a new tab instead of launching a separate instance. Unix systems communicate through local domain sockets; Windows systems use named pipes.
- Flag `--new-window` (`-n`) to bypass single-instance reuse and create a separate window.
- Menu action to install the `downmark` shell command into `~/.local/bin` on Linux or `/usr/local/bin` on macOS.
- Automatic handling for macOS process serial number flags (`-psn_*`) passed by Finder or the Dock.

## [1.1.0] - 2026-11-02

### Added
- Glance mode for distraction-free reading. It switches to preview layout and hides the title bar, tab strip, and status bar. Toggle it with F11 or Ctrl+Shift+D, or Cmd+Shift+D on macOS, or press Escape to exit.
- Table action buttons and expanded overlay. Tables in preview mode now provide buttons to copy table Markdown and expand the table into a full-width modal dialog.
- Horizontal table scrolling. Tables wider than the viewport can now scroll horizontally in the preview pane and in the modal overlay, with support for Shift plus mouse wheel and arrow keys.
- Theme syntax colors for inline code. Inline code snippets in the preview and in tables now use syntax colors from the active theme instead of standard text color.
- Layout switcher menu. A bottom-right dropdown menu button allows quick switching between Editor, Split, and Preview layouts.

### Changed
- Default view mode. Documents now open in Preview mode by default instead of Editor view.
- Tabbed navigation. Tabs are now enabled by default when opening multiple documents.
- Modal dialog dismiss. Pressing Escape or clicking outside a dialog now dismisses search and settings dialogs consistently.

### Removed
- Focus mode. Focus mode was removed in favor of Glance mode.

### Fixed
- Table search runaway. Fixed an autoscroll runaway and crash when searching for text contained inside tables.
- Table view mask clipping. Resolved nested mask conflicts that interfered with table scrolling.
- Tab bar clicks. Creating a new tab from the title bar now triggers immediately on click.
- CI test execution. Fixed an issue where the welcome document caused test suites to stall during automated test runs.

## [1.0.0] - 2026-10-28

### Added
- Initial release of Downmark, a fast, native Markdown editor and viewer built with GPUI.

[Unreleased]: https://github.com/Vidhan31/downmark/compare/v1.4.1...HEAD
[1.4.1]: https://github.com/Vidhan31/downmark/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/Vidhan31/downmark/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/Vidhan31/downmark/compare/v1.2.1...v1.3.0
[1.2.1]: https://github.com/Vidhan31/downmark/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/Vidhan31/downmark/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/Vidhan31/downmark/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/Vidhan31/downmark/releases/tag/v1.0.0
