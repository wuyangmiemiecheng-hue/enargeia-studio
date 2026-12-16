<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia · 显境</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="../../docs/i18n/README.zh-CN.md">简体中文</a> · <b>繁體中文</b> · <a href="../../docs/i18n/README.ja.md">日本語</a> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <a href="../../docs/i18n/README.es.md">Español</a> · <a href="../../docs/i18n/README.fr.md">Français</a> · <a href="../../docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="../../docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">用自己的 Codex 帳號，在 Blender 裡從一張參考圖建立可編輯的 3D 場景。走進空間，點選要修改的物件，再透過自由視角與攝影機畫面一起檢查運鏡。</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 下載</b></a> · <a href="../../docs/quickstart.md">安裝與連線</a> · <a href="../../docs/architecture.md">技術架構</a> · <a href="../../docs/benchmarks/README.md">效能研究</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Enargeia · 显境 開場動畫"></a><br><sub>以更名後啟動畫面的 HTML 和 CSS 製作的開場預覽 · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">下載 MP4</a></sub></p>

## Enargeia 的名字從何而來？

古希臘修辭學用 [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) 形容一段話的感染力，讓人一聽就彷彿看見眼前的景象。「鏡頭掠過中島邊緣，一排胡桃木櫃門漸漸映入眼簾。」在 Enargeia 裡，你可以為這句話搭配一張參考圖，建立場景，親自試拍這個鏡頭。

## 從參考圖到成片

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · 檢查運鏡 · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　搭建空間**<br>
建立專案或開啟副本，附上參考圖與已知尺寸。在場景裡走動，檢查比例和進深。單張照片看不到的區域仍需要人工判斷。

**02　選取物件再修改**<br>
選取櫃門，附上目前的視圖，描述想要的效果。核對目標與操作後再套用。重新啟動後可以繼續原本的對話，也可以為運鏡另開對話。

> 只把選取的這扇櫃門調成更深的胡桃木色。粗糙度、其他材質和攝影機都保持不變。

**03　檢查運鏡**<br>
儲存起點和終點的機位，或直接描述運鏡。拖曳焦距、逐格檢查時間軸，同時觀察場景和構圖。流暢模式跟隨時間，逐格模式等每一格顯示完成。

**04　輸出影片**<br>
先試算關鍵畫格，再把專案快照加入佇列。之後的修改不會影響排隊中的快照。可輸出 PNG 序列、無聲 H.264 MP4 或 MOV。

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · 輸出影片"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 開始第一個鏡頭

執行環境為 Windows x64 和 WebView2。Blender 需另外安裝。智慧修改需登入本機 Codex 並設定 MCP for Blender。影片處理需要支援 libx264 的 FFmpeg 和 ffprobe。

場景在本機執行。使用 Codex 時，提示詞、選取的素材與場景內容可能透過你的帳號傳送到服務端，討論模式也一樣。建議先備份，逐項檢查修改。

軟體介面支援簡體中文與英文。上方語言連結切換的是專案指南。Codex 官方側欄自動分組仍待驗證。

[安裝與連線](../../docs/quickstart.md) · [Windows 下載](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 技術架構

介面使用 React 19 和 TypeScript，執行於 Tauri 2。Rust 端核對操作目標並管理 SQLite 資料庫。與工作台配對的 Blender 程序負責計算場景，獨立算圖程序依照佇列中的快照輸出。

[技術架構](../../docs/architecture.md) · [開發筆記](../../docs/field-notes.md) · [在 Windows 上建置](../../docs/build.md) · [資料處理](../../docs/data-handling.md)

## 效能研究

歷史版本 0.1.11 RC6H2 在 Windows、RTX 3060、雙視圖各 960 × 540、24 fps 時間軸下，首次與重複播放分別達到每秒 23.900 和 23.967 組畫面變化，混合負載降至 12.667 組。這些數字尚未在 v1.0.0 安裝包上複測。

![螢幕錄影對首次與重複播放的影響](../../docs/benchmarks/playback.svg)

歷史驗收共 109 項，通過 70 項，進行中 27 項，待複測 6 項，失敗 2 項，受阻 4 項。大型場景漫遊與高延遲下的暫停同步仍有限制。

[效能研究](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [已知問題](../../docs/known-issues.md)

## 參與貢獻 · 安全通報

[參與貢獻](../../CONTRIBUTING.md) · [安全通報](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

獨立開發的桌面端程式碼採用 MIT，Blender 端的 Python 元件採用 GPL-3.0-or-later。第三方元件保留各自授權。 [授權與致謝](../../docs/licensing.md)

由[五羊咩咩成](https://orcid.org/0009-0007-7914-0207)獨立開發，與 Blender 基金會及 OpenAI 無隸屬關係。
