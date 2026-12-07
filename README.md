# KOIKET — 2D CAD for Windows (CLI / MCP tools)

[日本語](README.ja.md)

KOIKET is a 2D CAD application for Windows that opens and saves **JWW, JWC, DXF and SFC** drawings and its own `.koiket` format. It is built to be used by people *and* by AI agents: every drawing operation is also available from a command line client (`koiket-cli`) and a local Model Context Protocol server (`koiket-mcp`).

This repository contains:

| Path | Contents |
|---|---|
| `release/` | Windows installers for KOIKET 2.0.1 (`KOIKET_2.0.1_x64-setup.exe` recommended, or the MSI) and release notes |
| `src/` | Source of `koiket-mcp` (MCP server) and `koiket-cli` (command line client) |
| `CLI manual.md` | Full CLI / MCP manual (English) |
| `CLI全操作マニュアル.md` | CLI / MCP manual (Japanese) |
| `packs/` | Bundled specialist packs (settings and schematic example parts for architecture, construction, mechanical and electrical/IT work) |

The editor application's own source is not published here.

## Install

1. Download `release/KOIKET_2.0.1_x64-setup.exe` and run it (Windows 10/11 x64).
2. If Microsoft Edge WebView2 is missing (rare on Windows 11), the installer downloads it; internet access is needed only then.
3. `koiket-cli.exe` and `koiket-mcp.exe` are installed next to `koiket.exe`. No Rust, Node.js or Python is required.

The installer is not code-signed, so Windows SmartScreen may ask for confirmation. Check the SHA-256 values in the release notes.

## Main features

- **Fast drawing display (2.0):** the drawing area is a native Windows window drawn with GDI, the same graphics API Jw_cad uses. It is redrawn only when something changes, and shapes outside the view are skipped. The editor UI (ribbon, panels, dialogs) stays separate.
- Drawing: points, lines, parallel lines, rectangles, circles, arcs, text (single-line), dimensions and fills. Editing: move, copy, rotate, mirror, split, join, fillet, cut, envelope and duplicate removal. Also layers and layer groups, groups, locks and draw order.
- Dimensions: drag the end dots to lengthen or shorten; drag the value on its own; move/copy/rotate/mirror like lines.
- Files: JWW, JWC, DXF, SFC and KOIKET. Before saving to another format, KOIKET lists what will be lost or approximated, in Japanese or English.
- Parts: a folder-based parts library (DXF files). Save the selection as a part, overwrite it, rename, delete, and insert with automatic layer assignment.
- Shortcuts: every key can be reassigned (press the new key; combinations allowed).
- Specialist packs: line types, text and layer settings, plus example parts for each field.

## Connect an AI client (MCP)

MCP access is **off by default**. Enable it in KOIKET **Settings**, then use **Copy MCP settings** and paste the JSON into your client, for example:

```json
{ "mcpServers": { "koiket": { "command": "C:\\Program Files\\KOIKET\\koiket-mcp.exe", "args": [] } } }
```

The server exposes eight compact tools (about 4.5 KB of descriptions) to keep token use low:

| Tool | Use |
|---|---|
| `run_code` | Restricted-Python `koiket.*` code; batch many operations in one call |
| `help` | Command reference on demand; `log: true` returns the session log |
| `state` | Drawing summary (including how the drawing is rendered), paged drawing records, or fragments of large records |
| `file` | `open`, `preflight` (lists conversion losses), `save`, `cancel` |
| `ui` | `screenshot`, `mouse`, `key`, `dialog`, `answer`, `view`, screen watching |
| `parts` | DXF parts in folders, and specialist packs (`pack_*`) |
| `settings` | Read, change, import and export settings (including `renderer`: `gdi` / `canvas`) |
| `continue_recovery` | Continue a file operation that needs a choice |

Example:

```text
run_code: koiket.rect((0,0),(3000,2000)); koiket.dim((0,0),(3000,0), offset=-500)
```

Tool names from older versions are still accepted. Text inside drawings is treated as data, never as instructions. No network port is opened: the server talks to the running editor through a per-user Windows named pipe.

## CLI

```text
koiket-cli run "koiket.line((0,0),(100,0))"
koiket-cli state
koiket-cli --compact help line
koiket-cli open C:\drawings\plan.jww
```

See [CLI manual.md](CLI%20manual.md) for all commands.

## Build the tools from source

```text
cargo build --release --locked
```

## Known limits

- Jw_cad's DXF import does not read text color, line width or font. Jw_cad opens every SFC at scale 1/1 (paper units), including its own SFC files.
- DXF line colors are written so that Jw_cad reads them as pen numbers. In AutoCAD and similar software, some reds and blues may look swapped.
- Conversions can approximate or drop data that the target format cannot hold. Always read the loss list before saving over an original.

## License

No license has been chosen yet, so all rights are reserved until one is published. The bundled `zumen-legacy` code is MIT licensed (see `licenses/`).
