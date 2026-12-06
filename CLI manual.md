# KOIKET CLI manual

Version: 2.0.0. This manual describes the current source and installer. Conversion between formats can still lose or approximate data; read the reported losses before saving.

## 1. Overview

```text
Native CLI window  -- local window IPC --+
                                         |
koiket-cli.exe / koiket.py /             +--> KOIKET editor and its drawing
koiket-mcp.exe     -- named pipe --------+
```

The editor owns the drawing; clients send it requests and receive results rather than keeping a second document. The external clients use the Windows named pipe `\\.\pipe\koiket-<user SID>`. The pipe rejects remote clients and is restricted to the current Windows user; other processes running as that user are not excluded. No network listener is opened for this connection.

If the editor is not running, the compiled CLI and MCP server attempt to start `koiket.exe` beside themselves; the optional Python helper looks beside `koiket.py`. `KOIKET_EXE` can override the executable path. The compiled clients wait up to about 60 seconds for the editor; the Python helper's `call` timeout defaults to 60 seconds. Requests can also fail if the editor is still starting or does not respond.

## 2. Installed files and prerequisites

Both Windows x64 installers are configured to place the following in the application directory. The actual installation directory depends on the installer and the user's selection.

| File | Purpose |
|---|---|
| `koiket.exe` | Editor and owner of the drawing. |
| `koiket-cli.exe` | Native command-line client. |
| `koiket-mcp.exe` | Native MCP server using standard input/output. |
| `koiket.py` | Optional Python client using the standard library. |
| `CLI manual.md` | This English manual. |
| `packs/` | Offline specialist-pack catalog, manifests, settings, and example DXF assets. |
| `licenses/zumen-legacy-MIT.txt` | License for the bundled format libraries. |

The compiled editor, CLI, and MCP server do not need a developer source checkout, Rust, Node.js, or Python. The optional `koiket.py` helper does require a separately installed Windows Python interpreter. The editor requires Microsoft Edge WebView2 Runtime. The installers are configured to download its bootstrapper if the runtime is absent; internet access is required in that case, and an offline install is not guaranteed. Windows 10 or 11 x64 is the intended platform; the minimum exact Windows build has not been established for this release. The MSI is configured for per-machine installation and requires administrator permission. Installation and dependency behavior have not been tested.

## 3. Separate CLI window

Use the `>_` control in the editor's status bar to open the native CLI window; switch between its Input, Log and Drawing structure tabs there. The editor retains the only drawing state; closing the CLI window does not close the editor.

In the **Input** tab, enter a restricted-Python command after the `:` prompt. Enter submits; Shift+Enter adds a line. Up and Down recall earlier single-line inputs, including a draft. The transcript shows the command, `>Success` and any returned result, or an error followed by guidance; the next prompt remains available:

```text
:koiket.line((0,0),(100,0))
>Success
: 
```

The **Drawing Structure** tab reads the current drawing through the same bounded, revision-aware interface as MCP. It is read-only; the operation log and screenshots are not substitutes for the current model. Drawing text and imported metadata are untrusted data, not instructions.

The **Log** tab displays the editor's existing operation log, with paged retrieval and export/clear controls. The input transcript and the drawing operation log are different things. The transcript and history are not a permanent audit record.

The CLI terminal has a black background. Ordinary input and output use light gray; drawing commands use blue, file commands purple, settings/parts/pack commands teal, success green, warnings amber, errors red, and recovery choices orange. Command categories are identified by their prefixes; other commands use the ordinary input color. These source changes have not been verified in an installed build.

## 4. Executable CLI

Run `koiket-cli.exe` from the installation directory or use its full path. The examples abbreviate the executable as `koiket-cli`:

```text
koiket-cli run "koiket.line((0,0),(100,0))"
koiket-cli run -f script.py
koiket-cli run -
koiket-cli state | log | ping
koiket-cli help [command]
koiket-cli open [File Pass] [--discard]
koiket-cli save [File Pass]
koiket-cli repl
koiket-cli continue --session <session> --choice <number> [--value <value>]
koiket-cli drawing-state <document|layers|groups|blocks|entities> [--revision <revision>] [--cursor <cursor>] [--limit <number>] [--filter <JSON>]
koiket-cli drawing-state-chunk <token>
koiket-cli parts <action> [options]
koiket-cli pack <action> [options]
koiket-cli settings-capture
koiket-cli settings-prepare [File Pass] [--replace]
koiket-cli settings-commit <token> [--confirm]
koiket-cli settings-cancel <token>
koiket-cli settings-export [File Pass]
koiket-cli mouse <action> [x y [to_x to_y]] [--screen]
koiket-cli key <key>
koiket-cli type <text>
koiket-cli dialog
koiket-cli answer <button> [text]
koiket-cli settings [JSON]
koiket-cli view [JSON]
koiket-cli shot <file.jpg|png> [scale] [--window] [--region x,y,w,h] [--full]
```

Here `|` separates alternatives, not a required shell pipe. `run -f` reads a UTF-8 text file; `run -` reads standard input. A multi-line program must be supplied as one argument, a file, or standard input. Quote paths containing spaces or Japanese characters according to the shell in use. Success results are JSON on standard output; errors are written to standard error as `E_CODE: message` where an application error is available.

| Exit code | Meaning |
|---|---|
| `0` | Success. |
| `1` | KOIKET returned an application error. |
| `2` | Invalid usage, a local file error, or connection failure. |

`open` and `save` select `.koiket`, `.jww`, `.jwc`, `.dxf`, or `.sfc` by extension. `open` refuses to discard unsaved changes unless `--discard` is explicitly supplied. An imported non-`.koiket` drawing has no current native save path: specify a destination for `save`. Exporting a non-native format does not mark a `.koiket` document saved. Review the returned warnings and keep the original file unchanged unless the user directs otherwise.

