<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Arke ロゴ"></p>

<h1 align="center">Arke+</h1>

<p align="center"><b>Arkeをベースに、タグ管理・重複検索・クラウド連携などを統合した高機能フォーク。</b><br>
フリーズしない Windows 用ファイル マネージャー。GPU レンダリング、Rust 製。</p>

<p align="center">
  <a href="https://github.com/ametya/Arke/releases"><img src="https://img.shields.io/github/v/release/ametya/Arke?label=version&color=c2410c" alt="最新リリース"></a>
  <a href="https://github.com/ametya/Arke/stargazers"><img src="https://img.shields.io/github/stars/ametya/Arke?style=flat&label=stars&color=c2410c" alt="GitHub のスター数"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 および 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <b>日本語</b> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="プレビュー ペインとコンテキスト メニューを表示してフォルダーを開いた Arke">
</picture>

<div align="center">

### ダウンロード

| | x64 | ARM64 |
| --- | --- | --- |
| **インストーラー** | [arke-setup.exe](https://github.com/ametya/Arke/releases/latest/download/arke-setup.exe) | [ARM64](https://github.com/ametya/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **ポータブル版** | [arke.exe](https://github.com/ametya/Arke/releases/latest/download/arke.exe) | [ARM64](https://github.com/ametya/Arke/releases/latest/download/arke-arm64.exe) |

[すべてのリリース](https://github.com/ametya/Arke/releases)

既存のインストールや設定との互換性のため、GitHub リポジトリ名、実行ファイル名（`arke.exe`）、
データ フォルダー名は従来のままです。アプリの表示名は Arke+ です。

</div>

> [!IMPORTANT]
> upstream Arke は [GitHub Releases](https://github.com/Koimsurai/Arke/releases) と [Scoop bucket](https://github.com/Koimsurai/scoop-bucket)、ミラーの [SourceForge](https://sourceforge.net/projects/arke/) で公開されています。この fork のビルドは [ametya/Arke Releases](https://github.com/ametya/Arke/releases) から入手できます。両プロジェクトが運営していないダウンロードサイトには注意してください。`arke-explorer.com` と `github.com/arke-file-explorer` は[マルウェアを配布しています](https://github.com/Koimsurai/Arke/issues/1034)。リリースページの SHA-256 を確認してください。どちらのビルドも初回起動時に管理者権限を求めません。

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.2 秒</h3>2 万個のファイルをごみ箱へ<br><sub>エクスプローラー：47 秒</sub></td>
    <td align="center" width="25%"><h3>0.7 秒</h3>10 万個のファイルがあるフォルダーを開く<br><sub>エクスプローラー：2〜3 秒</sub></td>
    <td align="center" width="25%"><h3>10 秒</h3>400 万個のファイルがあるディスクのインデックス作成<br><sub>Everything：21 秒</sub></td>
    <td align="center" width="25%"><h3>0</h3>テレメトリ、アカウント、<br>広告なし<br><sub>無料でオープンソース</sub></td>
  </tr>
</table>

## この fork について

**Arke+ は Koimsurai の Arke をベースにした独立した改変フォーク**です。2026-12-12 に変更を加え、上流プロジェクトとは提携・承認関係にありません。AGPL-3.0 と上流のライセンス・通知を維持しています。以下の README は共通のファイルマネージャー機能を説明しています。fork 固有の詳しい状況は英語の
[fork の実装状況](docs/fork-status.md)を参照してください。

アーカイブはフォルダーとして開け、zip ならフォルダーのように編集でき、ツールバーやメニューから展開できます。

スマートフォンや他の USB デバイスには、各デバイスとストレージが許可する範囲で書き込めます。コピー、移動、名前の変更、削除、フォルダーとファイルの作成に対応します。読み取り専用のストレージは変更を先に拒否し、削除は完全削除で事前に確認し、空き容量はデバイスが報告する場合に確認し、途中まで書いたファイルは片付け、移動元のファイルはコピーが完全になってから削除します。

設定 › コンテキスト メニュー ›「メニューの並び順をカスタマイズ」は専用ページです。メニューの種類を切り替え、行をドラッグまたはキーボードで並べ替え、項目を非表示トレイに隠し、元に戻す／リセットでき、ピン留めした Windows コマンドと「プログラムから開く」を管理できます。サイドバーのフォルダーも同じ並び順と非表示設定に従います。

設定 › クラウド アカウントでは、自分のアプリ認証情報で OAuth 2.0 PKCE を使って Dropbox または Google ドライブに接続し、選択したローカル フォルダー内のパスについて「クラウド リンクをコピー」が公式 API で共有リンクを作成します。未接続のアカウント、未選択のルート、API エラーはプロバイダーの Windows のリンクをコピーするコマンドにフォールバックし、OneDrive はシェル コマンドのままです。シークレットとトークンはシステムのシークレット ストアに保存され、settings.json には書き込まれません。設定手順: docs/cloud.md。

保存済み検索は複数の選択フォルダーにまたがれるようになりました。検索オプションで「フォルダー」を選び、現在のフォルダーやほかのフォルダーを追加すると、それぞれのサブフォルダーごとまとめて検索できます。検索はフォルダー一覧とともに保存され、お気に入りからフル パス付きで再オープンします。

## Arke+ で追加した主な機能

### 検索・ファイル整理

- **重複ファイル検索:** `ファイルサイズ` → `先頭 64 KiB` → `SHA-256 全体ハッシュ` の3段階で高速に重複を検出します。結果は読み取り専用ウィンドウに表示され、誤削除を防ぎます。
- **カラータグ＆スマートフォルダー:** 7色のカラータグを付け、フォルダーを横断してタグ別に一覧できるスマートフォルダーを備えています。
- **複数フォルダー・カスタム名対応の保存済み検索:** 「This PC」全体、特定のフォルダーとそのサブフォルダー、または選択した複数のフォルダーをスコープとして保存できます。保存時のスコープで再オープンし、`F2` キーまたは右クリックの「Rename」で自由な名前を付けられます。

### 容量の可視化

- **Details ビューのサイズバー:** 詳細表示の一覧上で、ファイル・フォルダーの相対サイズを視覚的に表示します。
- **インタラクティブ Treemap:** フォルダーや背景の右クリックメニューから **Treemap…** を起動します。フォルダーの中身を親タイルの中に入れ子で描き、全体の階層を面積比タイルで表示します。各階層の小さい項目は **Other** にまとめます。フォルダーをクリックして掘り下げ、**Up** で上の階層へ戻れます。

### 拡張性・クラウド連携

- **Lua 5.4 / WebAssembly (`.wasm`) プラグイン:** 右クリックメニューへの独自コマンド追加と、テキスト、編集可能なテキスト／トグル フィールド、アクション ボタンを備えたパネルの表示に対応します（フィールド値は settings.json に保存され、シークレット ストアではありません）。Wasm は **内蔵 `wasmi` インタープリター**で実行するため、外部の `wasmtime` は不要です。**Settings › Plugins** で読み込み済みプラグインとエラーを確認できます。
- **クラウドストレージ検出:** マウントされた **Google Drive**（`My Drive` / `Shared drives`）と **Dropbox**（`info.json`）を検出し、サイドバーに表示します。**Copy cloud link** にも対応しています。

### パフォーマンスと上流の取り込み

- **計測済みの行構築改善:** タグ未設定時のパス正規化スキップとクラウドルート正規化のキャッシュにより、10万件表示テストの行構築を `0.15 ms` から `0.14 ms` に短縮しました。同じスクロールテストでフレーム間隔は変わりませんでした。
- **upstream `main` の変更を統合:** Linux RC プレビュー（X11/Wayland、deb/rpm/Arch/Nix）、写真サムネイルと HDD インデックスの高速化、拡張子なしファイルのプレビュー、大量の Recycle Bin 削除時の応答改善などを収録しています。
- **上流の機能はそのまま維持:** オプションの USN ジャーナル索引サービス、別プロセスのシェル拡張とピン留め、デュアルペインのフォルダー比較、登録済み Windows Cloud Files ルートの同期状態など。

## 既知の制限

- **Treemap の表示方式:** 子を表示できる大きさより小さいタイルでは入れ子を止め、各階層の小さいタイルは **Other** にまとめます。
- **プラグイン UI:** プラグインパネルはテキスト、編集可能なテキスト／トグル フィールド、アクション ボタンを表示できます。独自のレイアウトやコントロール、設定ページ、サイドバー項目、起動時の処理は追加できません。
- **クラウド連携:** クラウド API は、自分のアプリ認証情報で接続した Dropbox / Google ドライブの共有リンク作成（選択したローカル ルート内の「クラウド リンクをコピー」）に限られます。閲覧・アップロード・同期・共有管理はなく、OneDrive はシェル拡張のままです。未選択のルートや API エラーはプロバイダーのコマンドにフォールバックします（docs/cloud.md）。Google Drive のネイティブ同期状態は、クライアントが Windows Cloud Files に登録した場合だけ表示されます。
- **コード署名:** Authenticode の仕組みは組み込み済みですが、信頼済み証明書が未設定のため現在の Windows 実行ファイルは未署名です。初回起動時に SmartScreen 警告が表示される場合があります。
- **Linux パッケージ:** リリースには `.deb`、`.rpm`、`.pkg.tar.zst` が含まれますが、Arke+ にはまだパッケージリポジトリがありません。そのため `install.sh --package` は使えず、パッケージの更新は新しいリリースファイルをインストールして行います。

## Arke+ を選ぶ理由

- **常に軽快に動きます。** 一覧表示、並べ替え、サムネイル、検索、ファイル操作はすべて UI スレッドの外で実行されます。応答のないネットワーク共有や 100,000 個のファイルがあるフォルダーがあっても、スクロールも入力もタブの切り替えも止まりません。
- **何でも一瞬で見つかります。** Arke はローカル ドライブのファイル名インデックスを保持していて、開いた時点で最新です。
- **たくさんのフォルダーを同時に扱う作業向けです。** タブは縦型のサイドバーに並び、ワークスペースとして保存できます。2 つのペインは同期して閲覧したり、内容を比較したりできます。
- **システムに対して安全です。** こちらから求めない限り、Windows の設定は何も変わりません（[変更される内容と元に戻す方法](docs/system-changes.md)、英語）。他のプログラムのシェル拡張は別プロセスで実行されるため、不具合のある拡張で Arke が落ちることはありません。

Arke が役に立ったら、GitHub で ⭐ を付けていただけると、ほかの人が見つけやすくなります。

## 機能

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="ツール バーの削除ボタンをレイアウト エディターのごみ箱へドラッグしている様子"></picture><br><b>レイアウト エディター</b><br>ツール バーのボタンやサイドバーのセクションをウィンドウ上で直接ドラッグして並べ替え、使わないものは非表示にできます。</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="写真表示をスクロールしている様子。横に月と年が表示されている"></picture><br><b>写真表示</b><br>写真を元の縦横比のまま、切り抜かずに並べ、横に月と年を表示します。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="2 つのペインに分割したタブ。左は詳細表示、右はアイコン表示"></picture><br><b>分割表示</b><br>1 つのタブに 2 つのペインを置き、同期して閲覧したり、内容を比較したりできます。</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Markdown ファイルを表示しているクイックルック"></picture><br><b>クイックルック</b><br>スペース キーで、画像、カメラの RAW ファイル、PDF、Office、Markdown、コード、アーカイブ、動画、音声をプレビューできます。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Arke のコンテキスト メニュー"></picture><br><b>高速なコンテキスト メニュー</b><br>Arke 独自のメニューで、Windows の完全なメニューもワンクリックで開けます。</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="ライトとダークのテーマとアクセント カラーの設定"></picture><br><b>好みの配色</b><br>ライト、ダーク、ダーク グレーのテーマ、アクセント カラー、背景の色合いや画像。</td>
  </tr>
</table>

- **検索**：入力に合わせて、フォルダーまたは PC 全体を検索します。種類、サイズ、日付でのフィルターや、ファイルの中身の検索にも対応します（[検索構文](docs/search.md)、英語）。
- **ファイル**：一時停止、元に戻す、やり直しができるジョブ キュー、一括名前変更、ファイルを集めておくシェルフ。
- **場所**：オフライン時にすぐ失敗するネットワーク共有、OneDrive の状態、スマートフォン、SFTP、WebDAV、FTP（試験的）、zip、7z、tar、RAR のアーカイブ。
- **Windows**：エクスプローラーの代わりにフォルダーを開く設定（オプション）。ランチャーやスクリプトとも連携できます（[連携](docs/integration.md)、英語）。
- **キーボードとスクリーン リーダー**：すべての操作をキーボードで行え、ショートカットはすべて変更できます（[キーボード ガイド](docs/keyboard.md)、英語）。スクリーン リーダーにも対応しています（NVDA で確認済み）。

[すべての機能](docs/features.md)（英語）· [変更履歴](CHANGELOG.md)

## パフォーマンス

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke が 100,000 個のファイルがあるフォルダーを開き、スクロール、並べ替え、絞り込みを同時に行い、閲覧を続けたままオフラインのサーバーを 1 秒以内に報告する様子（実時間）"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/search-compare.gif" alt="C: 全体から 1 つのファイルを、エクスプローラー、Files、Arke で検索する様子（3 倍速。タイマーは実時間の秒数）"><br>C: にある 1 つのファイルを、エクスプローラー、Files、Arke で探す</td>
    <td width="50%" valign="top"><img src=".github/assets/delete-compare.gif" alt="20,000 個のファイル (2.48 GB) が入った同じフォルダーをごみ箱に移動：Arke は 0.2 秒、エクスプローラーは 47.3 秒。その後ごみ箱から復元（5 倍速。タイマーは実時間の秒数）"><br>20,000 個のファイルを Arke とエクスプローラーでごみ箱へ</td>
  </tr>
</table>

| | Arke | 比較対象 |
| --- | --- | --- |
| ディスク全体のインデックスをゼロから作成（約 400 万個のファイル） | 約 10 秒、完了後のメモリは約 130 MB | Everything 1.4.1：21 秒、約 400 MB |
| C: のどこかにある 1 つのファイルを探す | 入力に合わせて結果が表示される | Files 4.3：約 26 秒 · エクスプローラー：30 秒後も結果なし* |
| 100,000 個のファイルがあるフォルダーを開く | 約 0.7 秒、128 MB | File Pilot 0.8.5：1.0〜1.4 秒、563 MB · エクスプローラー：2〜3 秒 |
| 20,000 個のファイル (2.48 GB) をごみ箱に移動 | 0.2 秒 | エクスプローラー：47.3 秒 |

\* Windows Search がインデックス化するフォルダーの外での結果です。対象のフォルダー内であれば、エクスプローラーははるかに速く見つけます。
[測定方法](docs/benchmarks.md)（英語）

### upstream Arke と Arke+ の比較

Core i5-10400 の同じ PC で測定したところ、10万件フォルダーの一覧完成は upstream
v0.12.3 が中央値 491 ms、Arke+ v0.13.0-rc.5 が 456 ms（約7%短縮）でした。列挙とソートは
107.4 ms 対 105.8 ms（約1.5%短縮）です。検索サービスなしで約248万件を走査したインデックス作成は
中央値 60.9 秒対36.0秒でしたが、upstream 側の実行幅は43〜109秒と大きく、暫定値です。記事の
「約10秒」は MFT を読む検索サービスありの結果なので、この測定とは直接比較できません。10万件の
スクロール試験は各3回ともフレーム間隔の中央値が16.67ms、33ms超過は0回でした。Arke+の行組み立ては
平均で0.03ms長い結果でした。
[測定条件と改善余地](docs/benchmarks.md#arke-0123-vs-arke-0130-rc5)（英語）

その後、行描画のパス検索を最適化し、10万件超のスクロール試験で行組み立て平均は0.15msから
0.14msに短縮しました。フレーム間隔の差はありません。この変更前後の計測は最適化した
`release-fast` 開発プロファイルで行ったもので、公開済み RC5 の実行ファイルによる測定ではありません。

## インストール

どちらのダウンロードも同じ Arke+ で、機能も更新も同じです。

- **インストーラー**：スタート メニューと 設定 › アプリ に Arke+ を追加します。管理者の承認なしで自分のアカウント用に、またはすべてのユーザー用にインストールできます。
- **ポータブル版**：任意のフォルダーから実行できる単一の exe です。設定 › バージョン情報と更新 › **この PC から Arke を削除** で削除できます。

Scoop の `arke` パッケージは上流の Arke をインストールし、Arke+ ではありません。Arke+ は上のダウンロードを使用してください。

Arke+ は新しいバージョンを GitHub で約 1 時間ごとに確認し、更新ファイルの minisign 署名を検証してからインストールします。exe は Windows 向けにコード署名されていないため、初回は SmartScreen が確認を求めることがあります。

## FAQ

<details>
<summary><b>自宅や職場でただ使うだけなら、AGPL は影響しますか?</b></summary>

いいえ。ライセンスによって義務が生じるのは、変更を加えた Arke を配布する場合（またはネットワーク経由で提供する場合）だけです。会社の中を含め、使うだけであれば義務はありません。

</details>

<details>
<summary><b>システムの何が変更されますか? どうすれば削除できますか?</b></summary>

こちらから求めない限り、何も変更されません。インストーラー、オプションの検索サービス、オプションの「フォルダーを Arke で開く」設定はレジストリに書き込みますが、削除したりオフにしたりすると元に戻ります。すべてのキーとファイルは [What Arke changes on your system](docs/system-changes.md)（英語）に載っています。設定 › バージョン情報と更新 › **この PC から Arke を削除** で、すべて削除できます。

</details>

<details>
<summary><b>SmartScreen やウイルス対策ソフトが警告するのはなぜですか?</b></summary>

exe はコード署名されておらず、署名のない新しい exe は SmartScreen での評価がないためです。各リリースには SHA-256 チェックサムと VirusTotal のスキャン結果が付いています。`gh attestation verify arke-<version>.exe -R ametya/Arke` で、exe がこの fork のリリース ワークフローでビルドされたことを確認でき、ソースから自分でビルドすることもできます。

ウイルス対策ソフトによっては、許可するまで新しいバージョンのたびにブロックされます。更新後に新しいバージョンが止められた場合、Arke は元のバージョンに戻してそのことを知らせます。`arke.exe` を許可してから、もう一度更新してください。

</details>

<details>
<summary><b>Linux 版や macOS 版は出ますか?</b></summary>

今のところ予定はありません。`crates/core` はほぼプラットフォームに依存しませんが、Arke を Windows で高速にしている部分（MFT インデックス、シェル統合）は Windows 固有です。必要なことを issue で教えてください。

</details>

## Arke がやらないこと

これらは何度も寄せられる要望で、答えはすでに決まっています。[理由と代わりに使えるもの](docs/what-arke-wont-do.md)（英語）。

- **Arke の中で動くプラグイン。** ほかのプログラムは[連携 API](docs/integration.md)（英語）を通じて Arke と連携します。
- **ほかのプログラムにコードを入れること**。たとえば「開く」「保存」ダイアログの置き換え。
- **自分から管理者として実行すること。** 必要な操作のときだけ、その操作について確認します。
- **特定のプログラムだけの特別対応。**
- **頼んでいないネットワーク接続**、またはテレメトリ。
- Arke の中の **Web ブラウザー**。
- **好みごとの設定**、または **Arke を遅くするもの**。
- **プル リクエスト**。1.0 のころまでは受け付けません。

## フィードバック

**設定 › バージョン情報と更新 › 問題を報告** を使うと、バージョン、主な設定、最新のログ行が入力された issue が作成されます。アカウント名、コンピューター名、サーバー名、ファイル名は取り除かれます。Arke が起動しない場合、ログは `%LOCALAPPDATA%\Arke\arke.log` にあります。アイデアや表現の修正も [issue](https://github.com/ametya/Arke/issues) で歓迎します。

## ソースからビルド

Windows 10 または 11、MSVC ビルド ツール、rustup が必要です。

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
```

規約とリリース手順は [CONTRIBUTING.md](CONTRIBUTING.md)、コードの構成は [docs/architecture.md](docs/architecture.md) にあります（どちらも英語）。

## Windows のコード署名

リリース exe は Authenticode 署名されていません。そのため、初回起動時に SmartScreen が警告を表示することがあります。
リリース ワークフローは更新ファイルに Arke の minisign 鍵で署名し、アプリは更新をインストールする前にその署名を検証します。
これは Windows のコード署名とは別の仕組みで、SmartScreen の評価には影響しません。以前の upstream の説明にある SignPath ポリシーは、この fork のリリースには適用されません。

## プライバシー

Arke は、あなたやあなたのファイルに関するデータを一切収集も送信もしません。オンラインに接続するのは、新しいバージョンを GitHub で確認するとき（オフにできます）、ダウンロードするとき、そしてご自身で開くネットワークの場所に接続するときだけです（[詳細](docs/system-changes.md#network-access)、英語）。

## 謝辞

Arke は、Zed エディターの UI フレームワークである [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) の上に作られています。検索構文は [Everything](https://www.voidtools.com/) に倣い、見た目は [Files](https://files.community/) アプリから多くを学び、タブのサイドバーは Arc ブラウザーへのオマージュです。[LINUX DO](https://linux.do) コミュニティに感謝します。

Arke は [阮一峰のテック週刊 #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html) で紹介され、[awesome-rust](https://github.com/rust-unofficial/awesome-rust)、[awesome-gpui](https://github.com/zed-industries/awesome-gpui)、[AlternativeTo](https://alternativeto.net/software/arke/about/) に掲載されています。

名前はギリシャ神話に由来します。アルケーはイリスの双子の姉妹で、どちらも翼を持つ使者です。

## ライセンス

[AGPL-3.0](LICENSE)。サードパーティの通知は [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) に、依存関係のライセンス全文は [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) にあります。

Arke の著作権は © 2026 Koimsurai ([NOTICE](NOTICE))。Arke+ の変更部分も同じ AGPL-3.0 で配布します。
