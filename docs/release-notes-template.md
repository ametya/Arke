# Arke+ release notes template

Copy the block for the language you need into GitHub Releases and replace
`{{version}}` and `{{date}}`. For a release candidate, say "Release candidate";
for the first stable release, say "Initial stable release". Keep the known
limitations: they are part of the honest status.

## English

```markdown
## Arke+ {{version}} ({{date}})

**Arke+** is a fork of [Arke](https://github.com/Koimsurai/Arke) focused on file organization,
visual disk analysis, cloud drive detection, and plugin extensibility, while keeping the original
GPUI application's responsiveness.

### Highlights

- **Search and organization:** three-stage Duplicate File Finder (size → first 64 KiB → full
  SHA-256), seven-color tags with smart folders, and saved searches with a This PC or folder scope
  and custom names.
- **Disk visualization:** inline size bars in Details, and an interactive **Treemap** from the
  folder or background context menu that draws the whole folder tree as nested proportional tiles.
- **Plugin engine:** Lua 5.4 and `.wasm` plugins with context-menu commands and read-only text
  panels. Wasm runs in a built-in `wasmi` interpreter, so no external runtime is needed.
  `Settings › Plugins` lists loaded plugins and errors.
- **Cloud detection:** mounted Google Drive (`My Drive` / `Shared drives`) and Dropbox (`info.json`)
  appear in the sidebar with **Copy cloud link**.
- **Performance:** 100,000-entry row construction improved from `0.15 ms` to `0.14 ms` in the local
  scroll test; frame pacing was unchanged. Includes the upstream `main` improvements at the fork
  base, such as the Linux RC preview (X11/Wayland, deb/rpm/Arch/Nix), faster thumbnails and HDD
  indexing, and extensionless-file preview.

### Notes and verification

- Release artifacts are signed with the fork's `minisign` key; each download has a SHA-256 and a
  `.minisig`.
- Windows binaries do not yet have an Authenticode certificate, so SmartScreen may warn on first
  launch.
- Treemap nests the folder tree inside folder tiles and sums tiny tiles into **Other** at each
  level. Plugin panels are read-only text. Cloud features use local mount/path detection rather
  than provider APIs; Google Drive native sync state appears only when its client registers a
  Windows Cloud Files root.
```

## 日本語

```markdown
## Arke+ {{version}} ({{date}})

高速ファイラー [Arke](https://github.com/Koimsurai/Arke) をベースに、ファイル整理・容量の可視化・
クラウド検出・プラグイン拡張を統合したフォーク版 **Arke+** のリリースです。元の GPUI
アプリケーションの応答性を維持しています。

### ハイライト

- **検索・整理:** 3段階の重複ファイル検索（サイズ → 先頭 64 KiB → SHA-256 全体）、7色のカラータグと
  スマートフォルダー、This PC またはフォルダー範囲を指定でき、カスタム名を付けられる保存済み検索。
- **容量の可視化:** Details ビューのサイズバーと、フォルダー／背景の右クリックメニューから開ける
  **Treemap**。フォルダーの中身を親タイルの中に入れ子で描き、全体の階層を面積比タイルで表示します。
- **プラグイン:** Lua 5.4 と `.wasm` プラグイン。右クリックメニューのコマンドと読み取り専用テキスト
  パネルに対応します。Wasm は内蔵 `wasmi` インタープリターで実行するため外部ランタイムは不要です。
  `Settings › Plugins` で読み込み済みプラグインとエラーを確認できます。
- **クラウド検出:** マウントされた Google Drive（`My Drive` / `Shared drives`）と Dropbox
  （`info.json`）をサイドバーに表示し、**Copy cloud link** に対応します。
- **パフォーマンス:** ローカルのスクロールテストで10万件の行構築が `0.15 ms` から `0.14 ms` に改善。
  フレーム間隔は変わりません。Linux RC プレビュー（X11/Wayland、deb/rpm/Arch/Nix）、サムネイルと
  HDD インデックスの高速化、拡張子なしファイルのプレビューなど、fork ベース時点の upstream
  `main` の改善も含みます。

### 確認事項

- リリース成果物は fork の `minisign` 鍵で署名されています。各ダウンロードには SHA-256 と
  `.minisig` が付きます。
- Windows 実行ファイルは Authenticode 証明書が未設定のため、初回起動時に SmartScreen 警告が
  表示される場合があります。
- Treemap はフォルダーの中身を入れ子で描き、各階層の小さなタイルは **Other** にまとめます。
  プラグインパネルは読み取り専用テキストです。クラウド機能はクラウド API ではなくローカルの
  パス／マウント検出で、Google Drive のネイティブ同期状態は Windows Cloud Files に登録されている
  場合だけ表示されます。
```