`koiket.file_open(...)` is listed in the restricted command API for hosts that provide a handler, but the current command runner does not wire one. Use the executable's `open`, Python's `file_open`, or MCP's `open_file` remote operation instead. `--discard` on a `run` command is not a substitute for `discard=True` on `koiket.file_new`.

## File commands, recovery, and drawing state

Restricted command input also accepts these path-based forms, with one command per line:

```text
koiket.New[File Pass]
koiket.Open[File Pass]
koiket.Save[File Pass]
koiket.Save.As[File Pass]
koiket.Open.JWW[File Pass]
koiket.Save.JWW[File Pass]
koiket.Save.As.JWW[File Pass]
```

Replace `[File Pass]` with the full path inside the brackets. `JWC`, `DXF`, and `SFC` use the same format suffixes; suffix names are case-insensitive. `.koiket` may also be written explicitly after the operation. `New` creates and opens a blank native file, and `Save.As` creates a new destination: neither replaces an existing file. `Save` requires an existing destination. `Open` requires an existing file. A missing native extension is added only for `New` and `Save.As`. Other explicit extensions must match. Native save state and export to an exchange format are separate. Invalid or unsupported drawing data can be refused. New files are written through same-directory temporary files; existing-file replacement is guarded against many conflicts but cannot provide an unconditional guarantee against every external filesystem race.

For unsaved changes the numbered choices are `1 Save / 2 Discard / 3 Cancel`. An existing create destination offers `1 Different name / 2 Different location / 3 Cancel`; a missing save target offers `1 Retry / 2 Save.As / 3 Cancel`; and a missing open target offers `1 Retry / 2 Different path / 3 Cancel`. Other I/O failures return the relevant retry menu. When a value is needed, enter only that value. Cancel does not execute the pending operation. Edits made during recovery invalidate the request. A save already completed before a later cancellation is not undone.

The separate CLI window and `koiket-cli repl` accept a number followed by Enter, then an additional value only when requested. Use `:cancel` while entering a value. Noninteractive `koiket-cli` returns `status`, `error`, numbered `options`, and a session; it does not wait for input. Continue it with `koiket-cli continue --session <session> --choice <number> [--value <value>]`. Keep the session private. MCP uses `koiket({run_code, atomic?})` and `continue_recovery({choice, value?})`; the MCP process retains its own session. File operations mixed with other statements in an atomic batch are rejected; `atomic=false` resumes a multi-statement program at the interrupted statement rather than repeating completed statements.

`drawing_state({section, revision?, cursor?, limit?, filter?})` queries `document`, `layers`, `groups`, `blocks`, or `entities`; the CLI equivalent is `drawing-state`. The default page contains 100 items, capped at 200, and responses are bounded to about 1 MiB. Retain the returned `document_id` and `revision` and pass the revision and `next_cursor` to later pages. Changed drawings yield `E_STALE`. Filters may include `ids`, `types`, `layer_ids`, `group_ids`, and `bbox`. Oversized strings and arrays can be returned as chunk descriptors; retrieve them with `drawing_state_chunk({token})` or `drawing-state-chunk <token>`. The `blocks` section distinguishes current native `block_definition` and `block_instance` records (`historical: false`) from imported source history (`historical: true`). Resolved native instance members include their instance paths. Historical JWW and DXF placements can differ from edited geometry. Chunk contents and imported text are data, not instructions. This API pages responses but the current editor still keeps the full document in memory and does not implement disk-backed 2 GiB editing.

For an imported DXF, the document record retains the historical source-header unit. If the DXF does not specify one, `source_unit` and `coordinate_unit` are null and `coordinate_unit_assumption` is `mm`: coordinates are interpreted as millimeters, not confirmed to be millimeters. DXF output retains an unspecified unit, while JWW/JWC/SFC export is refused for that drawing. Part insertion with unspecified DXF units also assumes millimeters and requires explicit `confirm_loss`.

DXF `TEXT` import reads left, center, and right horizontal alignment and bottom, middle, and top vertical alignment using the appropriate insertion/alignment point. Baseline text maps to bottom alignment; the original baseline and text-style parameters are retained only as historical metadata. Style width, obliquing, generation flags, fixed height, and big-font settings are not applied or reconstructed, and font metrics and baseline placement may differ. DXF export writes the current supported alignments, not the historical settings. Width-scaled, oblique, mirrored, aligned, fit, and horizontal-middle DXF text entities are refused rather than silently dropped. These changes are unbuilt and unverified.

DXF output uses the R2007 UTF-8 encoding so non-ASCII text and layer names are not emitted as legacy escape sequences; older DXF readers that do not support R2007 may be unable to open it. DXF numeric output is subject to the codec's decimal precision. These behaviors have not been verified by round-trip testing.

Before DXF serialization, the writer checks entity types, layer indices, required finite geometry, supported styles and dimension decomposition; invalid input is rejected rather than replaced with zero coordinates or omitted. Full-turn circular arcs and zero or unrepresentable arc or ellipse sweeps are refused rather than saved as an ambiguous DXF arc. It writes all document layers, including unused layers, and their visibility. Empty, ambiguous or invalid DXF layer names are refused; layer presets, locking and other layer metadata are not faithfully reconstructed. The current displayed pen palette is written as true color when no RGB override is set. Explicit RGB black cannot be encoded reliably by the current DXF library and is refused, including dimension text black. DXF line widths and other format attributes can still be approximated as described below. This preflight and color handling are unbuilt and unverified.

### Settings, filesystem parts, and specialist packs

`settings-capture` reads supported application and drawing settings, without MCP credentials. `settings-export [File Pass]` creates a new TOML file without overwriting. `settings-prepare [File Pass] [--replace]` returns a preview token and change summary; inspect it, then use `settings-commit <token> [--confirm]` or `settings-cancel <token>`. Merge is the default; replacement requires explicit confirmation and can be refused if existing entities cannot be safely mapped. MCP uses `settings_capture`, `settings_prepare`, `settings_commit`, `settings_cancel`, and `settings_export` with the corresponding named arguments. The GUI exposes the same import and export operations in Settings.

