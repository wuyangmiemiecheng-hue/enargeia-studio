<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia は複数の AI エージェントに対応した Windows 用の 3D 制作環境です。参考画像を添えて言葉で指示し、編集可能な Blender シーンを作成。対象を選んで変更案を確認し、カメラワークを調整して動画を書き出せます。</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 版リリース</b></a> · <a href="../quickstart.md">セットアップガイド</a> · <a href="../architecture.md">アーキテクチャ</a> · <a href="../benchmarks/README.md">ベンチマーク</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · 起動アニメーション"></a><br><sub>起動アニメーション · <a href="../media/README.md#opening">MP4</a></sub></p>

## Enargeia という名前の由来

古代ギリシャの修辞学で、[ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) は聞き手の目の前に情景が浮かぶほど鮮やかな描写を指しました。「カメラがアイランドキッチンの角をかすめると、ウォールナットの扉が一列に見えてくる」。Enargeia では、この一文に参考画像を添えて空間を作り、そのカメラワークを試せます。

## 参考画像からレンダリングまで

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Windows 版 Enargeia 1.1 の実機画面 · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Windows 版 Enargeia 1.1 の実機画面 · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · 撮影指示と参考資料を照合する

フォルダーや ZIP をチャットにドラッグするか、エクスプローラーでコピーしたファイルを **Ctrl+V** で貼り付けます。**＋** から複数のファイルを選ぶこともできます。グループを展開して、エージェントに読み取りを許可する項目を確認してください。Blender を起動する前でも資料について質問できます。

> `A/notes.txt` と `B/notes.txt` にある焦点距離を比べてください。カット表と一致するのはどちらですか？ それぞれの相対パスと、参照した表の行を示してください。

回答の下で参照元を確認できます。プレビューや抜粋はファイルの一部だけを示す場合があります。未知のバイナリ形式なら、位置とバイト数を指定して元のデータを確認できます。[対応ファイル、プライバシー、制限事項](../chat-attachments.md)

### 01 · 部屋の大まかな形を作る

まず Kitchen-A サンプルを開き、「Animation」で 60 フレーム目に移動します。シーン全体とカメラの構図を見比べます。この操作にモデルの呼び出しは不要です。

プロジェクトのコピーか空のプロジェクトから始めます。参考画像を添付し、重視したい寸法の比率を伝えます。写真 1 枚では見えない面の形状を特定できないため、シーン内でスケールと奥行きを確認してください。

モデリングとカメラワークで会話を分けると、元の会話に戻って修正を続けられます。

### 02 · オブジェクトを 1 つだけ修正する

背の高いキャビネットの扉を選び、現在のビューを添付します。適用前に対象と変更範囲を確認します。

> 選択した扉だけをオリーブグリーンにしてください。扉の隙間、厚み、粗さ、カメラ位置は変えないでください。

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　用意した Kitchen-A と Kitchen-B を同じフレームでレンダリングし、オーク色とオリーブグリーンを比較。"></a><br><sub>Shot.01 · F060 · Oak → Olive　/　用意した Kitchen-A と Kitchen-B を同じフレームでレンダリングし、オーク色とオリーブグリーンを比較。</sub></p>

### 03 · カメラワークを確認する

カメラの開始時と終了時の位置・向きを指定するか、動きを言葉で伝えます。焦点距離のスライダーやタイムラインをドラッグし、カメラ映像とシーン全体を見比べます。「Smooth」は実時間に合わせて再生し、「Inspect frames」は各フレームの描画を待ってから次に進みます。

カメラワークを依頼する前にオブジェクトの選択を解除し、先ほどの扉を指定する添付資料を外してください。

> 新しいショットを作り、カメラを 5 秒かけて右へ 35 cm 移動してください。水平を保ち、キッチンのアイランドを常に画面内に収めてください。

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Blender でカメラの位置を固定したまま焦点距離を変えています。扉の縁が画面に入る位置に注目してください。"></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Blender でカメラの位置を固定したまま焦点距離を変えています。扉の縁が画面に入る位置に注目してください。</sub></p>

### 04 · 映像を書き出す

テストフレームを確認してから、シーンのスナップショットをキューに追加します。PNG 連番、または音声なしの H.264 動画（MP4 / MOV）で書き出せます。その後シーンを編集しても、キュー内のスナップショットには影響しません。

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · 映像を書き出す"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 対応エージェント

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — プロジェクトごとの会話、選択したオブジェクトの修正、会話の再開を Windows 実機で検証済みです。公式クライアントのサイドバーへの自動振り分けは未確認です。
- **Claude Code** — 専用アダプターを内蔵。ローカルのクライアントにログインし、接続を確認してから、履歴で Claude Code の新規セッションを作成します。送信前に使用するアカウントと課金方法を確認してください。実機での一連の動作は未検証です。

