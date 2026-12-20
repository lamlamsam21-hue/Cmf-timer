# QuickHub (.wp2app) — CMF Watch Pro 2

針對 CMF Watch Pro 2（466×466 圓形螢幕 + 旋轉錶冠）設計的快速啟動小工具，整合**倒數計時器**與**迷你月曆**。

## 操作方式
- **主畫面（Launcher）：** 旋轉錶冠或直接點擊螢幕上半部（計時器）/ 下半部（月曆）快速切換。
- **快速計時器（Quick Timer）：** 轉動錶冠以 1 分鐘為單位增減時間，點擊中央開始/暫停，歸零時自動觸發震動與喇叭提示。
- **迷你月曆（Mini Calendar）：** 轉動錶冠前後切換月份，點選底部返回鍵回主選單。

## 免電腦雲端編譯與安裝步驟
1. 在 GitHub 建立新儲存庫（Repository），將本壓縮檔內的檔案直接上傳至根目錄。
2. 進入 GitHub 儲存庫的 **Actions** 分頁，執行 **Build WP2App** 工作流程，完成後即可下載 `quick_hub.wp2app`。
3. 在手機開啟 **App Loader / FMC Tools**，匯入 `quick_hub.wp2app` 並透過藍牙推送至 CMF Watch Pro 2。
