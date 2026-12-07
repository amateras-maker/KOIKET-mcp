# KOIKET 2.0.1

## 日本語

2.0.0 の不具合修正版です。KOIKET は Jw_cad 専用（Jw_cad が保存する JWW / JWC / SFC / DXF）として調整しました。

### 図面の表示と操作
- 図面に何も表示されない問題を修正しました（線を引いても見えない、十字カーソルが見えない、操作が反映されないように見える）。
  - 原因：GDI の描画ウィンドウの上に WebView の表示が重なっていました。WebView 側のウィンドウに「手前の兄弟ウィンドウを避けて描く」設定（WS_CLIPSIBLINGS）を付けて解決しました。
- 縮小表示で半ピクセルより細かい点を描かないようにしました（Jw_cad と同じ間引き）。

### ファイルを開く
- Jw_cad のファイルをそのまま開けるようにしました。
  - 寸法の部品（フラグ 8192 など）や曲線属性が付いた図形を開けます。値は保持し、JWW 保存で元のまま書き戻します。
  - 仮点、記号点、未知のペン番号、制御文字（^@）で始まる文字も開けます。
  - KOIKET が対応していない種類の寸法は、線・文字・点のグループとして開きます。
  - 円・楕円のソリッドと埋め込み画像は省いて開き、そのことを表示します。
- DXF：未対応の図形（ハッチなど）や空・重複の画層名があっても、その部分だけ省いて開きます。MTEXT は 1 行の文字として読み込みます。Z（高さ）は無視します。
- 読み込み時の確認ダイアログは、省いた内容があるときだけ、開いた後に表示します。

### 保存
- JWW / JWC / SFC / DXF を開いた図面の上書き保存（Ctrl+S）は、元のファイルに同じ形式で保存します（変換で失われる内容があれば保存前に確認します）。
  - 2.0.0 までは .koiket（JSON）で保存していたため、ファイルが数倍の大きさになっていました。
- 新しい図面の上書き保存は JWW で保存します。
- .koiket 形式は整形なしで書き出すようにして小さくしました。

### 確認したこと
- Rust のテスト 49 件、フロントエンドの単体テスト 168 件、画面操作テスト 3 件がすべて合格しました。
- 手元のテスト用ファイル 648 個を一括で開くテストをしました。開けなかったのは、わざと壊したテスト用ファイルと、非常に古い JWW 形式（バージョン 230）だけです。
- Jw_cad 製の Test7.jww（4,207 図形、以前は開けなかったファイル）を実機で開き、画面への表示、十字カーソル、ズーム、作図中のプレビューを確認しました。1 フレームの JavaScript 側の処理は平均 1.3 ms でした。

## English

Bug-fix release for 2.0.0. KOIKET is now tuned for Jw_cad only (JWW / JWC / SFC / DXF as saved by Jw_cad).

- Fixed: nothing appeared in the drawing (new lines, the crosshair cursor and edits were invisible). The WebView covered the native GDI drawing window; the WebView window now gets WS_CLIPSIBLINGS.
- Jw_cad files open as-is: dimension parts and curve groups (flags such as 8192) are opened, kept and written back to JWW. Temporary points, point symbols, unknown pens and ^@ text open. Other dimension kinds open as grouped parts. Circular solids and embedded images are left out with a note.
- DXF: unsupported entities and empty or duplicate layer names no longer stop the import; MTEXT opens as single-line text; Z is ignored.
- Saving: Ctrl+S on an opened JWW/JWC/SFC/DXF writes back to that file in the same format (with the loss check). Before, it saved a .koiket JSON file several times larger. New drawings are saved as JWW. .koiket files are written without indentation.
- Zoomed-out detail finer than half a device pixel is thinned out.
