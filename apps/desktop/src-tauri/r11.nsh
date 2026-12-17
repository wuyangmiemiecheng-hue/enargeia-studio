; Loaded by the NSIS CLI before MUI pages. tauri-utils 2.8.2 lacks uninstall image keys.
!define MUI_UNICON "${TAURIDIR}\icons\icon.ico"
!define MUI_HEADERIMAGE_UNBITMAP "${TAURIDIR}\icons\header.bmp"
LangString EnargeiaWelcome 2052 "安装 Enargeia · 显境。$\r$\nLet words become visible.$\r$\n$\r$\n更新前请备份工程和资料库，保存工作并退出显境。升级会沿用现有的显境资料库。$\r$\n$\r$\n首次启动后，请检查 Blender、所选 Agent 的登录状态、MCP 和 FFmpeg。Blender 需另行安装。"
LangString EnargeiaWelcome 1033 "Install Enargeia.$\r$\nLet words become visible.$\r$\n$\r$\nBack up your projects and library. Save your work and quit Enargeia before updating. The upgrade keeps your Enargeia library.$\r$\n$\r$\nAt first launch check Blender, your chosen agent’s sign-in, MCP and FFmpeg. Install Blender separately."
!define MUI_WELCOMEPAGE_TEXT "$(EnargeiaWelcome)"
