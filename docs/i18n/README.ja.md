<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="../../docs/i18n/README.zh-CN.md">简体中文</a> · <a href="../../docs/i18n/README.zh-TW.md">繁體中文</a> · <b>日本語</b> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <a href="../../docs/i18n/README.es.md">Español</a> · <a href="../../docs/i18n/README.fr.md">Français</a> · <a href="../../docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="../../docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">使い慣れた Codex アカウントで参考画像を送り、Blender で編集できる 3D シーンを作ります。シーン内を歩き、直したい物を選び、自由視点とカメラ映像を並べて動きを確認できます。</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 版リリース</b></a> · <a href="../../docs/quickstart.md">セットアップガイド</a> · <a href="../../docs/architecture.md">アーキテクチャ</a> · <a href="../../docs/benchmarks/README.md">ベンチマーク</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Enargeia の起動アニメーション"></a><br><sub>新しい名称を反映した起動画面の HTML と CSS から作成したプレビュー · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">MP4 をダウンロード</a></sub></p>

## Enargeia という名前の由来

古代ギリシャの修辞学で、[ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) は聞き手の目の前に情景が浮かぶほど鮮やかな描写を指しました。「カメラがアイランドキッチンの角をかすめると、ウォールナットの扉が一列に見えてくる」。Enargeia では、この一文に参考画像を添えて空間を作り、そのカメラワークを試せます。

## 参考画像からレンダリングまで

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · カメラワークを確認する · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　部屋の大まかな形を作る**<br>
プロジェクトのコピーか空のプロジェクトから始めます。参考画像を添付し、重視したい寸法の比率を伝えます。写真 1 枚では見えない面の形状を特定できないため、シーン内でスケールと奥行きを確認してください。

**02　オブジェクトを 1 つだけ修正する**<br>
キャビネットの扉を選択し、現在のビューを添付して、より濃いウォールナット色にするよう依頼します。適用前に対象と変更案を確認できます。再起動後も同じスレッドで対話を続けられます。

> 選択したキャビネットの扉だけ、もう少し濃いウォールナット色にしてください。粗さ、ほかのマテリアル、カメラは変更しないでください。

**03　カメラワークを確認する**<br>
カメラの開始時と終了時の位置・向きを指定するか、動きを言葉で伝えます。焦点距離のスライダーやタイムラインをドラッグし、カメラ映像とシーン全体を見比べます。「Smooth」は実時間に合わせて再生し、「Inspect frames」は各フレームの描画を待ってから次に進みます。

**04　映像を書き出す**<br>
テストフレームを確認してから、シーンのスナップショットをキューに追加します。PNG 連番、または音声なしの H.264 動画（MP4 / MOV）で書き出せます。その後シーンを編集しても、キュー内のスナップショットには影響しません。

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · 映像を書き出す"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 最初のカットを作る

WebView2 を備えた Windows x64 が必要です。Blender は別途インストールしてください。エージェントによる編集には、サインイン済みのローカル Codex クライアントと MCP for Blender を使用します。動画処理には libx264 対応の FFmpeg と ffprobe が必要です。

アプリはローカルで動作します。ディスカッションモードでも、Codex へのリクエストにより、プロンプト、選択した素材、シーン情報がお使いのアカウントを通じてサービスに送信される場合があります。バックアップを取り、変更内容を毎回確認してください。

アプリの表示言語は英語と簡体字中国語です。上の言語リンクでガイドの翻訳を選べます。Codex との連携は動作確認済みです。公式クライアントのサイドバーでの自動グループ化は未検証です。

[セットアップガイド](../../docs/quickstart.md) · [Windows 版リリース](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 設計と実装

Tauri 2 上で React 19 と TypeScript の UI が動作します。Rust 側で操作対象を確認し、SQLite のライブラリを管理します。接続先の Blender がシーンを評価し、別のプロセスがキュー内のスナップショットをレンダリングします。

[設計と実装](../../docs/architecture.md) · [開発ノート](../../docs/field-notes.md) · [Windows でのビルド](../../docs/build.md) · [データの取り扱い](../../docs/data-handling.md)

## ベンチマーク

旧ビルド 0.1.11 RC6H2 を Windows、RTX 3060、960 × 540 のビュー 2 面、24 fps のタイムラインで測定しました。両ビューのフレームペアの更新数は毎秒 23.900 組と 23.967 組で、複数の処理を並行したときは毎秒 12.667 組に低下しました。v1.0.0 の測定値ではありません。

![初回と再生 2 回目における画面録画の影響](../../docs/benchmarks/playback.svg)

旧ビルドの検証 109 件のうち、合格 70 件、進行中 27 件、再検証待ち 6 件、不合格 2 件、実施不能 4 件でした。大規模シーンでの移動や、遅延が大きい環境での一時停止時の同期には課題が残ります。

[ベンチマーク](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [既知の問題](../../docs/known-issues.md)

## 開発への参加 · セキュリティ

[開発への参加](../../CONTRIBUTING.md) · [セキュリティ](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

独自に開発したスタンドアロンのコードには MIT、Blender 側の Python コンポーネントには GPL-3.0-or-later が適用されます。第三者のコンポーネントには各提供元の条件が適用されます。 [ライセンスと謝辞](../../docs/licensing.md)

[五羊咩咩成](https://orcid.org/0009-0007-7914-0207) による独立プロジェクトです。Blender Foundation および OpenAI との提携関係はありません。
