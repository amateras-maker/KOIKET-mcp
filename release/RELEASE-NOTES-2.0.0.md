# KOIKET 2.0.0

## インストーラー / Installers
- `KOIKET_2.0.0_x64-setup.exe` — SHA256 `864BC7A4FD09F5A752A8FF6EE70401680C7409536C772DEAC752F360921CFD2F`
- `KOIKET_2.0.0_x64_en-US.msi` — SHA256 `46A2B1618C01561B5A2345D8A53AE630D0E9FA04F2A0789683ACF7BD9EAC8B68`

## 図面表示を Windows GDI に切り替え
- 図面の部分を、Windows の GDI で描くネイティブウィンドウにしました（Jw_cad と同じ描画方式）。リボン・パネル・ダイアログなどの編集画面とは分けています。
- 図面は変化があったときだけ描き直します（1.x は何もしていなくても毎秒約 60 回描き直していました）。
- 図面の層（背景・グリッド・図形）は、表示範囲より少し広く描いた画像として保持します。
  - パン（移動）は、その画像をずらして、カーソルや選択表示だけを重ねます。
  - ズームは画像を即座に拡大縮小し、止まったら描き直してくっきりさせます。
  - 編集したときは、変わった図形の範囲だけを描き直します。
- 図面の上に HTML のメニュー・ダイアログ・入力欄が重なる部分は、ネイティブウィンドウから切り抜いて表示します。
- ［設定］＞［図面の表示］で、従来の HTML Canvas に戻せます（再起動後に反映）。CLI/MCP では `settings` の `renderer`（`gdi` / `canvas`）で変更できます。
- CLI/MCP: `state` に描画方式と描画時間（`render`）を追加しました。`screenshot`（drawing）は GDI の描画結果を返します。

## 速度（30,000 図形の合成図面、1040×591 px、1 フレームあたり）
| 操作 / Operation | 1.x（HTML Canvas） | 2.0（GDI） | |
|---|---|---|---|
| パン（全体表示）/ Pan, whole drawing | 72.0 ms | 6.3 ms | 11.4× |
| パン（10 倍拡大）/ Pan, zoomed ×10 | 27.1 ms | 6.6 ms | 4.1× |
| ズーム 1 段 / Zoom step | 72.0 / 27.1 ms | 6.9 / 5.9 ms | 10.5× / 4.6× |
| 編集（全体表示）/ Edit, whole drawing | 81.3 ms | 39.0 ms | 2.1× |
| 編集（10 倍拡大）/ Edit, zoomed ×10 | 29.4 ms | 30.2 ms | 同等 / same |
| 何もしていない 3 秒間の描画回数 / Redraws while idle (3 s) | 180 | 1 | |

ズーム停止後やファイルを開いた直後の、図面層の全体の描き直し（全体表示で約 270 ms）は 1.x の 1 フレームより時間がかかります。そのあいだは拡大縮小した画像が先に表示されます。
A full redraw of the drawing layer, after zooming stops or a file opens (about 270 ms for the whole drawing), takes longer than one 1.x frame; the stretched image is shown in the meantime.

## Drawing display moved to Windows GDI
- The drawing area is now a native window painted with Windows GDI, the same API Jw_cad uses. It is separate from the editor UI (ribbon, panels, dialogs).
- The drawing is redrawn only when something changes. 1.x redrew it about 60 times per second even when idle.
- The drawing layer (background, grid, shapes) is kept as an image covering a margin around the view.
  - Panning moves that image and redraws only the cursor and selection on top.
  - Zooming stretches the image at once, then redraws it sharp when zooming pauses.
  - After an edit, only the area of the changed shapes is redrawn.
- Where an HTML menu, dialog or input box overlaps the drawing, that part is cut out of the native window.
- **Settings > Drawing display** switches back to the HTML canvas (after a restart). In CLI/MCP, use `settings` `renderer` (`gdi` / `canvas`).
- CLI/MCP: `state` now reports the renderer and frame times (`render`). A drawing `screenshot` returns the GDI image.
