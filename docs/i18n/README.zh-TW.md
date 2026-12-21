<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia · 显境</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <b>繁體中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia 是支援多種 AI 助手的 Windows 3D 創作工作台。用自然語言將參考圖建成可編輯的 Blender 場景，選取物件審查變更，再設計運鏡、試算並匯出影片。</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 下載</b></a> · <a href="../quickstart.md">安裝與連線</a> · <a href="../architecture.md">技術架構</a> · <a href="../benchmarks/README.md">效能研究</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · 開場動畫"></a><br><sub>開場動畫 · <a href="../media/README.md#opening">MP4</a></sub></p>

## Enargeia 的名字從何而來？

古希臘修辭學用 [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) 形容一段話的感染力，讓人一聽就彷彿看見眼前的景象。「鏡頭掠過中島邊緣，一排胡桃木櫃門漸漸映入眼簾。」在 Enargeia 裡，你可以為這句話搭配一張參考圖，建立場景，親自試拍這個鏡頭。

## 從參考圖到成片

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Enargeia 1.1 Windows 安裝版實錄 · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Enargeia 1.1 Windows 安裝版實錄 · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · 對照拍攝需求與參考素材

將資料夾或 ZIP 拖進聊天室，在檔案總管複製檔案後按 **Ctrl+V** 貼上，或用 **＋** 選取多個檔案。展開群組，確認允許 AI 代理程式讀取的項目。開啟 Blender 之前，就能先討論這些資料。

> 比較 `A/notes.txt` 和 `B/notes.txt` 記載的焦距。哪一個符合分鏡表？請列出各自的相對路徑，並註明引用了表中的哪一列。

在回覆下方查看檔案來源。預覽圖或摘錄可能只涵蓋部分內容。若遇到陌生的二進位格式，可指定偏移量和位元組數來讀取原始資料。[支援的檔案、隱私與限制](../chat-attachments.md)

### 01 · 搭建空間

先預覽現有鏡頭。開啟 Kitchen-A 範例，切到「動畫」，將時間軸拖至第 60 格，比對場景與攝影機構圖。此步驟無須呼叫模型。

建立專案或開啟副本，附上參考圖與已知尺寸。在場景裡走動，檢查比例和進深。單張照片看不到的區域仍需要人工判斷。

在專案中另開對話，將建模和運鏡分開處理。回到原對話即可接續先前的修改。

### 02 · 選取物件再修改

選取高櫃門板，附上目前的視圖。核對建議變更的對象與範圍，再確認套用。

> 只把選取的門板改成橄欖綠。保留門縫、厚度、粗糙度和機位。

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　Kitchen-A 與 Kitchen-B 的預製彩現對照，顯示同一畫格從橡木色到橄欖綠的變化。"></a><br><sub>Shot.01 · F060 · Oak → Olive　/　Kitchen-A 與 Kitchen-B 的預製彩現對照，顯示同一畫格從橡木色到橄欖綠的變化。</sub></p>

### 03 · 檢查運鏡

儲存起點和終點的機位，或直接描述運鏡。拖曳焦距、逐格檢查時間軸，同時觀察場景和構圖。流暢模式跟隨時間，逐格模式等每一格顯示完成。

規劃整段運鏡前，先取消選取物件並移除只針對該物件的附件，以免新的要求只套用到剛才的櫃門。

> 另建一個鏡頭，讓攝影機在 5 秒內向右平移 35 公分，維持水平，讓中島始終留在畫面內。

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Blender 固定機位焦距示範。觀察櫃門邊緣如何隨視角變化進出畫面。"></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Blender 固定機位焦距示範。觀察櫃門邊緣如何隨視角變化進出畫面。</sub></p>

### 04 · 輸出影片

先試算關鍵畫格，再把專案快照加入佇列。之後的修改不會影響排隊中的快照。可輸出 PNG 序列、無聲 H.264 MP4 或 MOV。

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · 輸出影片"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 支援的 AI 代理程式

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — 已在 Windows 上測試專案對話、修改所選物件與接續對話。官方用戶端側邊欄能否自動分組仍待確認。
- **Claude Code** — 內建介接程式。先登入本機用戶端，檢查連線後在對話清單新增 Claude Code 對話。傳送前須確認使用目前帳號及其計費方式。完整實機流程仍待驗證。

