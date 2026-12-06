# KOIKET CLI 全操作マニュアル

対象バージョン: 2.0.0

KOIKET の操作を、制限付き Python 形式のコードで、アプリの外（コマンドライン、Python、AI クライアント）から実行する方法をまとめます。

## 1. 全体像

```
koiket-cli.exe / koiket.py / koiket-mcp.exe  ->  名前付きパイプ  ->  KOIKET 本体（図面の状態はここにある）
```

- 図面の状態は常に本体（WebView）が持ちます。CLI・Python・MCP は要求を本体に渡し、結果を受け取るだけです。
- ネットワークのポートは開きません。通信は現在のユーザー専用の名前付きパイプ `\\.\pipe\koiket-<ユーザーSID>` だけです。
- 本体が起動していなければ、CLI と Python クライアントは本体を起動して準備完了まで待ちます（最長 30 秒程度）。

## 2. 同梱ファイルと起動方法

インストール先（MSI / NSIS 共通）に次が入ります。

| ファイル | 役割 |
|---|---|
| `koiket.exe` | 本体 |
| `koiket-cli.exe` | コマンドラインクライアント |
| `koiket-mcp.exe` | MCP サーバー（stdio）。Node/Python 不要 |
| `koiket.py` | Python クライアント（標準ライブラリのみ。`import koiket`） |

MSI の中身（管理用展開）で 4 ファイルすべての同梱を確認済みです。NSIS は生成スクリプト上で同じ 3 ファイル（`koiket.py`、`koiket-cli.exe`、`koiket-mcp.exe`）が配置・アンインストール対象になっていることを確認しました（セットアップ exe の実展開は未実施）。

## 3. CLI（koiket-cli.exe）

```
koiket-cli run "<コード>"            コードを実行（複数行可）
koiket-cli run -f script.py          ファイルから実行（UTF-8、BOM 可）
koiket-cli run -                     標準入力から実行
koiket-cli state | log | ping
koiket-cli help [コマンド名]          コマンド一覧（名前を付けると 1 件）
koiket-cli open <パス> [--discard]   図面を開く
koiket-cli save [パス]               保存（パス省略で現在のファイル）
koiket-cli mouse <action> [x y [to_x to_y]] [--screen]
koiket-cli key <キー>   |   type <文字列>
koiket-cli dialog       |   answer <ボタン> [テキスト]
koiket-cli settings [JSON]  |  view [JSON]
koiket-cli shot <file.jpg|png> [scale] [--window] [--region x,y,w,h] [--full]
```

- 標準出力は JSON、エラーは標準エラー出力へ `E_xxx: メッセージ` 形式で出ます。
- 日本語・空白を含むパスは、引数をそのまま引用符で囲んで渡せます（動作確認済み）。
- `run` の引数に複数行を渡すときは、改行を含む 1 つの文字列として渡します。

### 終了コード

| コード | 意味 |
|---|---|
| 0 | 成功 |
| 1 | KOIKET がエラーを返した（`E_xxx`） |
| 2 | 使い方の誤り、または本体に接続できない |

## 4. コードの書き方（制限 Python）

許可されるのは次だけです。

- 1 行に 1 つの呼び出し: `koiket.line((0,0),(100,0))`
- リテラル（数値、文字列、`True` / `False` / `None`）、タプル、リスト、キーワード引数
- 短縮名: `l`, `c`, `a`, `p`, `t`, `pl`, `r`, `s`, `d`, `del`, `sel`, `selall`, `desel`, `u`（正式名と同じ動作。ログと保存コードは正式名で出力されます）

許可されない: ループ、代入、四則演算、import、関数定義、任意の属性アクセス。構文エラーは `E_SYNTAX`（行・桁つき）。

座標は図面座標（図面単位）です。角度は度（反時計回り、+x が 0 度）。点は `(x, y)`。

### 実行の単位（Undo とバッチ）

- `run` の全文は 1 回の Undo にまとまります。途中で失敗すると全体を取り消します（部分的に残りません）。
- `undo` / `redo` はバッチ（`run` の中）では使えません（`E_BATCH`）。MCP では `key` ツールで `Ctrl+Z` を送ってください。
- 1 回の実行をまたぐバッチは `koiket.begin_batch()` / `koiket.end_batch()` でも作れます。

### 例

```
koiket.file_new(discard=True)
koiket.line((0,0),(100,0))
koiket.circle((50,50),20)
koiket.text((5,5),"日本語 テキスト",height=3.5)
koiket.rect((10,10),(60,40),color=1)
```