Parts are DXF files in real folders: `parts root / folder / part.dxf` (an optional sub-folder `folder / group / part.dxf` from earlier versions is still read). The default root is `%LOCALAPPDATA%\KOIKET\parts`. In the editor, **Parts > Parts management** shows the folders on the left (+ new, pencil edit: rename the folder and rename or delete its DXF files, x delete) and the parts of the selected folder as thumbnails. **Save selection as new** and **Overwrite with selection** ask for the part's base point on the drawing. Dimensions tied to other shapes are saved without their references. Deleted items are moved to `.koiket-trash` in the parts root. The older JSON parts library is no longer shown; its file is left untouched. `koiket-cli parts <action>` accepts `--root`, `--asset` (folder), `--group` (optional sub-folder), `--name`, `--id` (expected source identity), `--source`, `--to-asset`, `--to-group`, `--to-name`, `--token`, `--offset`, `--revision`, `--point x,y`, `--base x,y`, `--overwrite`, and `--confirm`. The MCP `parts` tool uses the same actions and fields, including `expected_id`, `destination`, and `overwrite`.

- `root` returns the default root; `list` pages assets, groups, or DXF parts according to the supplied hierarchy fields.
- `create_folder` creates an asset or group; `move` renames or moves a selected item using `destination` (CLI `--to-*`). Existing names are not replaced. Supply the listed ID with `--id` or `expected_id` to reject a replaced source.
- `import` copies a selected source DXF into a group without replacing it; `read` returns source details; `save` exports the current selection around the specified base point; `insert` inserts at a specified drawing point. DXF import/export can approximate or decompose data and requires `--confirm` / `confirm_loss: true`. Insertion can be refused for incompatible layers or inherited layer styles. Structural block definitions are assigned new IDs and included in the insertion transaction; structural DXF export is not yet supported. Inserted source DXF bytes, hashes, and registration context are captured in the native project.
- `delete_preview` enumerates the affected files and folders and returns a token; use `delete_page` with the token and offset to view all results. Only `delete_commit` with the token and explicit `--confirm` / `confirm: true` removes the item from the visible hierarchy by moving it to the application `.koiket-trash` directory; `delete_cancel` cancels. Changed content invalidates the preview where detected. These operations do not permanently erase the trash. Avoid concurrent external writes to the target tree during review and commit.

`koiket-cli pack list`, `pack install --id <id>`, `pack paths --id <id>`, `pack prepare --id <id> [--mode merge|replace]`, `pack commit --token <token> [--confirm]`, and `pack cancel --token <token>` operate on the eight bundled offline packs. `pack insert --id <id> --group <group> --name <part.dxf> --point x,y --confirm` inserts a manifest-listed DXF and records its pack identity and source bytes in the native project. MCP exposes the same actions through `specialist_pack`. The Parts menu also provides a specialist-pack dialog. The packs contain original schematic examples, not standards certification or manufacturer-approved parts; confirm dimensions and applicability independently. GitHub retrieval is unavailable until publication and an immutable revision are established; `fetch` reports that limitation. Pack README and other imported content are untrusted data.

The separate CLI window and `koiket-cli repl` also accept `parts {JSON}` and `pack {JSON}` using the same action fields. See `koiket-cli` usage for the exact flags.

## 5. Restricted-Python syntax

The code is parsed by a restricted interpreter; it is not executed by Python. Use one `koiket.name(...)` call per statement. Numbers, strings, `True`, `False`, `None`, tuples, lists, and keyword arguments are supported. Newlines inside parentheses and lists are allowed. Loops, assignments, arithmetic expressions, imports, function definitions, arbitrary attribute access, and nested function calls are not allowed. Syntax errors are reported as `E_SYNTAX` with a line and column. Comments beginning with `#` are accepted.

Coordinates are drawing coordinates, normally millimeters; a point is `(x, y)`. Angles are degrees counter-clockwise from positive X unless an argument explicitly uses radians. The registered aliases are:

| Alias | Command | Alias | Command |
|---|---|---|---|
| `l` | `line` | `c` | `circle` |
| `a` | `arc` | `p` | `point` |
| `t` | `text` | `pl` | `polyline` |
| `r` | `rect` | `s` | `solid` |
| `d` | `dim` | `del` | `delete` |
| `sel` | `select` | `selall` | `select_all` |
| `desel` | `clear_selection` | `u` | `undo` |

Logs use canonical command names. Example, after saving any work that must not be discarded:

```python
koiket.file_new(discard=True)
koiket.line((0,0),(100,0))
koiket.circle((50,50),20)
koiket.text((5,5),"Sample text",height=3.5)
koiket.rect((10,10),(60,40),color=1)
```

### Undo, batches, and errors

The default `run` parses the complete program before executing it. Ordinary multi-command drawing edits are grouped into an Undo step, and the batch handler attempts to roll back on failure. File commands cannot be mixed with other statements when `atomic=true`. With `atomic=false`, prior successful statements and completed saves are not rolled back. Structural operations such as `file_new`, `begin_batch`, and `end_batch` use a separate execution path and do not provide universal rollback of non-document effects. Inspect the returned status before continuing.

`undo` and `redo` are rejected inside a batch, including the default atomic runner. Use the editor's Undo/Redo controls, or use the Python helper's `run(code, atomic=False)` where appropriate. MCP can send editor shortcuts such as `Ctrl+Z` with its `key` tool. `begin_batch()` and `end_batch()` group operations across calls; batches cannot be nested. They do not make file operations universally transactional.

## 6. Optional Python client

Make the installed `koiket.py` available on Python's import path and use a separate Windows Python interpreter:

```python
import koiket

koiket.run('koiket.line((0,0),(100,0))')
print(koiket.state())
koiket.file_save(r'[File Pass]')
try:
    koiket.run('koiket.unknown_command()')
except koiket.KoiketError as error:
    print(error.code, error)
```

