# Languages

All text is in `ui/app/strings`, one file for each language. English (`en.ts`) decides what there is to translate: a missing text is a type error. The menu bar and the notifications get their words from the same files. Texts that name macOS, its keys or its places have a second version for Windows in `windows.ts`.

Every language but English and Korean was translated by Claude and has not been read by a native speaker yet. Corrections are very welcome, however small.

## Add a language

1. Copy `en.ts`, for example to `pl.ts`, and translate it.
2. Do the same in `windows.ts`, with the words Windows uses.
3. Add it to `strings` and `languageNames` in `index.ts`. The name is in the language itself.
4. Add its code to `CFBundleLocalizations` in `src-tauri/Info.plist`. Without that macOS doesn't tell the app that someone prefers it. For the Windows installer add its name to `languages` in `src-tauri/tauri.windows.conf.json`.
5. Run `npm test`, then `npm run dev`, and look at every screen, also in a small window.

## How it should read

- Someone who opens the app for the first time understands every label without an explanation. If a literal translation needs one, use other words.
- Use the words macOS uses in that language, such as the names of System Settings and Accessibility.
- Keep these short: the two tabs at the top, the button next to them, the news next to the button for the settings, and the names of places such as "Left half", which have about 78 px.
- Numbers come with the right form of the word, also for one.

## Words

| English       | Deutsch          | Español            | Français                | Italiano        | 日本語         | 한국어     | 简体中文 | 繁體中文 |
| ------------- | ---------------- | ------------------ | ----------------------- | --------------- | -------------- | ---------- | -------- | -------- |
| Workspace     | Arbeitsbereich   | Espacio de trabajo | Espace de travail       | Area di lavoro  | ワークスペース | 작업 공간  | 工作区   | 工作區   |
| Default       | Standard         | Predeterminado     | Par défaut              | Predefinita     | 基本           | 기본       | 默认     | 預設     |
| Save position | Position sichern | Guardar posición   | Enregistrer la position | Salva posizione | 位置を保存     | 위치 저장  | 保存位置 | 儲存位置 |
| Restore       | Wiederherstellen | Restaurar          | Restaurer               | Ripristina      | 復元           | 복원       | 恢复     | 恢復     |
| Undo          | Widerrufen       | Deshacer           | Annuler                 | Annulla         | 取り消す       | 실행 취소  | 撤销     | 還原     |
| Display       | Display          | Pantalla           | Écran                   | Monitor         | ディスプレイ   | 디스플레이 | 显示器   | 顯示器   |
| Window        | Fenster          | Ventana            | Fenêtre                 | Finestra        | ウインドウ     | 창         | 窗口     | 視窗     |
| Connected     | Verbunden        | Conectado          | Connecté                | Collegata       | 接続中         | 연결됨     | 已连接   | 已連接   |
| Sound output  | Tonausgabe       | Salida de sonido   | Sortie audio            | Uscita audio    | サウンド出力   | 소리 출력  | 声音输出 | 聲音輸出 |
| Mute          | Stummschalten    | Silenciar          | Couper le son           | Disattiva audio | 消音           | 음소거     | 静音     | 靜音     |
| Wallpaper     | Hintergrundbild  | Fondo de pantalla  | Fond d’écran            | Sfondo          | 壁紙           | 배경화면   | 墙纸     | 背景圖片 |