## 5. Python クライアント（koiket.py）

```python
import koiket
koiket.run('koiket.line((0,0),(100,0))')
print(koiket.state())
koiket.file_save(r"C:\drawings\a.koiket")
try:
    koiket.run('koiket.bogus()')
except koiket.KoiketError as e:
    print(e.code, e)
```

関数: `run(code)`, `state()`, `log()`, `help(name=None)`, `ping()`, `file_open(path, discard=False)`, `file_save(path=None)`, `screenshot(path=None, target="drawing", region=None, scale=None, format=None, quality=None, full=False)`, `mouse(action, x, y, **options)`, `key(spec)`, `type_text(text)`, `dialog()`, `answer(button, text=None)`, `settings(values=None)`, `view(**values)`, `watch_start(...)`, `watch_frames(since=0, max=5)`, `watch_stop()`。失敗は `KoiketError`（`code` を持つ）。

## 6. API 一覧（`koiket.help()` の内容）

引数の「必須数」は先頭からの必須の位置引数の個数です。それ以降はキーワード引数でも渡せます。`logged` が True のものは操作ログに記録されます（状態取得系は記録されません）。

| コマンド | 引数（必須数） | 短縮名 | ログ | 説明 |
|---|---|---|---|---|
| `koiket.line` | p1, p2, layer, color, rgb, line_type, line_width, group, locked (2) | l | 記録 | Draw a line segment from p1 to p2 |
| `koiket.circle` | center, r, layer, color, rgb, line_type, line_width, group, locked (2) | c | 記録 | Draw a circle (stored as two grouped arcs) |
| `koiket.arc` | center, r, start, end, start_rad, end_rad, layer, color, rgb, line_type, line_width, group, locked (2) | a | 記録 | Draw an arc; start/end in degrees (or start_rad/end_rad in radians), counter-clockwise from +x |
| `koiket.point` | p, layer, color, rgb, line_type, line_width, group, locked (1) | p | 記録 | Place a point |
| `koiket.text` | p, value, height, rotation, font, align, valign, mirrored, layer, color, rgb, line_type, line_width, group, locked (2) | t | 記録 | Place text (height in drawing units, rotation in degrees) |
| `koiket.polyline` | points, closed, layer, color, rgb, line_type, line_width, group, locked (1) | pl | 記録 | Draw a polyline through the points |
| `koiket.rect` | p1, p2, layer, color, rgb, line_type, line_width, group, locked (2) | r | 記録 | Draw an axis-aligned rectangle between two corners (4 lines) |
| `koiket.solid` | points, fill_group, layer, color, rgb, line_type, line_width, group, locked (1) | s | 記録 | Fill a triangle or quadrilateral |
| `koiket.dim` | kind, p1, p2, offset, text, direction, text_color, text_rgb, text_height, text_font, layer, color, rgb, line_type, line_width, group, locked (4) | d | 記録 | Dimension: kind is 'h', 'v' or 'a' |
| `koiket.set_attrs` | ids, layer, color, rgb, line_type, line_width, locked, group, fill_group, height, rotation, value, font, align, valign, mirrored, text_color, text_rgb, text_height, text_font, text_override, kind, direction, undo (0) | - | 記録 | Change attributes (layer, color, line_type, ... text/dimension fields) of the given entities. None removes optional ones. |
| `koiket.set_shape` | id, p1, p2, center, r, start, end, start_rad, end_rad, p, points, closed, offset, undo (1) | - | 記録 | Change the geometry of one entity (p1, p2, center, r, start, end, p, points, closed, offset) |
| `koiket.move` | ids, dx, dy, undo (3) | - | 記録 | Move entities by (dx, dy) |
| `koiket.rotate` | ids, base, target, undo (3) | - | 記録 | Rotate entities about base by the angle of the base-to-target direction |
| `koiket.mirror` | ids, base, target, undo (3) | - | 記録 | Mirror entities across the line through base and target |
| `koiket.delete` | ids (0) | del | 記録 | Delete entities by id (default: the selection). Locked entities are refused. |
| `koiket.group` | ids, id (0) | - | 記録 | Group entities (id: optional group name; random when omitted) |
| `koiket.ungroup` | ids, all (0) | - | 記録 | Remove the group from the entities (all=True: every grouped entity) |
| `koiket.lock` | ids (0) | - | 記録 | Lock entities (default: the selection) |
| `koiket.unlock` | ids (0) | - | 記録 | Unlock entities (default: the selection) |
| `koiket.front` | ids (0) | - | 記録 | Send entities to the front (default: the selection) |
| `koiket.back` | ids (0) | - | 記録 | Send entities to the back (default: the selection) |
| `koiket.order` | ids (1) | - | 記録 | Set the full drawing order (every entity id once, back to front) |
| `koiket.set_layers` | layers, undo (1) | - | 記録 | Replace all layers: list of (name, group, number, visible, selectable, locked, preset) |
| `koiket.set_layer_groups` | groups, undo (1) | - | 記録 | Replace layer group settings: list of (index, name, preset[, scale_denom]) or None |
| `koiket.set_colors` | colors, undo (1) | - | 記録 | Replace the color table: list of (name, argb) |
| `koiket.set_line_widths` | widths, undo (1) | - | 記録 | Replace the line width list (mm) |
| `koiket.set_line_types` | types, undo (1) | - | 記録 | Replace custom line types: list of (id, name, pattern) |
| `koiket.set_removed_line_types` | ids, undo (1) | - | 記録 | Replace the list of hidden standard line types |
| `koiket.set_grid` | visible, spacing, color, line_width, line_type (0) | - | 記録 | Grid settings |
| `koiket.set_scale` | denom (1) | - | 記録 | Drawing scale denominator (100 = 1/100) |
| `koiket.set_defaults` | color, rgb, line_type, line_width, text_color, text_rgb, text_size, text_font, text_align, text_valign (4) | - | 記録 | Defaults used by new shapes (replaces the whole defaults) |
| `koiket.set_base_defaults` | color, rgb, line_type, line_width, text_color, text_rgb, text_size, text_font, text_align, text_valign (0) | - | 記録 | Base defaults before layer presets (no arguments: None) |
| `koiket.set_current_layer` | index (1) | - | 記録 | Current drawing layer, without changing defaults |
| `koiket.select` | ids, add (1) | sel | 記録 | Select entities by id (add=True keeps the current selection) |
| `koiket.select_all` | - (0) | selall | 記録 | Select every selectable entity |
| `koiket.clear_selection` | - (0) | desel | 記録 | Clear the selection |
| `koiket.undo` | - (0) | u | 記録 | Undo the last operation |
| `koiket.redo` | - (0) | - | 記録 | Redo the last undone operation |
| `koiket.layer_add` | name (1) | - | 記録 | Add a layer and return its index |
| `koiket.layer_set` | index (1) | - | 記録 | Make the layer the current drawing layer |
| `koiket.begin_batch` | - (0) | - | 記録 | Start a group of operations that undo as one step |
| `koiket.end_batch` | - (0) | - | 記録 | Finish the group started by begin_batch |
| `koiket.file_new` | discard (0) | - | 記録 | Start a new empty drawing (error if unsaved unless discard=True) |
| `koiket.file_open` | path, discard (1) | - | 記録 | Open a drawing file (provided by the desktop app) |
| `koiket.patch` | spec (1) | - | 記録 | Apply a recorded GUI edit (JSON): remove/replace/order/insert entities and document fields |
| `koiket.state` | - (0) | - | - | Document summary: file, unsaved flag, scale, current layer, counts |
| `koiket.entities` | type, layer, limit, offset (0) | - | - | List entities (filter by type/layer, paginate with limit/offset) |
| `koiket.layers` | - (0) | - | - | List layers |
| `koiket.selection` | - (0) | - | - | List the selected entities |
| `koiket.log` | since (0) | - | - | Operation log lines since a sequence number |
| `koiket.help` | - (0) | - | - | List all commands and short aliases |