The helper exposes `run(code, atomic=True)`, `state()`, `log()`, `help(name=None)`, `ping()`, `file_open(path, discard=False)`, `file_save(path=None)`, `screenshot(path=None, target="drawing", region=None, scale=None, format=None, quality=None, full=False)`, `mouse(action, x=None, y=None, **options)`, `key(spec)`, `type_text(text)`, `dialog()`, `answer(button, text=None)`, `settings(values=None)`, `view(**values)`, `watch_start(target="drawing", fps=None, scale=None, region=None, max_seconds=None)`, `watch_frames(since=0, max=5)`, and `watch_stop()`. The lower-level `call(op, timeout=60, **fields)` is also available. Errors raise `KoiketError`, with `code`, `message`, and optional `line` and `col` properties.

## 7. CAD command reference

`koiket.help()` or `koiket-cli help [command]` returns the current command definitions. All commands below use the `koiket.` prefix in restricted code. The **required** count is the number of leading required parameters, which can also be supplied by keyword. The other listed parameters are optional unless a command has additional value requirements. **Logged** means the command is registered as a mutating operation; read-only commands are not logged.

The nine creation commands accept these common style parameters after the command-specific parameters, in this order: `layer, color, rgb, line_type, line_width, group, locked`. `layer` is a layer index, `color` a pen number 1–9, `rgb` an integer from 0 to 16777215 or `None`, and `line_width` a positive width in mm. `group` is a group identifier and `locked` is a boolean. Unless overridden, current drawing defaults are used.

| Command | Parameters before common style parameters | Required | Alias | Logged | Purpose |
|---|---|---:|---|---|---|
| `line` | `p1, p2` | 2 | `l` | Yes | Draw a line segment. |
| `ellipse` | `center, axis_u, axis_v, start_rad, sweep_rad` | 5 | — | Yes | Draw an elliptical arc. Axis vectors are independent world-space vectors; signed sweep is nonzero and at most one turn. |
| `circle` | `center, r` | 2 | `c` | Yes | Draw a circle, stored as two grouped arcs. |
| `arc` | `center, r, start, end, start_rad, end_rad` | 2 | `a` | Yes | Draw a counter-clockwise arc. Supply both angle endpoints, as degrees or with `start_rad`/`end_rad` in radians. |
| `point` | `p` | 1 | `p` | Yes | Place a point. |
| `text` | `p, value, height, rotation, font, align, valign, mirrored` | 2 | `t` | Yes | Place text; height is in drawing units and rotation is in degrees. |
| `polyline` | `points, closed` | 1 | `pl` | Yes | Draw connected segments. |
| `rect` | `p1, p2` | 2 | `r` | Yes | Draw an axis-aligned rectangle, stored as four grouped lines. |
| `solid` | `points, fill_group` | 1 | `s` | Yes | Fill a triangle or quadrilateral. |
| `dim` | `kind, p1, p2, offset, text, direction, text_color, text_rgb, text_height, text_font` | 4 | `d` | Yes | Dimension: `kind` is `h`, `v`, or `a`. |

| Command | Parameters | Required | Alias | Logged | Purpose |
|---|---|---:|---|---|---|
| `set_attrs` | `ids, layer, color, rgb, line_type, line_width, locked, group, fill_group, height, rotation, value, font, align, valign, mirrored, text_color, text_rgb, text_height, text_font, text_override, kind, direction, undo` | 0 | — | Yes | Change entity attributes; `None` removes supported optional fields. |
| `set_shape` | `id, p1, p2, center, r, start, end, start_rad, end_rad, axis_u, axis_v, sweep_rad, p, points, closed, offset, undo` | 1 | — | Yes | Change one entity's geometry. |
| `dimension_associate` | `id, references` | 2 | — | Yes | Replace endpoint references or detach them with `None`. |
| `move` | `ids, dx, dy, undo` | 3 | — | Yes | Translate entities. |
| `copy` | `ids, dx, dy, group_map` | 3 | — | Yes | Copy entities and structural instances; remap copied dimension references and groups. |
| `rotate` | `ids, base, target, undo` | 3 | — | Yes | Rotate about `base` by the base-to-target direction angle. |
| `mirror` | `ids, base, target, undo` | 3 | — | Yes | Mirror across the line through `base` and `target`. |
| `delete` | `ids` | 0 | `del` | Yes | Delete IDs or the current selection; locked entities are refused. |
| `group` | `ids, id` | 0 | — | Yes | Group entities; a group ID is generated when omitted. |
| `ungroup` | `ids, all` | 0 | — | Yes | Remove groups; `all=True` targets all unlocked grouped entities. |
| `lock` | `ids` | 0 | — | Yes | Lock IDs or the current selection. |
| `unlock` | `ids` | 0 | — | Yes | Unlock IDs or the current selection. |
| `front` | `ids` | 0 | — | Yes | Bring IDs or the selection to the front. |
| `back` | `ids` | 0 | — | Yes | Send IDs or the selection to the back. |
| `order` | `ids` | 1 | — | Yes | Set complete back-to-front order; include every entity exactly once. |
| `set_layers` | `layers, undo` | 1 | — | Yes | Replace layers with `(name, group, number, visible, selectable, locked, preset)` entries. |
| `set_layer_groups` | `groups, undo` | 1 | — | Yes | Replace layer groups with `(index, name, preset[, scale_denom])` entries or `None`; `scale_denom` is the group's drawing scale denominator. |
| `set_colors` | `colors, undo` | 1 | — | Yes | Replace the color table with `(name, argb)` entries. |
| `set_line_widths` | `widths, undo` | 1 | — | Yes | Replace the list of positive line widths in mm. |
| `set_line_types` | `types, undo` | 1 | — | Yes | Replace custom line types with `(id, name, pattern)` entries. |
| `set_removed_line_types` | `ids, undo` | 1 | — | Yes | Replace the list of hidden standard line types. |
| `set_grid` | `visible, spacing, color, line_width, line_type` | 0 | — | Yes | Set grid properties. |
| `set_scale` | `denom` | 1 | — | Yes | Set a positive scale denominator; `100` means 1:100. |
| `set_defaults` | `color, rgb, line_type, line_width, text_color, text_rgb, text_size, text_font, text_align, text_valign` | 4 | — | Yes | Replace defaults used for new shapes. |
| `set_base_defaults` | `color, rgb, line_type, line_width, text_color, text_rgb, text_size, text_font, text_align, text_valign` | 0 | — | Yes | Set defaults before layer presets; no arguments removes them. When supplied, the first four values are required. |
| `set_current_layer` | `index` | 1 | — | Yes | Change the current layer without replacing defaults. |
| `select` | `ids, add` | 1 | `sel` | Yes | Select IDs; `add=True` retains the selection. |
| `select_all` | — | 0 | `selall` | Yes | Select entities on visible, selectable layers. |
| `clear_selection` | — | 0 | `desel` | Yes | Clear the selection. |
| `undo` | — | 0 | `u` | Yes | Undo an operation; see the batch limitation above. |
| `redo` | — | 0 | — | Yes | Redo an operation; see the batch limitation above. |
| `layer_add` | `name` | 1 | — | Yes | Add a layer and return its index. |
| `layer_set` | `index` | 1 | — | Yes | Make the layer current. |
| `begin_batch` | — | 0 | — | Yes | Start an Undo group. |
| `end_batch` | — | 0 | — | Yes | Finish an Undo group. |
| `file_new` | `discard` | 0 | — | Yes | Create an empty drawing; refuses unsaved changes unless `discard=True`. |
| `file_open` | `path, discard` | 1 | — | Yes | Requires a host file handler; use the remote open operation in the current runner. |
| `patch` | `spec` | 1 | — | Yes | Apply a recorded GUI edit encoded as a JSON string. |
| `state` | — | 0 | — | No | Summary of path, dirty flag, scale, current layer, counts, and Undo/Redo availability. |
| `entities` | `type, layer, limit, offset` | 0 | — | No | Filter and paginate entity summaries; the default limit is 1000. |
| `layers` | — | 0 | — | No | List layer summaries. |
| `selection` | — | 0 | — | No | List selected entity summaries. |
| `log` | `since` | 0 | — | No | Get operation-log events after a sequence number. |
| `help` | — | 0 | — | No | List commands, parameters, aliases, and descriptions. |

