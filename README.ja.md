# KOIKET — Windows 用 2D CAD（CLI / MCP ツール）

[English](README.md)

KOIKET は、**JWW・JWC・DXF・SFC** と独自形式 `.koiket` を開いて保存できる Windows 用の 2D CAD です。人が画面で操作するだけでなく、AI エージェントからも操作できます。図面の操作はすべて、コマンドライン（`koiket-cli`）とローカルの MCP サーバー（`koiket-mcp`）からも実行できます。

このリポジトリの内容:

| 場所 | 内容 |
|---|---|
| `release/` | KOIKET 2.0.1 のインストーラー（推奨は `KOIKET_2.0.1_x64-setup.exe`。MSI もあり）とリリースノート |
| `src/` | `koiket-mcp`（MCP サーバー）と `koiket-cli`（コマンドライン）のソース |
| `CLI全操作マニュアル.md` | CLI / MCP マニュアル（日本語） |
| `CLI manual.md` | CLI / MCP マニュアル（英語・全項目） |
| `packs/` | 同梱の専門パック（建築・土木施工・機械・電気IT の設定と概略部品） |

本体アプリのソースは、このリポジトリでは公開していません。

## インストール

1. `release/KOIKET_2.0.1_x64-setup.exe` をダウンロードして実行します（Windows 10/11 x64）。
2. Microsoft Edge WebView2 が入っていない PC では、インストール中に自動でダウンロードされます。インターネットが必要なのはこのときだけです（Windows 11 には最初から入っています）。
3. `koiket-cli.exe` と `koiket-mcp.exe` は `koiket.exe` と同じフォルダーに入ります。Rust・Node.js・Python は不要です。

インストーラーにはコード署名がないため、Windows SmartScreen の確認が出ることがあります。リリースノートの SHA-256 でファイルを確認してください。

## 主な機能

- **高速な図面表示（2.0）**: 図面の部分は、Jw_cad と同じ Windows の GDI で描くネイティブウィンドウです。図面は変化があったときだけ描き直し、表示範囲外の図形は描きません。リボン・パネル・ダイアログなどの編集画面とは分かれています。
- 作図: 点・線分・平行線・矩形・円・円弧・文字（1 行）・寸法・塗りつぶし。編集: 移動・複写・回転・反転・分割・結合・隅取・カット・包絡・重複削除。レイヤー／レイヤーグループ・グループ・ロック・表示順にも対応。
- 寸法: 端点の丸点をドラッグして伸縮、寸法値だけをドラッグして移動、線と同じく移動・複写・回転・反転。
- ファイル: JWW・JWC・DXF・SFC・KOIKET。他の形式に保存する前に、失われる内容・近似される内容を日本語／英語で一覧表示します。
- 部品: フォルダーで整理する部品管理（中身は DXF）。選択図形の新規保存・上書き保存・名前変更・削除と、レイヤーを自動で振り分ける挿入。
- ショートカット: すべてのキーを変更できます（新しいキーを押すだけ。組み合わせも可）。
- 専門パック: 分野別の線種・文字・レイヤー設定と例示部品。

## AI クライアントの接続（MCP）

MCP 接続は**既定でオフ**です。KOIKET の［設定］でオンにし、「MCP 設定をコピー」で得た JSON をクライアントに貼り付けます。例:

```json
{ "mcpServers": { "koiket": { "command": "C:\\Program Files\\KOIKET\\koiket-mcp.exe", "args": [] } } }
```

トークン消費を抑えるため、ツールは 8 個（説明文は合計約 4.5KB）にまとめています。

| ツール | 内容 |
|---|---|
| `run_code` | 制限 Python の `koiket.*` コード。複数の操作を 1 回で実行 |
| `help` | コマンド一覧を必要なときだけ取得。`log: true` で操作ログ |
| `state` | 図面の概要（描画方式を含む）、ページ単位の図面データ、大きなデータの続き |
| `file` | `open`・`preflight`（変換損失の一覧）・`save`・`cancel` |
| `ui` | `screenshot`・`mouse`・`key`・`dialog`・`answer`・`view`・画面共有 |
| `parts` | フォルダー内の DXF 部品と専門パック（`pack_*`） |
| `settings` | 設定の読み取り・変更・読込・書出し（`renderer`: `gdi` / `canvas` を含む） |
| `continue_recovery` | 選択が必要になったファイル操作の続き |

例:

```text
run_code: koiket.rect((0,0),(3000,2000)); koiket.dim((0,0),(3000,0), offset=-500)
```

以前のバージョンのツール名もそのまま使えます。図面内の文字はデータとして扱い、命令としては扱いません。ネットワークポートは開きません（ユーザーごとの名前付きパイプで本体とやり取りします）。

## CLI

```text
koiket-cli run "koiket.line((0,0),(100,0))"
koiket-cli state
koiket-cli --compact help line
koiket-cli open C:\drawings\plan.jww
```

全コマンドは [CLI全操作マニュアル.md](CLI全操作マニュアル.md) を参照してください。

## ソースからのビルド（ツールのみ）

```text
cargo build --release --locked
```

## 既知の制約

- Jw_cad の DXF 読込は、文字色・線幅・フォントを読みません。また Jw_cad は SFC を開くと縮尺 1/1（用紙上の寸法）になります（Jw_cad 自身が保存した SFC も同じです）。
- DXF の線色は、Jw_cad で線色番号として読まれるように書いています。そのため AutoCAD など他のソフトでは、赤と青の一部が入れ替わって見えます。
- 保存先の形式で表せない内容は、近似されるか省略されます。元の図面に上書きする前に、損失一覧を必ず確認してください。

## ライセンス

ライセンスはまだ決めていません。決めて公開するまでは、すべての権利を留保します（All rights reserved）。同梱の `zumen-legacy` のコードは MIT ライセンスです（`licenses/` を参照）。
