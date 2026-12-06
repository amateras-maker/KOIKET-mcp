# KOIKET 1.0.1

## インストーラー / Installers
- `KOIKET_1.0.1_x64-setup.exe` — SHA256 `943D0424BDCDEAE76846EF2A89D7FBF710A85D04C9A03C6D3EB889CD3314DC8F`
- `KOIKET_1.0.1_x64_en-US.msi` — SHA256 `8E9BA37E1119FA94EDA2166BCA7CA7DC53FB783F64797C02BD9F18D59CF930B6`

## 変更点
- 寸法線: 補助線・寸法線は端点の丸点で止まるようにしました。寸法値の黒い背景をなくし、寸法線が途切れないようにしました。寸法値の色は文字と同じ方法で設定します。
- 寸法線: 端点の丸点をドラッグして伸縮できます。寸法値だけをドラッグして移動できます（寸法とセットのまま）。寸法線だけでも移動・複写・回転・反転できます。
- 部品: 従来の部品管理と統合し、フォルダー単位で DXF を管理する「部品管理」にしました（＋ 新規、✎ 名前変更と DXF 管理、× 削除）。新規保存・上書き保存に対応し、寸法を含む図形も登録できるようにしました。
- 専門パック: 画面を作り直しました。インストール版で起きていた「Cannot inspect path」エラーを修正しました。
- 文字は 1 行のみにしました（JWW が改行を保存できないため）。
- 変換時の損失メッセージを、表示言語（日本語／英語）に合わせて表示するようにしました。
- 操作設定: キー表示と「> _ <」を中央寄せにしました。
- MCP: ツールを 8 個にまとめ、トークン消費を減らしました（以前のツール名も使えます）。CLI に `--compact` と `--version` を追加しました。

## Changes
- Dimensions: extension and dimension lines now stop at the end dots. The value no longer has a black background, so the dimension line is no longer cut. The value's color is set the same way as text color.
- Dimensions: drag the end dots to lengthen or shorten a dimension, and drag the value on its own (it stays part of the dimension). A dimension can be moved, copied, rotated or mirrored on its own.
- Parts: the two parts managers are merged into one folder-based Parts management for DXF parts. It supports new and overwrite saves, and shapes that include dimensions can now be registered.
- Specialist packs: new layout. Fixes the "Cannot inspect path" error seen in installed builds.
- Text is single-line, because JWW cannot store line breaks.
- Conversion-loss messages follow the display language (Japanese or English).
- MCP is reduced to eight compact tools (older tool names still work). The CLI gains `--compact` and `--version`.