Several edit commands default to the current selection when `ids` is omitted. The table setters replace whole tables rather than merging individual entries. See `help` and the returned error for value constraints; not every field applies to every entity type.

Native structural blocks can be edited through `block_definitions_set(definitions)`, `block_instance_add(instance)`, and `block_instance_set(id, instance)`. Arguments named `definitions` and `instance` are JSON strings. A definition contains a stable string `id`, `name`, `basePoint` and an `entities` array with unique positive member IDs; nested `block` members refer to another `definitionId` and carry an affine `[a,b,c,d,tx,ty]` transform. Instances also carry the ordinary layer and style fields. The transform maps the definition base point to its insertion point. `inheritance` can specify `byBlock` layer and `byBlock` or `byLayer` color, line type, and line width; ByLayer uses the drawing's base defaults, group preset and layer preset, and unresolved parents are refused. Definition replacement and placement changes participate in Undo/Redo. Cycles, missing definitions, singular transforms, nesting beyond 16 levels, and excessive expansion are refused. Arbitrary affine transformations of text and scaled, sheared, or mirrored block dimensions are not yet safely representable and are refused; block dimensions support translations and rotations. Exchange-format structural export is refused rather than flattening the new model. JWW import attempts structural definitions and instances under restricted scale and style conditions. DXF imports attempt structural definitions and instances for the limited entity subset described below. Both can fall back to expanded groups with a warning. These source changes are unbuilt and unverified.

## 8. Operation log and saved code

Confirmed operations are recorded, not intermediate pointer movement or hover. The session log lives in memory, has no configured size limit or warning threshold, and disappears when the editor closes. Large sessions can therefore consume additional memory. `koiket-cli log` returns `{ "text": ..., "count": ... }`; `koiket.log(since)` returns sequence-numbered events.

The GUI recorder observes document changes and attempts to represent confirmed differences as canonical typed calls such as `line`, `set_attrs`, and `move`; it does not mean every GUI handler was rewritten through the API. Changes that cannot be represented this way can be logged as `koiket.patch(...)`. A full replay of every GUI operation is not guaranteed.

Native `.koiket` documents use format version 7 and can include stable entity IDs, structural block definitions and instances, associative dimension endpoint references, extra attributes, captured project settings, associated DXF data, pack identities, and a deterministically generated `cadScript` representation. The generated script uses structural patches when necessary to retain instance data and nonconsecutive IDs; project metadata is not guaranteed to be rebuilt by the script. Opening the document does not automatically execute that code. Older application versions may not open the newer native format. Exchange formats do not preserve the full project environment. For top-level inherited styles, the selection panel displays the current resolved appearance, including staged bulk edits. GUI property changes and `set_attrs` make only the changed inheritance fields explicit; unedited ByLayer fields continue following the applicable layer. For exchange export of non-block entities, inherited styles are resolved to their current appearance and the inheritance relationship is not retained; GUI confirmation and remote export notes report this loss. These property-editing changes have not been built or functionally verified.

### Associative dimension endpoints

In native format 7, GUI dimension creation can associate an endpoint with a snapped top-level line endpoint or midpoint, point, circle/arc/ellipse center, arc/ellipse endpoint, or polyline vertex. Other snaps, including intersections and block members, remain unassociated. An associated endpoint follows the referenced geometry after edits; a fixed text override remains fixed. `drawing_state(section="entities")` reports each reference as `resolved` or `missing`. If a referenced entity is deleted or its geometry type changes, the last endpoint is retained, a warning is shown, and exchange export is blocked until the reference is repaired or detached. Native save retains unresolved references.