共通の図形属性（作図コマンドの末尾引数）: `layer`（レイヤ番号）, `color`（色番号）, `rgb`（直接色）, `line_type`, `line_width`（mm）, `group`, `locked`。

## 7. 操作ログと保存コード

- ログに記録されるのは確定した操作だけです。マウスのホバーや移動は記録されません。切り捨てはしません（上限に達すると警告し、黙って捨てません）。
- GUI での操作は、確定時に図面の前後の差分から、正式名の型付き呼び出し（`koiket.line(...)`, `koiket.set_attrs(...)`, `koiket.move(...)` など）に変換して記録します。これは「保存済み状態との差分を取り、API 呼び出しに置き換える方式」であり、全ての GUI ハンドラを API 経由に書き換えたものではありません。
- どの型付き呼び出しでも再現できない変更だけは `koiket.patch(...)`（JSON 差分）で記録します。通常の全図形・全編集操作の再実行テスト（`tests/guiAll.test.ts`）では patch は使われません。
- ログを新しい図面で再実行すると同じ図面になることをテストで確認しています（図面 JSON 全体の比較）。
- 保存ファイル（formatVersion 3）には、図面から決定的に生成したコード（`cadScript`）が入ります。開いても自動実行はされません（表示用）。

ログ取得: `koiket-cli log`（`{ "text": ..., "count": ... }`）、API の `koiket.log(since)`。

