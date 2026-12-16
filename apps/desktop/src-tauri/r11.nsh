; Loaded by the NSIS CLI before MUI pages. tauri-utils 2.8.2 lacks uninstall image keys.
!define MUI_UNICON "${TAURIDIR}\icons\icon.ico"
!define MUI_HEADERIMAGE_UNBITMAP "${TAURIDIR}\icons\header.bmp"
LangString EnargeiaWelcome 2052 "安装 Enargeia · 显境。$\r$\nLet words become visible.$\r$\n$\r$\n显境使用独立的资料库。请保存工程，退出正在运行的显境。旧版用户请保留原资料库，并用副本打开已有工程。$\r$\n$\r$\n首次启动后，请检查 Blender、Codex 登录、MCP 和 FFmpeg。Blender 需另行安装。"
LangString EnargeiaWelcome 1033 "Install Enargeia.$\r$\nLet words become visible.$\r$\n$\r$\nSave your work and quit Enargeia before updating it. Enargeia uses a separate library. Keep your previous library and open copies of older projects.$\r$\n$\r$\nAt first launch check Blender, Codex sign-in, MCP and FFmpeg. Install Blender separately."
!define MUI_WELCOMEPAGE_TEXT "$(EnargeiaWelcome)"