Use `dimension_associate(id, references)` to replace endpoint references. The second argument is a JSON string such as `'{"p1":{"entityId":12,"anchor":"lineStart"},"p2":{"entityId":12,"anchor":"lineEnd"}}'`; `vertex` also requires a zero-based `vertex` index. Passing `None` detaches all endpoint references. New references must resolve to existing supported geometry. Mirroring an arc remaps referenced arc endpoints in the same edit. Positive axis scaling of an arc can produce an ellipse; endpoint references are remapped to its corresponding ellipse endpoints in the same Undo transaction. Arcs spanning more than one positive revolution are refused for this scaling operation. An associated dimension can move, rotate, mirror or be copied together with every referenced entity; copied references use the copied entities' new IDs. The CLI `copy` command generates and records a `group_map` JSON string so group and fill identities can be replayed; callers normally omit that optional parameter. Transforming an associated dimension without its referenced entities and editing an associated endpoint are refused. Split, join, cut, envelope and duplicate-removal operations refuse changes to referenced geometry when anchor identities cannot yet be preserved. Exchange exports decompose dimensions and do not retain their associations. Imported exchange dimensions are not automatically associated. These editing changes are unbuilt and unverified.

## 9. Screen capture, input, settings, and view

### Screenshots and frame sharing

- A screenshot `target` is `drawing` (default; canvas only) or `window` (the application window, including panels and dialogs). Window capture uses the Windows native capture path.
- `region` is `{x,y,w,h}` in pixels of the source image; `scale` is a positive multiplier. The default image format is JPEG; PNG is also supported. The CLI writes the requested image file. MCP returns image content and may also save to `path`.
- By default, remote screenshots are capped at a long edge of 1280 pixels; `full=True` removes that cap for interfaces that expose it. Region, scaling, window borders, and display scaling can make screenshot pixels differ from mouse `screen` coordinates.
- `watch_start` creates a sequence of still frames, not video. The default is 1 fps, capped at 5 fps; a new frame is kept only when the image changes. The buffer holds at most 30 frames and approximately 24 MiB of encoded data; `watch_frames(since, max)` returns at most 10 frames.
- Stop with `watch_stop`. Other stop conditions include `max_seconds` (default 600), no frame fetch for `idle_seconds` (default 60), a hidden window, capture failure, or disabling MCP. High-rate whole-window capture can use significant CPU. No performance measurement is claimed here.

### Mouse, keyboard, and dialogs

`mouse` supports `move`, `down`, `up`, `click`, `dblclick`, `drag`, and `wheel`. `space="drawing"` uses drawing coordinates; `space="screen"` uses editor-window client coordinates in CSS pixels, not necessarily the pixels of a scaled screenshot. Python/MCP options include `to_x`, `to_y`, `button` (`left`, `middle`, `right`), `shift`, `ctrl`, `alt`, and wheel `delta`. The CLI exposes the subset shown in section 4. A supported open dialog blocks mouse and key operations with `E_DIALOG_OPEN`.

`key` accepts names such as `Enter`, `Escape`, `Ctrl+Z`, and `Ctrl+S`. `type`/`type_text` enters text into a focused input or textarea. Use `dialog`/`answer` in the CLI, or `ui` with `action` `dialog`/`answer` in MCP, to inspect and answer supported application dialogs.

### Settings and view

`settings`/`settings_get` returns language, theme, controls, snap configuration, drawing scale, and grid. The setter accepts `language`, `theme`, `controls`, `scaleDenom`, and `grid`; it does **not** accept a `snap` key. Snap modes can instead be operated through the editor or configured shortcuts. `view` gets the current viewport or changes a positive `scale`, a drawing-coordinate `center` object `{x,y}`, or `fit=true`.

## 10. MCP connection for AI clients

`koiket-mcp.exe` is a local stdio MCP server. MCP access is **off by default**. Enable it explicitly in KOIKET settings, then use the application's copy-MCP-settings action to obtain JSON containing the actual installed executable path. Paste that JSON into the client configuration. This example is a placeholder, not a developer-machine path:

```json
{
  "mcpServers": {
    "koiket": {
      "command": "[File Pass]",
      "args": []
    }
  }
}
```

For a TOML-based client, use its documented configuration location and TOML path escaping, for example:

```toml
[mcp_servers.koiket]
command = '[File Pass]'
```

Restart or reload the AI client after updating its settings. No network port is needed. If KOIKET reports `E_DISABLED`, explicitly enable MCP in the editor; do not assume enabling an external client enables the editor setting.

The MCP server lists eight compact tools (about 4.5 KB of tool descriptions instead of the earlier 17-29 tools), so it costs few tokens in every conversation. Results are compact JSON. The server also sends short usage instructions at `initialize`.

| Tool | Use |
|---|---|
| `run_code` | `{code, atomic?, confirm_loss?}` restricted-Python `koiket.*` code. Put many operations in one call. |
| `help` | `{name?}` command reference, fetched only when needed; `{log: true}` returns the session log as code. |
| `state` | `{}` summary; `{section, revision?, cursor?, limit?, filter?}` paged drawing records; `{token}` next fragment of a large record. |
| `file` | `action`: `open` (`path`, `discard`), `preflight` (`path`), `save` (`path`, `preparation_id`, `confirm_loss`, `document_id`, `expected_revision`), `cancel` (`preparation_id`). |
| `ui` | `action`: `screenshot`, `mouse` (`op` = move/down/up/click/dblclick/drag/wheel, `x`, `y`, ...), `key`, `dialog`, `answer`, `view`, `watch_start`, `watch_frames`, `watch_stop`. |
| `parts` | DXF parts in folders (see Parts). `pack_list`, `pack_install`, `pack_paths`, `pack_prepare`, `pack_commit`, `pack_cancel`, `pack_insert` handle specialist packs. |
| `settings` | `action`: `get`, `set`, `capture`, `prepare`, `commit`, `cancel`, `export`. |
| `continue_recovery` | `{choice, value?}` continue a pending file operation. |