## 8. 画面操作・スクリーンショット・画面共有

### スクリーンショット

- `target`: `drawing`（既定。キャンバスのみ）または `window`（リボン・パネル・ダイアログを含むウィンドウ全体）。
- `region`: `{x,y,w,h}`（その画像のピクセル）。`scale`: 倍率。`format`: `jpeg`（既定）/ `png`。保存先は CLI なら第 1 引数、MCP は `path`。
- ウィンドウ全体は Windows のネイティブ取得（PrintWindow）です。

### 画面共有（フレーム列）

- `watch_start`: 既定 1 枚/秒、上限 5 枚/秒（`fps`）。画面が変わったときだけフレームを作ります。
- `watch_frames(since, max)`: 最大 10 枚まで。最新 30 枚・24 MB までバッファします。
- 停止: `watch_stop`、`max_seconds`（既定 600）、`idle_seconds`（既定 60 秒取得なし）、ウィンドウ非表示、MCP を OFF にしたとき。
- MCP は動画そのものを送る仕組みを持たないため、静止画のフレーム列で代用します。

### マウス・キーボード・ダイアログ

- `mouse`: `action` は `move|down|up|click|dblclick|drag|wheel`。`space` は `drawing`（図面座標。既定）または `screen`（スクリーンショットのピクセル）。ダイアログ表示中は `E_DIALOG_OPEN`。
- `key`: `Enter`, `Escape`, `Ctrl+Z`, `Ctrl+S` のような名前（操作設定のキー名と同じ）。`text` で文字入力。
- `dialog` / `answer`: 表示中のダイアログの取得と、ボタン名での応答。

### 設定

`settings` は設定（テーマ、言語、スナップ、グリッド、縮尺、操作設定など）を取得／変更します。`view` は拡大率・中心・全体表示。

## 9. MCP（AI クライアント接続）

`koiket-mcp.exe` は stdio の MCP サーバーです。**既定では OFF**で、本体の [設定] の「MCP（AI）接続を許可する」をオンにするまで、すべての呼び出しが `E_DISABLED` で拒否されます。

### ツール

ツールは 8 個にまとめています（説明文は合計約 4.5KB。以前は 17〜29 個）。会話のたびに読み込まれる量が少ないので、トークン消費を抑えられます。結果は改行なしの JSON で返します。

| ツール | 使い方 |
|---|---|
| `run_code` | `{code, atomic?, confirm_loss?}` 制限 Python の `koiket.*` コード。複数の操作を 1 回にまとめて送ります。 |
| `help` | `{name?}` コマンド一覧（必要なときだけ取得）。`{log: true}` で操作ログをコードで返します。 |
| `state` | `{}` で概要。`{section, revision?, cursor?, limit?, filter?}` で図面データをページ単位で取得。`{token}` で大きなデータの続き。 |
| `file` | `action`: `open`（`path`, `discard`）/ `preflight`（`path`、損失一覧と `preparation_id` を返す）/ `save`（`path`, `preparation_id`, `confirm_loss`）/ `cancel`。 |
| `ui` | `action`: `screenshot`（画像）/ `mouse`（`op` = move・down・up・click・dblclick・drag・wheel）/ `key` / `dialog` / `answer` / `view` / `watch_start` / `watch_frames`（画像）/ `watch_stop`。 |
| `parts` | 部品（フォルダー内の DXF）。`pack_list`・`pack_install`・`pack_paths`・`pack_prepare`・`pack_commit`・`pack_cancel`・`pack_insert` で専門パック。 |
| `settings` | `action`: `get` / `set` / `capture` / `prepare` / `commit` / `cancel` / `export`。 |
| `continue_recovery` | `{choice, value?}` 途中で止まったファイル操作を続けます。 |

以前のツール名（`open_file`, `save_file`, `drawing_state`, `mouse`, `specialist_pack`, `settings_get` など）もそのまま使えるので、既存のクライアント設定は変更不要です。CLI は `--compact`（または環境変数 `KOIKET_COMPACT=1`）で 1 行 JSON を出力します。