[クライアント別の対応機能と制限](../agent-compatibility.md)

## 最初のカットを作る

Windows x64 に WebView2 と Blender をインストールします。AI に修正を依頼する場合は、利用するクライアントにログインし、MCP for Blender を設定します。動画出力には libx264 対応の FFmpeg と ffprobe が必要です。

1.1 では、タイトルバーとウィンドウボタンがテーマに合わせて切り替わります。設定の「Connections」で接続を確認し、サイドバーから外観、再生、保存先の設定に戻れます。「About」では GitHub の最新正式版を手動で確認できます。

![ダークテーマのウィンドウ操作ボタン](../media/titlebar-dark.png)
![ライトテーマのウィンドウ操作ボタン](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Windows 版 Enargeia 1.1 の実機画面 · 接続設定と他の項目の切り替え"></a><br><sub>Windows 版 Enargeia 1.1 の実機画面 · 接続設定と他の項目の切り替え</sub></p>

シーンはローカルに保存されます。相談モードを含め、AI へのリクエストでは指示、選択した素材、シーン情報が利用先のサービスへ送信される場合があります。添付内容を確認し、プロジェクトをバックアップしてください。

アプリの表示言語は英語と簡体字中国語です。上部のリンクでガイドの言語を切り替えられます。

[セットアップガイド](../quickstart.md) · [Windows 版リリース](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 設計と実装

Tauri 2 上で React 19 と TypeScript の UI が動作します。Rust 側で操作対象を確認し、SQLite のライブラリを管理します。接続先の Blender がシーンを評価し、別のプロセスがキュー内のスナップショットをレンダリングします。

[設計と実装](../architecture.md) · [開発ノート](../field-notes.md) · [Windows でのビルド](../build.md) · [データの取り扱い](../data-handling.md)

## ベンチマーク

### Windows での再生テスト · 1.0.0 → 1.1.0

同じ PC の 2 画面表示で録画をオフにすると、1 秒あたりの映像の変化は 1.0.0 で 23.756 回、1.1.0 で 23.733 回でした。録画中は 1.1.0 で 23.200 回でした。

![Windows での再生テスト](../benchmarks/1.1.0/dual-view.svg)

[Windows での再生テスト](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### 以前の測定結果

旧ビルド 0.1.11 RC6H2 を Windows、RTX 3060、960 × 540 のビュー 2 面、24 fps のタイムラインで測定しました。両ビューのフレームペアの更新数は毎秒 23.900 組と 23.967 組で、複数の処理を並行したときは毎秒 12.667 組に低下しました。数値は R11 のテスト環境とサンプルシーンに限られます。

2 画面で初回再生した冒頭の 5 秒間は、録画なしで毎秒 23.4 組、録画中で 12.4 組の画像が更新されました。5 秒のカットを初めて見る際の滑らかさは、30 秒間の平均値よりもこの区間の数値に表れます。

![初回再生とリピート再生の冒頭 5 秒間](../benchmarks/opening-window.svg)

![初回と再生 2 回目における画面録画の影響](../benchmarks/playback.svg)

初回の 2 画面再生でフレーム間隔の 95 パーセンタイルは 43.3 ms、画面録画中は 81.2 ms、レンダリング中は 141.7 ms でした。カメラの動きを確認するときは、録画とバックグラウンドレンダリングを止めて試してください。

![負荷ごとのフレーム間隔](../benchmarks/frame-pacing.svg)

旧ビルドの検証 109 件のうち、合格 70 件、進行中 27 件、再検証待ち 6 件、不合格 2 件、実施不能 4 件でした。大規模シーンでの移動や、遅延が大きい環境での一時停止時の同期には課題が残ります。

[ベンチマーク](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [既知の問題](../known-issues.md)

## 開発への参加 · セキュリティ

[開発への参加](../../CONTRIBUTING.md) · [セキュリティ](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

独自に開発したスタンドアロンのコードには MIT、Blender 側の Python コンポーネントには GPL-3.0-or-later が適用されます。第三者のコンポーネントには各提供元の条件が適用されます。 [ライセンスと謝辞](../licensing.md)

[五羊咩咩成](https://orcid.org/0009-0007-7914-0207) による独立プロジェクトです。Blender Foundation、OpenAI、Anthropic との提携関係はありません。