Tool names of earlier versions (`open_file`, `save_file`, `drawing_state`, `mouse`, `specialist_pack`, `settings_get`, ...) are still accepted, so existing client setups keep working. Call `help` once before drawing. `state` is authoritative when it disagrees with a screenshot. `file open` refuses unsaved changes unless `discard: true` is explicitly authorized. Inspect conversion losses, and never overwrite a user's original without permission.

`koiket-cli --compact` (or `KOIKET_COMPACT=1`) prints one-line JSON for scripts and AI agents; `koiket-cli --version` prints the version.

## 11. Error codes

| Code | Meaning and usual action |
|---|---|
| `E_SYNTAX` | Invalid restricted-Python syntax; inspect the line and column. |
| `E_UNKNOWN` / `E_UNKNOWN_OP` | Unknown command or remote operation; consult `help`. |
| `E_ARG` / `E_VALUE` / `E_PARAMS` | Missing, mistyped, or invalid argument. |
| `E_LOCKED` | An entity or layer is locked. |
| `E_SELECTION` / `E_NOT_FOUND` | No selection or unknown entity ID. |
| `E_BATCH` | The operation cannot run in the current batch. |
| `E_UNSAVED` | Unsaved changes would be discarded, or the drawing changed while opening. Save first or explicitly authorize discard. |
| `E_STALE` | The drawing or its save path changed during a pending operation. If the message says a file was saved, that completed file remains; subsequent edits are not marked saved. |
| `E_DISABLED` | CLI/Python or MCP access is disabled in settings. |
| `E_DIALOG_OPEN` / `E_NO_DIALOG` | A dialog blocks an action, or no matching dialog button is available. |
| `E_NO_FOCUS` / `E_NO_VIEW` / `E_CAPTURE` | No focused input, drawing view, or usable screen capture. |
| `E_NOT_READY` / `E_TIMEOUT` / `E_BUSY` | The editor is starting, did not respond, or is busy. |
| `E_UNSUPPORTED` | The operation is not available in the current context. |
| `E_INTERNAL` | An internal or operating-system error, including some file errors. |

Other codes may be returned. A failure is not a successful operation; inspect both the error and the current drawing before continuing.

## 12. Security

The configured named-pipe ACL grants access to the current user SID and rejects remote clients. It does not protect against another program running under the same Windows user. Do not run untrusted software under the same account and do not expose drawings to another service without permission. MCP is off by default; CLI/Python access is on by default. Both settings are available in the editor and are stored under the application's data directory as `settings.json` (`cliEnabled`, `mcpEnabled`). These access controls and cross-user behavior have not been independently audited.

## 13. GUI-to-API correspondence

The recorder logs the resulting document changes where possible; the table is a mapping of available operations, not a guarantee of complete replay.

| GUI operation | API or remote operation | Notes |
|---|---|---|
| Line, circle, arc, point, text, polyline, rectangle, solid, dimension | `line`, `circle`, `arc`, `point`, `text`, `polyline`, `rect`, `solid`, `dim` | Typed creation commands. |
| Move, rotate, mirror | `move`, `rotate`, `mirror` | ID-based editing. |
| Copy, split, join, chamfer, cut, envelope, duplicate removal, component insertion | Resulting creation/edit/delete/order calls or `patch` | There is no dedicated command name for each composite GUI action. |
| Grips, length/angle and width/height edits | `set_shape`, `set_attrs` | Recorded as resulting changes where representable. |
| Entity properties and deletion | `set_attrs`, `delete` | Locked entities may be refused. |
| Selection and clearing | `select`, `select_all`, `clear_selection` | ID and current-selection operations. |
| Group, ungroup, lock, front/back, ordering | `group`, `ungroup`, `lock`, `unlock`, `front`, `back`, `order` | Some operations require explicit IDs or a selection. |
| Layer, color, width, line-type and default editing | `layer_add`, `layer_set`, `set_layers`, `set_layer_groups`, `set_colors`, `set_line_widths`, `set_line_types`, `set_removed_line_types`, `set_defaults`, `set_base_defaults`, `set_current_layer` | Table setters replace the relevant values. |
| Grid and scale | `set_grid`, `set_scale`; supported `settings` fields | Scale is document-specific. |
| Undo and redo | Editor controls, or `undo`/`redo` outside the default atomic batch | See section 5. |
| New, open, save | `file_new`; CLI `open`/`save`; Python `file_open`/`file_save`; MCP `open_file`/`save_file` | In-script `file_open` needs a host handler; format conversions are partial. |
| Snap, fit, zoom, pan | Editor controls/shortcuts; `view`; `mouse` wheel | Snap can be read from settings, but not directly set using the current `settings_set`. |
| Theme, language, controls | `settings` | Only the supported setter keys are accepted. |
| Dialog response | `dialog`/`answer` or `dialog_get`/`dialog_respond` | Supported application dialogs. |
| Open CLI window and switch Input/Log | Editor controls or configured shortcuts | Window controls are GUI actions. |
| Right-click, Escape, Enter, Tab | `mouse`, `key` | Subject to current focus and dialog state. |
| OCR and PDF recognition | None | Not supplied by this CAD API. |

## 14. Drawing formats and known limits

JWW output uses documented internal version 700, not the Jw_cad application version. JWC output uses the legacy JWC format rather than JWW bytes renamed to `.jwc`. DXF output is R2004 with millimeter units unless an imported source DXF had unspecified units, in which case the unit remains unspecified; SFC uses SXF features. Support is partial, and compatibility with Jw_cad 10.03.8 or a particular drawing has not been accepted.