### 部品（parts）

部品は実フォルダー内の DXF です: `部品ルート / フォルダー / 部品名.dxf`（以前の `フォルダー / グループ / 部品名.dxf` も読めます）。既定の部品ルートは `%LOCALAPPDATA%\KOIKET\parts`。本体では［部品］>［部品管理］で、左にフォルダー（＋ 新規作成、✎ 編集＝フォルダー名変更・DXF の名前変更と削除、× 削除）、右に部品のサムネイルが並びます。「選択図形を新規保存」「選択図形で上書き保存」は図面上で基準点をクリックして保存します。削除したものは部品ルートの `.koiket-trash` に残ります。CLI は `koiket-cli parts save --asset 基礎 --name 独立基礎.dxf --preparation-id <id> --confirm-loss [--overwrite]` のように使います。

### 2.0.0 の変更点（図面表示を Windows GDI に）

- 図面の部分は Windows の GDI で描くネイティブウィンドウになりました。リボン・パネル・ダイアログは従来どおり編集画面（WebView）です。図面の上に HTML のメニュー・ダイアログ・入力欄が重なる部分は、ネイティブウィンドウから切り抜くので、そのまま表示・操作できます。
- 図面は変化があったときだけ描き直します（1.x は常に毎フレーム描き直していました）。表示範囲外の図形は描きません。
- `settings` に `renderer` を追加: `gdi`（既定）または `canvas`（1.x の HTML Canvas）。再起動後に反映。［設定］＞［図面の表示］でも切り替えられます。
- `state` の結果に `render`（描画方式・描画回数・1 フレームの平均／直近の時間・GDI の送信統計）を追加。
- `ui` の `screenshot`（`target: drawing`）は GDI の描画結果をそのまま取得します。`target: window` はネイティブ部分も含めたウィンドウ全体です。
- `ui` の `mouse` は従来どおり使えます（実際のマウスと同じ処理に渡します）。

### 1.0.1 の変更点

- 文字は 1 行のみ（改行は `E_ARG`。JWW が改行を保存できないため）。
- 寸法: 補助線・寸法線は端点の丸点で止まる。寸法値は背景なしで、寸法値だけをドラッグで移動できる（寸法とセットのまま、DXF/JWW/JWC/SFC にも反映）。端点の丸点をドラッグで伸縮。移動・複写・回転・反転は寸法単独でも可能（選択外の図形への関連付けは外れます）。
- 変換時の損失メッセージは表示言語（日本語／英語）に合わせて表示。
- 部品管理を 1 つに統合（フォルダー＋DXF）。

- `state` を残しているのは、画像だけでは座標・ID・未保存状態を正確に読めないためです。画像と食い違う場合は `state` が正です。
- `file`（`action: open`）は未保存の変更があると `E_UNSAVED`。`discard: true` を付けたときだけ破棄して開きます。

### Claude Desktop の設定例

`claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "koiket": {
      "command": "C:\\Program Files\\KOIKET\\koiket-mcp.exe"
    }
  }
}
```

### Codex の設定例

`~/.codex/config.toml`:

```toml
[mcp_servers.koiket]
command = "C:\\Program Files\\KOIKET\\koiket-mcp.exe"
```

インストール先は実際の場所に読み替えてください。クライアントを起動する前に、KOIKET の設定で MCP を ON にしてください。

### 動作確認

```
npx @modelcontextprotocol/inspector --cli "C:\Program Files\KOIKET\koiket-mcp.exe" --method tools/list
```

## 10. エラーコード

| コード | 意味 |
|---|---|
| `E_SYNTAX` | 構文エラー（行・桁つき） |
| `E_UNKNOWN` | 存在しないコマンド |
| `E_UNKNOWN_OP` | 存在しない操作名（リモート要求） |
| `E_ARG` / `E_VALUE` / `E_PARAMS` | 引数の不足・型・値の誤り |
| `E_LOCKED` | ロック図形は変更できない |
| `E_SELECTION` / `E_NOT_FOUND` | 選択が空、または指定 ID がない |
| `E_BATCH` | バッチ内で使えない操作（undo/redo など） |
| `E_UNSAVED` | 未保存の変更あり。`discard=True` で破棄 |
| `E_DISABLED` | CLI/Python または MCP が設定でオフ |
| `E_DIALOG_OPEN` / `E_NO_DIALOG` | ダイアログ表示中で操作不可 / 応答するダイアログがない |
| `E_NO_VIEW` / `E_CAPTURE` | キャンバスがない / 画面取得に失敗 |
| `E_NOT_READY` / `E_TIMEOUT` / `E_BUSY` | 本体の準備前・応答待ち超過・実行中 |
| `E_UNSUPPORTED` | この環境では使えない操作 |
| `E_INTERNAL` | 内部エラー（ファイルを開けない等の OS エラーを含む） |

