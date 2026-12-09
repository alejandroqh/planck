# Changelog

## Planck 1.3.2 (2026-12-09)

### Changes
- Packaging only, the editor is unchanged: the build can take the grammar archives from a local folder (`PLANCK_GRAMMARS_DIR`) instead of downloading them, so Planck can be built without network access

## Planck 1.3.1 (2026-12-09)

### Features
- Flatpak bundles for amd64 and arm64 on the releases page, installed with `flatpak install planck-x86_64.flatpak`. The terminal and language servers run on the host, not in the sandbox, so they see the same shell and tools as the other packages

### Bug Fixes
- Line blame no longer shows on the hex dump of a binary file

## Planck 1.3.0 (2026-11-30)

### Features
- Typing in the file palette (the title bar box or Ctrl+P) also searches text inside files, with no prefix: file names come first, then matching lines as `path:line` and the line with the match in bold. Text search starts at 3 characters, ignores case and shows up to 200 lines
- In a space with several folders, the file palette and the Search panel cover every folder, and paths start with the folder's name as in the explorer
- Palette prefixes follow Sublime Text: `:` goes to a line, `>` runs commands and `%` opens a recent folder or space. `/` is no longer a prefix. Keyboard shortcuts are unchanged
- Jinja2 (`.jinja`, `.jinja2`, `.j2`) and VHDL (`.vhd`, `.vhdl`) syntax highlighting

### Bug Fixes
- Showing other files in an open diff tab no longer applies the previous diff's line ranges to them

## Planck 1.2.2 (2026-11-25)

### Changes
- The unsaved-changes dialog buttons are filled instead of outlined: Save in the theme's primary color, Discard in its error color, Cancel in soft grey

### Bug Fixes
- A long file name in the unsaved-changes dialog wraps instead of running past the dialog's edge

## Planck 1.2.1 (2026-11-24)

### Features
- Binary files shown as a hex dump are colored: the offset is dimmed, and each byte and its ASCII character get a color by kind (zero, printable, whitespace or control, other)
- The unsaved-changes dialog is laid out more clearly, with the warning beside the message and Cancel, Discard and Save in one row. Save and Discard are outlined in the theme's primary and error colors
- Closing a file that isn't in front brings it to the front before asking, so it shows behind the dialog

### Bug Fixes
- Close Others, Close to the Left and Close to the Right ask about every unsaved file in turn, instead of only the last one. Cancel stops there and keeps the remaining tabs open

## Planck 1.2.0 (2026-11-20)

### Features
- Planck guesses the language from the first 50 lines, so Untitled files, pasted code and files without an extension get syntax highlighting. A shebang such as `#!/usr/bin/env python3` decides the language even when the extension says otherwise
- A language chosen with Change File Language stays until the file is closed, through edits and Save As
- More files are recognized, including Makefile, CMakeLists.txt, `.ini`, `.conf` and systemd units, Jenkinsfile and `.gradle`, `.scala`, `.graphql`, `go.mod`, `.gitignore`, `.env`, `.jsonc` and `Dockerfile.dev`

### Bug Fixes
- Text after an escape or an embedded expression keeps its color, such as the rest of a string after `\t` or of a template after `${x}`
- Fish, Fluent, Forth, Fortran and F# files are highlighted with their own grammar instead of a neighbour's
- C#, Kotlin build scripts (`.kts`), OCaml interfaces, Git commit, config and rebase files, Go templates, Nushell and LLVM MIR get syntax highlighting
- Code blocks tagged `js`, `py`, `sh` or `yml` in markdown files are highlighted in the editor
- TODO, FIXME and NOTE in comments, Rust lifetimes and `?`, CSS selectors, diff lines, markdown inline code and quotes, and C `#define` values get colors
- Unquoted values and upper-case names in shell scripts get colors

### Changes
- Updated dependencies. Building Planck no longer needs OpenSSL or Perl

## Planck 1.1.1 (2026-11-19)

### Changes
- Planck makes no network connections
- The updater is gone, along with Help › Restart to update. Update Planck the way you installed it
- Syntax highlighting is built in instead of downloaded at first launch
- The markdown preview shows the address of a remote image instead of loading it

## Planck 1.1.0 (2026-11-19)

### Features
- `planck file.txt` opens files from a terminal. The Linux packages already install the command; on macOS, choose Planck › Install 'planck' Shell Command once

### Changes
- Planck has one window. Opening a file or folder while Planck is running, from a terminal, Finder or a file manager, opens it in that window
- Opening a folder or space that's already open switches to its tab instead of opening a second one

### Bug Fixes
- Unsaved Untitled files are never lost: they come back after closing and reopening the window, and closing a folder's tab moves them to the next tab

## Planck 1.0.11 (2026-11-18)

### Bug Fixes
- Untitled files stay open when you open a folder or space, instead of disappearing until you closed it again
- Files opened without a folder stay open when you open your first folder or space

## Planck 1.0.10 (2026-11-17)