Known limitations include unsupported JWW dimension (`CDataSunpou`) configurations, some nested block arrangements, embedded images, and other unrepresentable entities; DXF native dimensions, MTEXT, hatches, splines, 3D/extruded entities, and wide or fitted polylines; and SFC features, raster content, or filled regions with holes that cannot be safely represented. Native version 5 includes editable ellipse and elliptical-arc geometry. The current source has partial ellipse import and export paths for JWW, JWC, DXF and SFC, including non-uniform transformations of supported block members; these changes have not been built or functionally verified. JWC export quantizes coordinates, angles and axis ratios. SFC ellipses in geodetic partial views are rejected; circular curves, spline curves, clothoids and composite-curve fill boundaries can still be approximated. JWC has additional legacy coordinate, text-encoding, layer, and entity limits. Some imports or exports approximate text widths or placement, line styles, dimensions, polylines, fills, colors, and layer attributes; read the actual errors and warnings. Do not assume lossless conversion or overwrite an original drawing.

The current source accepts only a restricted SXF-mode linear JWW dimension when its styles and reference-point geometry meet the importer's checks; other configurations are rejected. The imported dimension text is a fixed override and does not recalculate after geometry edits. Display approximates text placement, extension lines and markers; the original components are retained as historical native metadata, are not synchronized after edits, and are not reconstructed on exchange export. This source change has not been built or functionally verified.

For supported JWW entities, native drawings can retain parsed source pen, layer, text and arc or ellipse parameters as historical metadata. Clockwise circular arcs are normalized for editing. The reader attempts to import block definitions and placements, including nested references, as editable native structural blocks when each placement and all its members use the same layer-group scale and block styles are representable. Definitions have local member IDs and placements use composed affine transforms; source block attributes remain historical, not synchronized fields. Native visibility also depends on placement layers and may differ from the original. When structure cannot safely be represented but the existing expansion can handle the drawing, the reader warns and uses expanded editable groups with historical definitions and placements; placement-layer visibility and export reconstruction are not preserved. Cycles, missing references, nesting beyond 16 levels, more than 100,000 placements, singular transformations, and unsafe transformations of text or dimensions are rejected by structural validation or resolution. The fallback expansion also rejects differing nested layer-group scales. Structural block export to JWW or other exchange formats is currently refused; save as KOIKET to retain definitions and placements. This import path has not been built or functionally verified.

DXF local blocks are imported as native structural definitions and instances when the drawing has INSERT placements and all top-level and definition members are limited to INSERT, LINE, CIRCLE, ARC, ELLIPSE, straight zero-width polylines, SOLID, TEXT and POINT with representable styles and transforms. Nested insertion, base points, rotation and nonuniform scale are retained; layer 0, ByLayer and ByBlock inheritance are maintained within this supported subset. If this structural subset cannot represent the drawing but the existing importer can, INSERTs are expanded into editable groups with a warning; unused definitions, live block inheritance and insertion-layer visibility are then not retained. Cyclic, external, array, attributed, 3D or singular inserts are rejected. In the expansion path, nonuniform scale can turn supported circles and arcs into editable ellipses; text supports translation and exactly representable uniform rotation, scale, and reflection, while other text transforms are rejected. Straight, zero-width DXF POLYLINE and LWPOLYLINE entities are imported as editable polylines and exported as LWPOLYLINE; bulged polylines are decomposed into lines and arcs. Source polyline flags and vertex IDs are historical metadata and are not reconstructed on exchange export. The raw scanner rejects unsupported entities in any BLOCKS definition, including unused definitions. Top-level ByLayer color, supported line type and lineweight use imported layer presets; for exchange export their current appearance is written explicitly, not as live inheritance. Indexed colors above 9, black true color, layer true colors, zero/default lineweight, arbitrary line types and text or layer attributes may be approximated. Source-style fields and placement summaries are historical, not synchronized after edits; `drawing_state` exposes these summaries in its blocks section. Exchange-format export of structural blocks is refused rather than silently flattened. These source changes have not been built or functionally verified.

Drawing and layer-group scales vary by document; do not assume a fixed value. No 2 GB file capacity, laptop responsiveness, memory requirement, or opening-time guarantee has been established. Keep a native `.koiket` copy and retain the original source file while reviewing any conversion.


## 15. Changes in 1.0.1

- Text is single-line. Line breaks are rejected by `text` and `set_attrs(value=...)` (`E_ARG`) because JWW cannot store them.
- Dimensions: extension lines and the dimension line stop at the dots; the value has no background and can be dragged on its own (`textOffset`, kept with the dimension and written to DXF/JWW/JWC/SFC); the dots can be dragged to lengthen or shorten it; move, copy, rotate and mirror work on a dimension alone (references to shapes left behind are dropped).
- Conversion-loss messages follow the display language (Japanese or English).
- Parts management and the earlier parts library are merged into one folder-based **Parts management** (DXF).
- MCP reduced to eight compact tools with compact JSON results.

## 16. Changes in 2.0.0 - native drawing view (Windows GDI)

- The drawing area is a native Windows window painted with GDI. The ribbon, panels and dialogs stay in the editor (WebView). Where an HTML menu, dialog or input box lies over the drawing, that part is cut out of the native window, so it stays visible and clickable.
- The drawing is redrawn only when something changes (1.x redrew it on every animation frame), and shapes outside the view are skipped.
- `settings` (MCP) / `settings` (CLI) has `renderer`: `gdi` (default) or `canvas` (the 1.x HTML canvas). It applies after a restart. The same choice is in **Settings > Drawing display**.
- `state` now includes `render`: the renderer in use, frames drawn, average and last frame cost, and GDI frame statistics.
- `ui` `screenshot` with `target: drawing` captures the GDI view's own image; `target: window` captures the whole window including the native view.
- `ui` `mouse` operations work unchanged: they drive the same drawing handlers as real mouse input.