このほかに内部用のコードがあります。未確認の分は、`koiket-cli` のエラー出力にそのまま `E_xxx` として表示されます。

## 11. セキュリティ

- 通信は現在のユーザーの SID だけに許可した名前付きパイプ（`D:P(A;;FA;;;<ユーザーSID>)`）です。アクセス許可の内容は実機で読み取り確認済みです。リモート接続は拒否します。
- **同じユーザーで動く他のプログラムからの要求は防げません。** 信頼できないソフトを同じユーザーで動かさないでください。
- MCP は既定 OFF、CLI/Python は既定 ON（同一ユーザーのパイプのみ）。設定は `%APPDATA%\app.koiket.desktop\settings.json`（`cliEnabled`, `mcpEnabled`）。両方とも [設定] から切り替えられます。
- 別ユーザーからの接続拒否は、このPCにもう 1 人のユーザーがいないため実測していません（ACL の内容の確認のみ）。

## 12. GUI → API 対応表

| GUI の操作 | API / 記録されるログ | 状況 |
|---|---|---|
| 線・円・円弧・点・文字・ポリライン・矩形・塗り・寸法 | `line` `circle` `arc` `point` `text` `polyline` `rect` `solid` `dim` | 対応 |
| 移動・回転・鏡像 | `move` `rotate` `mirror` | 対応 |
| 複写・分割・連結・面取り・カット・包絡・重複削除・部品挿入 | 結果を `line` `circle` など作図呼び出し、`set_shape`、`delete`、`order` に分解して記録 | 結果の図面は再現。専用の API 名は無い（元の操作名はログに残らない） |
| グリップ操作・長さ角度編集・幅高さ編集 | `set_shape` / `set_attrs` | 対応 |
| プロパティ（色・線種・線幅・レイヤ・文字・寸法） | `set_attrs` | 対応 |
| 削除 | `delete` | 対応 |
| 選択・全選択・解除 | `select` `select_all` `clear_selection` | 対応 |
| グループ化・解除・ロック・前面・背面・並び順 | `group` `ungroup` `lock` `unlock` `front` `back` `order` | 対応 |
| レイヤ・色・線幅・線種の編集 | `layer_add` `layer_set` `set_layers` `set_layer_groups` `set_colors` `set_line_widths` `set_line_types` `set_removed_line_types` `set_defaults` `set_base_defaults` `set_current_layer` | 対応 |
| グリッド・縮尺 | `set_grid` `set_scale` | 対応 |
| Undo / Redo | `undo` `redo`（バッチ内は不可） | 対応 |
| 新規・開く・保存 | `file_new` `file_open`、CLI の `save`、`file_save` | 対応（DXF/JWW/JWC の読み書きは GUI 経由。CLI の `open`/`save` で動作確認したのは .koiket） |
| スナップ切替・全体表示・ズーム・パン | `view`（ズーム・中心・全体表示）、`settings`（スナップ）、`mouse wheel` | 対応（スナップはショートカットの `key` でも操作可） |
| テーマ・言語・操作設定 | `settings` | 対応 |
| ダイアログ応答 | `dialog` / `answer` | 対応 |
| CLI パネル開閉・入力/Log 切替 | ステータスバーの `>_` ボタンとウィンドウ内のタブ | GUI のみ |
| 右クリック確定・Esc・Enter・Tab | `mouse`（button 指定）・`key` | 対応 |
| JWC の書き出し | なし | **未対応**（仕様資料が不足しており、読み込みのみ） |
| OCR・PDF 読み取り | なし | **非対応**（外部 AI の役割） |

## 13. 既知の制限

- JWC は読み込みのみです（公式仕様が無く、非公式資料に基づく）。未対応の要素は警告として表示し、黙って捨てません。
- 画面共有は、画面全体（ウィンドウ）を高い fps で取ると本体の CPU 使用率が上がります（実測値は配布時の記録を参照）。
- 同一ユーザーの他プロセスからの要求は防げません（11 章）。