[查看各用戶端支援的操作與限制](../agent-compatibility.md)

## 開始第一個鏡頭

在 Windows x64 上安裝 WebView2 與 Blender。若要透過 AI 修改場景，請登入選用的用戶端並設定 MCP for Blender。影片輸出需要支援 libx264 的 FFmpeg 與 ffprobe。

1.1 的標題列和視窗按鈕會配合深淺主題。前往「設定 → 連線設定」檢查工具，仍可從側邊欄切回外觀、播放與儲存設定。在「關於」中可手動查詢 GitHub 正式版本。

![深色視窗控制按鈕](../media/titlebar-dark.png)
![淺色視窗控制按鈕](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Enargeia 1.1 Windows 安裝版實錄 · 在連線設定與其他頁面間切換"></a><br><sub>Enargeia 1.1 Windows 安裝版實錄 · 在連線設定與其他頁面間切換</sub></p>

場景儲存在本機。提出 AI 請求時，提示詞、所選素材與場景內容可能透過你的帳號傳送至服務端，討論模式也一樣。傳送前核對附件，重要專案請先備份。

軟體介面支援簡體中文與英文。上方的語言連結用於切換本指南的語言。

[安裝與連線](../quickstart.md) · [Windows 下載](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 技術架構

介面使用 React 19 和 TypeScript，執行於 Tauri 2。Rust 端核對操作目標並管理 SQLite 資料庫。與工作台配對的 Blender 程序負責計算場景，獨立算圖程序依照佇列中的快照輸出。

[技術架構](../architecture.md) · [開發筆記](../field-notes.md) · [在 Windows 上建置](../build.md) · [資料處理](../data-handling.md)

## 效能研究

### Windows 播放實測 · 1.0.0 → 1.1.0

雙視圖關閉錄影時，1.0.0 與 1.1.0 每秒可見畫面變化分別為 23.756 和 23.733 次。開啟錄影時，1.1.0 為 23.200 次。資料來自同一台電腦。

![Windows 播放實測](../benchmarks/1.1.0/dual-view.svg)

[Windows 播放實測](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### 歷史測量

歷史版本 0.1.11 RC6H2 在 Windows、RTX 3060、雙視圖各 960 × 540、24 fps 時間軸下，首次與重複播放分別達到每秒 23.900 和 23.967 組畫面變化，混合負載降至 12.667 組。數據來自 R11 的歷史測試，適用於當時使用的電腦與場景。

雙視圖首次播放的前 5 秒，關閉螢幕錄影時每秒更新 23.4 組畫面，開啟錄影時為 12.4 組。對一段 5 秒的運鏡而言，這比整段 30 秒的平均值更能反映第一次觀看的體驗。

![首次播放與重播的前 5 秒](../benchmarks/opening-window.svg)

![螢幕錄影對首次與重複播放的影響](../benchmarks/playback.svg)

首次雙視圖播放的畫格間隔第 95 百分位為 43.3 毫秒，螢幕錄影時升至 81.2 毫秒，同時算圖時達 141.7 毫秒。檢查運鏡節奏前，建議先關閉錄影並暫停背景算圖。

![不同負載下的畫格間隔](../benchmarks/frame-pacing.svg)

歷史驗收共 109 項，通過 70 項，進行中 27 項，待複測 6 項，失敗 2 項，受阻 4 項。大型場景漫遊與高延遲下的暫停同步仍有限制。

[效能研究](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [已知問題](../known-issues.md)

## 參與貢獻 · 安全通報

[參與貢獻](../../CONTRIBUTING.md) · [安全通報](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

獨立開發的桌面端程式碼採用 MIT，Blender 端的 Python 元件採用 GPL-3.0-or-later。第三方元件保留各自授權。 [授權與致謝](../licensing.md)

由[五羊咩咩成](https://orcid.org/0009-0007-7914-0207)獨立開發，與 Blender 基金會、OpenAI 或 Anthropic 無隸屬關係。