### Bug Fixes
- Help only offers an update once the release has the download for your system, instead of offering one that does nothing when clicked
- A failed update shows why in a message instead of failing silently

### Changes
- The macOS app is a universal build: it runs natively on Intel Macs as well as Apple Silicon

## Planck 1.0.9 (2026-11-17)

### Features
- Files that aren't text, like GIFs and other binaries, open as a read-only hex view: the byte offset, 16 bytes in hex and their ASCII (`.` for the rest) per row. Find searches it for text like `GIF` or bytes like `47 49 46`. Files over 4 MB show their first 4 MB

## Planck 1.0.8 (2026-11-17)

### Features
- Markdown Rich view: a live-preview editor for markdown files, switched with the button in the tab bar or "Toggle Markdown Rich View". Text is edited in place, and only the cursor's line shows its markdown syntax
- The Rich view draws headings, lists, quotes, code blocks with syntax highlighting, tables, YAML front matter and images (local files and http(s) links)
- In the Rich view, Ctrl+click (Cmd+click on macOS) follows links: web and mail links open in the browser, relative files open in Planck, and `#heading` links jump to the heading
- Clicking a task checkbox in the Rich view ticks or unticks it
- The Rich view draws strikethrough and GitHub alerts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`) with colored bars
- Code blocks accept short language names like `js`, `py`, `sh` and `ts`
- The minimap replaces the editor's vertical scroll bar; a button in the tab bar, or "Toggle Minimap", switches between the minimap and the scroll bar

### Bug Fixes
- Shell dotfiles like `.zshrc`, `.bashrc` and `.profile` are highlighted as Bash instead of plain text
- SVG images with text render it with the system fonts
- Line blame, file history and past file versions work in folders opened through a symlink

## Planck 1.0.7 (2026-11-16)

### Features

- Terminal mouse support: apps that ask for the mouse (vim, htop, tmux, less) get clicks, drags and the wheel; hold Shift to select text instead
- The terminal selection follows the drag, is copied to the clipboard, and middle click pastes it (the primary selection on Linux, the clipboard on macOS)
- Full-screen terminal apps without mouse mode, such as `less` and `man`, scroll with the wheel
- Hovering an error or warning shows its message, even where the language server has no hover for that spot
- Space explorer: a + button in the header adds a folder, and Open in Terminal in the right-click menu opens a terminal in that folder
- A space with several folders starts with them collapsed, and the explorer remembers the open folders and the selected item across restarts
- An empty files-only window opens with an Untitled tab

### Bug Fixes
- Running `planck` while it is still running with no window open (macOS keeps it in the dock) opens a window instead of doing nothing

## Planck 1.0.6 (2026-11-15)

### Bug Fixes
- The session is saved every 2 seconds, so a crash, a forced quit or a shutdown with Planck open keeps your windows, tabs, panels and Untitled text
- Files-only windows restore the panels you left open; only a brand-new session starts with the left bar and bottom panel hidden
- A double click on the top bar maximizes or restores the window on Wayland too

## Planck 1.0.5 (2026-11-15)

### Features
- Git Graph panel in the right sidebar: the history of every branch as colored lanes, with branch and tag labels; it refreshes when a commit, checkout or fetch moves a ref
- A notification when a language server isn't installed, stops unexpectedly or can't be initialized, with the `rustup component add rust-analyzer` hint when that component is missing

### Bug Fixes
- Language servers no longer stop a few seconds after starting when they send a message without params, such as rust-analyzer's `workspace/diagnostic/refresh`; files opened after that got no symbols, hover or go to definition

### Changes
- Dark MkiP themes use a softer text color, closer to Planck Dark

## Planck 1.0.4 (2026-11-15)

### Features
- MkiP themes: Dark, Classic, Machine, Octagon, Ristretto, Spectrum, Light and Light Sun, built on the Monokai Pro filter palettes
- Bracket pair colorization is on by default; turn it off with `editor.bracket-pair-colorization = false`

### Bug Fixes
- Bracket pair colors no longer lose to a theme's punctuation color
- Bracket colorization no longer copies the whole file on every keystroke or flickers with wrong colors while tree-sitter reparses

## Planck 1.0.3 (2026-11-15)

### Features
- CPU graph and usage, memory and disk use in the status bar; turn it off with `ui.system-monitor = false`
- Drag a file from the explorer onto an editor group to open it there

### Changes
- No preview tabs: every file you open and every new Untitled file keeps its own tab

## Planck 1.0.2 (2026-11-15)

### Bug Fixes
- Fix a new Untitled file replacing a restored Untitled file and losing its text; a preview tab with unsaved text is never reused
- Say "Open Recent" instead of Lapce's "Open Recent Workspace"

### Features
- Double click the empty part of the tab bar to create a new file

### Changes
- Linux packages install a scalable icon in the hicolor theme, sized like other app icons
- Shorter tagline "Fast, focused code editor" in the desktop entry, metainfo and package summary

## Planck 1.0.1 (2026-11-14)

### Bug Fixes
- Show the menu bar inside the window on macOS too; it was only in the macOS menu bar
- Syntax highlighting on Linux arm64: Planck now builds the arm64 grammars, which upstream never shipped

### Changes
- Linux packages no longer include the in-app updater; dnf and apt update them
- Syntax grammars download from Planck's own GitHub releases instead of Lapce's
- floem, vger-rs, lsp-types and structdesc are vendored in `libs/`, so builds no longer depend on Lapce repositories

## Planck 1.0.0 (2026-11-14)

First release. Planck is forked from Lapce 0.4.6.

### Changes
- Renamed Lapce to Planck: crates (`planck-app`, `planck-core`, `planck-proxy`, `planck-rpc`), binaries (`planck`, `planck-proxy`), app ID `io.github.alejandroqh.planck`
- Planck uses its own config directory and does not read Lapce settings
- Theme color keys renamed from `lapce.*` to `planck.*`
- Removed the WASI plugin system, remote development (SSH/WSL) and the debugger (DAP)
- Language servers are configured directly with `[lsp.<name>]` tables in `settings.toml`, with defaults for rust-analyzer, clangd, gopls, pyright and typescript-language-server
- Sublime-style sessions: without a folder Planck opens a files-only window, Untitled files are kept across launches without saving, and the last files, folder or space are restored at launch
- Autosave is on by default (`editor.autosave-interval = 1000`)
- Horizontal menu bar (File, Edit, View, Preferences, Help) and a New File button in the top bar
- Files-only windows start with the side and bottom panels hidden

### Features
- Spaces: `.planck-space` files open several folders in one window, with their own settings
- Minimap
- Git blame of the cursor's line at its end, with a Toggle Line Blame command
- Compare a file with any commit, branch or tag, and take changed blocks from the comparison
- Import font based VS Code file icon themes (such as Monokai Pro)
- Font family dropdown in Settings, with a monospace filter
- New app icon

### Bug Fixes and Performance
- Fix LSP messages being truncated and a deadlock while a language server initializes
- Fix global search listing a file twice when it is open
- Fix the line count showing over line 1 in the gutter
- Faster terminal rendering, sticky headers, semantic tokens and inlay hints, and fewer copies of file text in memory

### Packaging
- Releases ship `.deb` and `.rpm` for amd64 and arm64, and a `.dmg` for Apple Silicon Macs

---

# Lapce changelog (before the fork)

## Unreleased

### Features/Changes
- Added document highlight for LSPs which support this feature
- (Un)confirmed state of the editor is properly (re)stored
- Implemented Folder/File choosing in remotes
- The file explorer can now be focused with the mouse, and has keybinds for renaming/deleting files

### Bug Fixes

- Fix crash on Save All after closing settings (<https://github.com/lapce/lapce/issues/3867>)

## 0.4.6

### Features/Changes

- Add `.har` file extension as recognised JSON language (<https://github.com/lapce/lapce/pull/3853>)
- Remove builds for Ubuntu Oracular, add Ubuntu Plucky (<https://github.com/lapce/lapce/pull/3808>)

### Bug Fixes

- Fix mouse wheel scrolling when viewing diff (<https://github.com/lapce/lapce/issues/3821>)
- Fix editor tabs not selectable while appearing selectable (<https://github.com/lapce/lapce/pull/3818>)
- Fix flickering when reordering editor tabs (<https://github.com/lapce/lapce/pull/3818>)
- Fix diff viewer to scroll using mouse (<https://github.com/lapce/lapce/issues/3821>)
- Fix updating window scale when it changes via settings tab (<https://github.com/lapce/lapce/issues/3832>)
- Fix vendor tarball not being included in GitHub release
- Fix cursor style inconsistencies (<https://github.com/lapce/lapce/pull/3819>)

## 0.4.5

### Bug Fixes

- Fix missing/incorrect metadata for Linux packages using AppStream metainfo
- Fix incorrect version in macOS/Windows package metadata
- Fix rendering issues when using custom scale display (<https://github.com/lapce/lapce/issues/3795>)

## 0.4.4

### Features/Changes

- Update Fedora releases to use 41/42
- Update Alpine to latest (used for building portable lapce-proxy)
- Remove Ubuntu Focal (20.04)

### Bug Fixes

- Fix dropdown menu disappearing after releasing mouse button (<https://github.com/lapce/lapce/issues/3786>)
- Fix issue with cargo vendoring due to duplicate `dpi` crate

## 0.4.3

### Features/Changes

- Add Ubuntu 24.04 LTS (noble) build
- Use Diff syntax for files with .diff/.patch extensions by default.
- Update titles of file dialogs for better clarity
- Bump to Rust 2024 Edition
- Implement "Find References" panel
- Implement "Go To Implementation" panel

### Bug Fixes

- Fix pointer event not working on plugin panel
- Fix rename/new file editor in file explorer is too small

## 0.4.2

### Features/Changes

- Implement "Run in terminal"
- Implement document symbols in a panel
- Implement "Go To Location" functionality in the Diff editor.
- Implement on screen find which is similar to `f` in vim but for the whole screen.
- Make file explorer horizontal scrollable
- Implement "Reveal in system file explorer"

### Bug Fixes

- Fix markdown syntax highlighting
- Fix click issue on window error message

## 0.4.1

### Features/Changes

- Add fedora builds
- Finish tree sitter dynamic library support by downloading from https://github.com/lapce/tree-sitter-grammars
- Saves scale configuration in settings to restore at startup
- text in ui can be selected and copied
- add right click context menu for editor tab
- terminal: added support for Alt+ some character input
- Terminal: right-click to add "clear all" function
- terminal: double-click to maximize bottom
- initial lsp code lens support for rust-analyzer
- Context menu for "reveal file in explorer"
- support rust-analyzer's notification "experimental/serverStatus"
- jump to definition support in Inlay Hints
- "Show Call Hierarchy" support
- Add proxy support and retry to all HTTPS GET requests.
- Implement the drag-and-drop to open file/folder

### Bug Fixes

- [#3203](https://github.com/lapce/lapce/pull/3203): Fallback to default theme is theme key is not found
- use windows subsystem to prevent console running
- reimplement gotodefinition on cmd/ctrl+click
- fix crash on tinyskia renderer
- show file status for scratch documents
- fix crash due to locale_config

## 0.4.0

### Features/Changes

- [#2723](https://github.com/lapce/lapce/pull/2723): Line wrapping based on width (no column-based yet)
- [#1277](https://github.com/lapce/lapce/pull/1277): Error message prompted on missing git user.email and/or user.name
- [#2910](https://github.com/lapce/lapce/pull/2910): Files can be compared in the diff editor
- [#2918](https://github.com/lapce/lapce/pull/2918): Allow searching the shortcuts overview by shortcut (e.g. "Ctrl+P") or when condition (e.g. "list_focus")
- [#2955](https://github.com/lapce/lapce/pull/2955): Using glob patterns to hide files or directories in explorer
- [#3026](https://github.com/lapce/lapce/pull/3026): Add missing file explorer context menu entries
- [#3047](https://github.com/lapce/lapce/pull/3047): Add support for different CrLf/Lf line endings per-file
- [#3053](https://github.com/lapce/lapce/pull/3053): Add tooltips to various places
- [#3069](https://github.com/lapce/lapce/pull/3069): Allow color variables for themes
- [#3086](https://github.com/lapce/lapce/pull/3086): Add folding to panels
- [#3095](https://github.com/lapce/lapce/pull/3095): Add option to hide the Open Editors section in the explorer
- [#3096](https://github.com/lapce/lapce/pull/3096): Add source control status coloring to file explorer
- [#2989](https://github.com/lapce/lapce/pull/2989): Add building packages for linux distros
- [#3123](https://github.com/lapce/lapce/pull/3123): Swap sled to plain text file for db

### Bug Fixes

- [#2779](https://github.com/lapce/lapce/pull/2779): Fix files detection on fresh git/VCS repository
- [#3031](https://github.com/lapce/lapce/pull/3031): Fix find not receiving inputs when clicked
- [#3142](https://github.com/lapce/lapce/pull/3142): Fix terminal default profile saving incorrectly
- [#3158](https://github.com/lapce/lapce/pull/3158): Fix ShowHover command for showing hover with keybind
- [#3119](https://github.com/lapce/lapce/pull/3119): Fix non US keyboard layout

## 0.3.1

### Features/Changes

### Bug Fixes

- [#2754](https://github.com/lapce/lapce/pull/2754): Don't mark nonexistent files as read only (fix saving new files)
- [#2819](https://github.com/lapce/lapce/issues/2819): `Save Without Formatting` doesn't save the file

## 0.3.0

### Features/Changes

- [#2190](https://github.com/lapce/lapce/pull/2190): Rewrite with Floem UI
- [#2425](https://github.com/lapce/lapce/pull/2425): Reimplement completion lens
- [#2498](https://github.com/lapce/lapce/pull/2498): Show Lapce as an option when doing "Open With..." on Linux
- [#2549](https://github.com/lapce/lapce/pull/2549): Implement multi-line vim-motion yank and delete (`3dd`, `2yy`, etc.)
- [#2553](https://github.com/lapce/lapce/pull/2553): Implement search and replace
- [#1809](https://github.com/lapce/lapce/pull/1809): Implement debug adapter protocol

### Bug Fixes

- [#2650](https://github.com/lapce/lapce/pull/2650): Inform language servers that Lapce supports LSP diagnostics

## 0.2.8

### Features/Changes

- [#1964](https://github.com/lapce/lapce/pull/1964): Add option to open files at line/column
- [#2403](https://github.com/lapce/lapce/pull/2403): Add basic Vim marks feature

### Bug Fixes

## 0.2.7

### Features/Changes

### Bug Fixes

- [#2209](https://github.com/lapce/lapce/pull/2209): Fix macOS crashes
- [#2228](https://github.com/lapce/lapce/pull/2228): Fix `.desktop` entry to properly associate with Lapce on Wayland

## 0.2.6

### Breaking changes

- [#1820](https://github.com/lapce/lapce/pull/1820): Add remote svg icon colour to theme, disable plugin settings when none are available
- [#1988](https://github.com/lapce/lapce/pull/1987): Replace modal status background with background/foreground theme keys

### Features/Changes

- [#1899](https://github.com/lapce/lapce/pull/1899): Improve sorting files with numbers
- [#1831](https://github.com/lapce/lapce/pull/1831): Plugin settings shown on right click
- [#1830](https://github.com/lapce/lapce/pull/1830): Adds Clojure language support
- [#1835](https://github.com/lapce/lapce/pull/1835): Add mouse keybinds
- [#1856](https://github.com/lapce/lapce/pull/1856): Highlight git/VCS modified files in explorer, palette, and buffer tabs
- [#1574](https://github.com/lapce/lapce/pull/1574): Panel sections can be expanded/collapsed
- [#1938](https://github.com/lapce/lapce/pull/1938): Use dropdown for theme selection in settings
- [#1960](https://github.com/lapce/lapce/pull/1960): Add sticky headers and code lens for PHP
- [#1968](https://github.com/lapce/lapce/pull/1968): Completion lens (disabled by default)
  - ![image](https://user-images.githubusercontent.com/13157904/211959283-c3229cfc-28d7-4676-a50d-aec7d47cde9f.png)
- [#1972](https://github.com/lapce/lapce/pull/1972): Add file duplication option in fs tree context menu
- [#1991](https://github.com/lapce/lapce/pull/1991): Implement rendering of images in markdown views
- [#2004](https://github.com/lapce/lapce/pull/2004): Add ToggleHistory command
- [#2033](https://github.com/lapce/lapce/pull/2033): Add setting for double click delay (Currently only works for opening file from the explorer)
- [#2045](https://github.com/lapce/lapce/pull/2045): Add 'Rename Symbol' option on right-click
- [#2071](https://github.com/lapce/lapce/pull/2071): Add command and keybinds to delete line
- [#2073](https://github.com/lapce/lapce/pull/2073): Add Ctrl+{a,e,k} keybinds on macOS
- [#2128](https://github.com/lapce/lapce/pull/2128): Add Lapce app icon to logo collection
- [#2127](https://github.com/lapce/lapce/pull/2127): Extended double-click options with file-only and file + folders mode
- [#1944](https://github.com/lapce/lapce/pull/1944): Add filter input in git branch selection
  - ![image](https://user-images.githubusercontent.com/4404609/211232461-293e3b31-4e17-457e-825c-3018699a6fc2.png)

### Bug Fixes

- [#1911](https://github.com/lapce/lapce/pull/1911): Fix movement on selections with left/right arrow keys
- [#1939](https://github.com/lapce/lapce/pull/1939): Fix saving/editing newly saved-as files
- [#1971](https://github.com/lapce/lapce/pull/1971): Fix up/down movement on first/last line
- [#2036](https://github.com/lapce/lapce/pull/2036): Fix movement on selections with up/down arrow keys
- [#2056](https://github.com/lapce/lapce/pull/2056): Fix default directory of remote session file picker
- [#2072](https://github.com/lapce/lapce/pull/2072): Fix connection issues from Windows to lapce proxy
- [#2069](https://github.com/lapce/lapce/pull/2045): Fix not finding git repositories in parent path
- [#2131](https://github.com/lapce/lapce/pull/2131): Fix overwriting symlink
- [#2188](https://github.com/lapce/lapce/pull/2188): Fix auto closing matching pairs in inappropriate inputs

## 0.2.5

### Breaking changes

- [#1726](https://github.com/lapce/lapce/pull/1726): Add more panel theme keys, apply hover first, then current item colour

### Features/Changes

- [#1791](https://github.com/lapce/lapce/pull/1791): Add highlighting for scope lines
- [#1767](https://github.com/lapce/lapce/pull/1767): Added CMake tree-sitter syntax highlighting
- [#1759](https://github.com/lapce/lapce/pull/1759): Update C tree-sitter and highlight queries
- [#1758](https://github.com/lapce/lapce/pull/1758): Replaced dlang syntax highlighting
- [#1713](https://github.com/lapce/lapce/pull/1713): Add protobuf syntax and highlighting
- [#1720](https://github.com/lapce/lapce/pull/1720): Display signature/parameter information from LSP
- [#1723](https://github.com/lapce/lapce/pull/1723): In the palette, display the keybind for a command adjacent to it
- [#1722](https://github.com/lapce/lapce/pull/1722): Add 'Save without Formatting'; Add option to disable formatting on autosave
- [#1741](https://github.com/lapce/lapce/pull/1741): Add syntax highlighting for glsl
- [#1756](https://github.com/lapce/lapce/pull/1756): Add support for ssh port with `[user@]host[:port]`
- [#1760](https://github.com/lapce/lapce/pull/1760): Add vim motions `cw`, `ce`, `cc`, `S`, and QOL modal bind `gf`
- [#1770](https://github.com/lapce/lapce/pull/1770): Add support for terminal tabs

### Bug Fixes

- [#1771](https://github.com/lapce/lapce/pull/1771): Update tree-sitter-bash
- [#1737](https://github.com/lapce/lapce/pull/1726): Fix an issue that plugins can't be upgraded
- [#1724](https://github.com/lapce/lapce/pull/1724): Files and hidden folders no longer will be considered when trying to open a plugin base folder
- [#1753](https://github.com/lapce/lapce/pull/1753): Limit proxy search response size in order to avoid issues with absurdly long lines
- [#1805](https://github.com/lapce/lapce/pull/1805): Fix some LSP bugs causing code actions to not show up correctly

## 0.2.4

### Features/Changes

- [#1700](https://github.com/lapce/lapce/pull/1700): Add prisma syntax and highlighting
- [#1702](https://github.com/lapce/lapce/pull/1702): Improved svelte treesitter queries
- [#1690](https://github.com/lapce/lapce/pull/1690): Add codelens and sticky headers for Dart
- [#1711](https://github.com/lapce/lapce/pull/1711): Add zstd support for plugin
- [#1715](https://github.com/lapce/lapce/pull/1715): Add support for requests from plugins

### Bug Fixes

- [#1710](https://github.com/lapce/lapce/pull/1710): Fix autosave trying to save scratch files
- [#1709](https://github.com/lapce/lapce/pull/1709): Fix search result ordering
- [#1708](https://github.com/lapce/lapce/pull/1708): Fix visual issue when search panel is placed to either side panel

## 0.2.3

### Features/Changes

- [#1655](https://github.com/lapce/lapce/pull/1655): Add status foreground theme key, use author colour for plugin version
- [#1646](https://github.com/lapce/lapce/pull/1646): Fork the process when started from terminal
- [#1653](https://github.com/lapce/lapce/pull/1653): Paint plugin icons
- [#1644](https://github.com/lapce/lapce/pull/1644): Added "Reveal in File Tree" action to the editor tabs context menu
- [#1645](https://github.com/lapce/lapce/pull/1645): Add plugin search

### Bug Fixes

- [#1651](https://github.com/lapce/lapce/pull/1651): Fixed an issue where new windows would never be created after closing all windows on macOS.
- [#1637](https://github.com/lapce/lapce/issues/1637): Fix python using 7 spaces instead of 4 spaces to indent
- [#1669](https://github.com/lapce/lapce/issues/1669): It will now remember panel states when open a new project
- [#1706](https://github.com/lapce/lapce/issues/1706): Fix the issue that color can't be changed in theme settings

## 0.2.2

### Features/Changes

- [#1643](https://github.com/lapce/lapce/pull/1643): Use https://plugins.lapce.dev/ as the plugin registry
- [#1620](https://github.com/lapce/lapce/pull/1620): Added "Show Hover" keybinding that will trigger the hover at the cursor location
- [#1619](https://github.com/lapce/lapce/pull/1619):
  - Add active/inactive tab colours
  - Add primary button colour
  - Add hover effect in source control panel
  - Add colour preview in settings
- [#1617](https://github.com/lapce/lapce/pull/1617): Fixed a stack overflow that would crash lapce when attempting to sort a large number of PaletteItems
- [#1609](https://github.com/lapce/lapce/pull/1609): Add syntax highlighting for erlang
- [#1590](https://github.com/lapce/lapce/pull/1590): Added ability to open file and file diff from source control context menu
- [#1570](https://github.com/lapce/lapce/pull/1570): Added a basic tab context menu with common close actions
- [#1560](https://github.com/lapce/lapce/pull/1560): Added ability to copy active editor remote file path to clipboard
- [#1510](https://github.com/lapce/lapce/pull/1510): Added support to discard changes to a file
- [#1459](https://github.com/lapce/lapce/pull/1459): Implement icon theme system
  - **This is a breaking change for colour themes!**
  - Colour themes should now use `[color-theme]` table format in theme TOML
  - `volt.toml` now use `color-themes` and `icon-themes` keys. `themes` key is not used anymore.
- [#1554](https://github.com/lapce/lapce/pull/1554): Added XML language support
- [#1472](https://github.com/lapce/lapce/pull/1472): Added SQL language support
- [#1531](https://github.com/lapce/lapce/pull/1531): Improved Ctrl+Left command on spaces at the beginning of a line
- [#1491](https://github.com/lapce/lapce/pull/1491): Added Vim shift+c to delete remainder of line
- [#1508](https://github.com/lapce/lapce/pull/1508): Show in progress when Lapce is self updating
- [#1475](https://github.com/lapce/lapce/pull/1475): Add editor setting: "Cursor Surrounding Lines" which sets minimum number of lines above and below cursor
- [#1525](https://github.com/lapce/lapce/pull/1525): Add editor indent guide
- [#1521](https://github.com/lapce/lapce/pull/1521): Show unique paths to disambiguate same file names
- [#1452](https://github.com/lapce/lapce/pull/1452): Wrap selected text with brackets/quotes
- [#1421](https://github.com/lapce/lapce/pull/1421): Add matching bracket highlighting
- [#1541](https://github.com/lapce/lapce/pull/1541): Order palette items according to last execute time

### Bug Fixes

- [#1566](https://github.com/lapce/lapce/pull/1565)|[#1568](https://github.com/lapce/lapce/pull/1568): Use separate colour for drag and drop background
- [#1459](https://github.com/lapce/lapce/pull/1459): Fix opening currently used logfile
- [#1505](https://github.com/lapce/lapce/pull/1505): Fix proxy download for hosts with curl without -Z flag
- [#1483](https://github.com/lapce/lapce/pull/1483): Fix showing the close icon for the first tab when opening multiple tab
- [#1477](https://github.com/lapce/lapce/pull/1477): Now use `esc` to close searchbar regardless of the current focus
- [#1507](https://github.com/lapce/lapce/pull/1507): Fixed a crash when scratch buffer is closed
- [#1547](https://github.com/lapce/lapce/pull/1547): Fix infinite cycle in workspace symbol search
- [#1628](https://github.com/lapce/lapce/pull/1541): Fix kts files not being recognized

## 0.2.1

### Features/Changes

- [#1050](https://github.com/lapce/lapce/pull/1050): Collapse groups of problems in the problem list panel
- [#1165](https://github.com/lapce/lapce/pull/1165): Command to reveal item in system file explorer
- [#1196](https://github.com/lapce/lapce/pull/1196): Always show close button on focused editor tabs
- [#1208](https://github.com/lapce/lapce/pull/1208): Sticky header breadcrumbs
  - This provides a header at the top which tells you information about the current scope! Especially useful for long blocks of code
  - ![image](https://user-images.githubusercontent.com/13157904/195404556-2c329ebb-f721-4d55-aa22-56a54f8e8454.png)
  - As well, you can see that there is now a breadcrumb path to the current file.
  - A language with syntax highlighting can have this added, even without an LSP. Take a look at `language.rs` if your language isn't supported!
- [#1198](https://github.com/lapce/lapce/pull/1198): Focus current theme/language in palette
- [#1244](https://github.com/lapce/lapce/pull/1244); Prettier plugin panel
- [#1238](https://github.com/lapce/lapce/pull/1238): Improved multicursor selection
- [#1291](https://github.com/lapce/lapce/pull/1291): Use link colour for empty editor buttons
- [#1234](https://github.com/lapce/lapce/commit/07390f0c90c0700d1f69409bf48723d15090c474): Automatic line height
- [#1262](https://github.com/lapce/lapce/pull/1262): Add absolute/relative copy path to file explorer
- [#1284](https://github.com/lapce/lapce/pull/1284): Render whitespace (default: none)
  - ![image](https://user-images.githubusercontent.com/13157904/195410868-f27db85f-d7d2-4197-84f0-12d6c44e2053.png)
- [#1308](https://github.com/lapce/lapce/pull/1308): Handle LSP ResourceOp
- [#1251](https://github.com/lapce/lapce/pull/1251): Add vim's paste-before `P` command
- [#1319](https://github.com/lapce/lapce/pull/1319): Add information page for plugins
- [#1344](https://github.com/lapce/lapce/pull/1344): Replace the branch-selector menu with a scrollable list
- [#1352](https://github.com/lapce/lapce/pull/1352): Add duplicate line up/down commands
- [#1281](https://github.com/lapce/lapce/pull/1281): Implement logic for displaying plugin installation status
- [#1353](https://github.com/lapce/lapce/pull/1353): Implement syntax aware selection
- [#1358](https://github.com/lapce/lapce/pull/1358): Add autosave implementation
- [#1381](https://github.com/lapce/lapce/pull/1381): Show multiple hover items in the hover box
- [#1040](https://github.com/lapce/lapce/pull/1040): Add keybindings for `Shift-Del`, `Shift-Ins`, and `Ctrl-Ins`
- [#1401](https://github.com/lapce/lapce/pull/1401): Merge semantic and tree-sitter syntax highlighting
- [#1426](https://github.com/lapce/lapce/pull/1426): Add cursor position/current selection in status bar
  - ![image](https://user-images.githubusercontent.com/13157904/195414557-dbf6cff1-3ab2-49ec-ba9d-c7507b2fc83a.png)
- [#1420](https://github.com/lapce/lapce/pull/1420): Add LSP `codeAction/resolve` support
- [#1440](https://github.com/lapce/lapce/pull/1440): IME support
- [#1449](https://github.com/lapce/lapce/pull/1449): Plugin settings in the editor support. Though this still needs some work from plugins to expose them all nicely!
- [#1441](https://github.com/lapce/lapce/pull/1441): Button for Case-Sensitive search
- [#1471](https://github.com/lapce/lapce/pull/1471): Add command to (un)install Lapce from/to PATH
- [#1419](https://github.com/lapce/lapce/pull/1419): Add atomic soft tabs: now you can move your cursor over four spaces as if it was a single block

### Syntax / Extensions

- [#957](https://github.com/lapce/lapce/pull/957): Replace existing tree-sitter syntax highlighting code with part of Helix's better implementation
  - This means that syntax highlighting for more languages! Such as fixing markdown support, and making so that languages embedded in others (like JavaScript in HTML) work.
  - Note that not all themes have updated themselves to include the extra scopes/colors.
- [#1036](https://github.com/lapce/lapce/pull/1036): Recognize ESM/CJS extensions for JavaScript/TypeScript
- [#1007](https://github.com/lapce/lapce/pull/1007): Add ability to bind a key shortcut for quitting the editor
- [#1104](https://github.com/lapce/lapce/pull/1104): Add syntax highlighting for Dockerfile, C#, and Nix
- [#1118](https://github.com/lapce/lapce/pull/1118): Recognize `pyi, pyc, pyd, pyw` extensions for Python
- [#1122](https://github.com/lapce/lapce/pull/1122): Recognize extensions for DLang
- [#1335](https://github.com/lapce/lapce/pull/1335): Highlighting for DLang
- [#1153](https://github.com/lapce/lapce/pull/1050): Recognize and add highlighting for Dart
- [#1161](https://github.com/lapce/lapce/pull/1161): Recognize and add highlighting for Svelte and LaTeX files
- [#1299](https://github.com/lapce/lapce/pull/1299): Recognize and add highlighting for Kotlin
- [#1326](https://github.com/lapce/lapce/pull/1326): Recognize and add highlighting for Vue
- [#1370](https://github.com/lapce/lapce/pull/1370): Recognize and add highlighting for R
- [#1416](https://github.com/lapce/lapce/pull/1416): Recognize and add highlighting for Scheme
- [#1145](https://github.com/lapce/lapce/pull/1145): Adds/Fixes highlighting for C/C++/TypeScript/JavaScript/Zig/Bash
- [#1272](https://github.com/lapce/lapce/pull/1272): Adds/Fixes highlighting for Elm/JSX/TSX
- [#1450](https://github.com/lapce/lapce/pull/1450): Add `tf` extension for HCL

### Bug Fixes

- [#1030](https://github.com/lapce/lapce/pull/1030): Don't try to open an font file with an empty name if there is no font family set
- [9f0120d](https://github.com/lapce/lapce/commit/9f0120df85e3aaaef7fbb43385bb15d88443260a): Fix excessive CPU usage in part of the code
- [bf5a98a](https://github.com/lapce/lapce/commit/bf5a98a6d432f9d2abdc1737da2d075e204771fb): Fix issue where sometimes Lapce can't open
- [#1084](https://github.com/lapce/lapce/pull/1084): Use host shell in terminal when running inside Flatpak
- [#1120](https://github.com/lapce/lapce/pull/1120): Make Alt+Backspace work in the terminal properly
- [#1127](https://github.com/lapce/lapce/pull/1127): Improve Julia highlighting
- [#1179](https://github.com/lapce/lapce/pull/1179): Various improvements/fixes to window-tab functionality
- [#1210](https://github.com/lapce/lapce/pull/1210): Fixed closing modified file when closing split
- [#1219](https://github.com/lapce/lapce/pull/1219): Fix append command behavior
- [#1250](https://github.com/lapce/lapce/pull/1250): Fix too long socket path for proxy
- [#1252](https://github.com/lapce/lapce/pull/1252): Check whether the active editor tab index actually exists, avoiding a potential crash
- [#1294](https://github.com/lapce/lapce/pull/1294): Backward word deletion should respect whitespace better
- [#1301](https://github.com/lapce/lapce/pull/1301): Fix incorrect path when going from Url -> PathBuf (such as from an LSP)
- [#1368](https://github.com/lapce/lapce/pull/1368): Fix tabstop for postfix completions
- [#1388](https://github.com/lapce/lapce/pull/1388): Fix regex search within the terminal
- [#1423](https://github.com/lapce/lapce/pull/1423): Fix multiple cursor offset after inserting opening pair
- [#1434](https://github.com/lapce/lapce/pull/1434): Join PATH with correct platform separator
- [#1443](https://github.com/lapce/lapce/pull/1443): Correct terminal font sizing
- [#1453](https://github.com/lapce/lapce/pull/1453): Trim whitespace from search results
- [#1461](https://github.com/lapce/lapce/pull/1461): Load shell environment when launching from GUI
- Many more fixes!

### Other

- [#1191](https://github.com/lapce/lapce/pull/1191): Tone down default inlay hint background color in Lapce dark theme
- [#1227](https://github.com/lapce/lapce/pull/1227): Don't restore cursor mode on undo
- [#1413](https://github.com/lapce/lapce/pull/1413): Disable format-on-save by default. Remember to re-enable this if you want it!
- [#1404](https://github.com/lapce/lapce/pull/1404): Log panics with full backtrace as error
