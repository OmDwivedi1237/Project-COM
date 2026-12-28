# Section 1 results

Only the owner can do these. A chat never fills in a result. Safe to publish: no names, tokens, logins, addresses or paths with your name.

The installer is made with `npm run tauri build`, and lies in `target/release/bundle/nsis/`. How each part should behave is in the [Section 1 plan](../plans/01-canvas-connection.plan.md).

## 01a: The app on this PC

In this order.

**1. Run the `-setup.exe`.** Note what Windows says.
Expected: at most "Windows protected your PC" (More info, then Run anyway). No question about administrator rights.
- Result:

**2. Close the window, open it from the tray, close it, open it by the start menu, then [Quit] in the tray.**
Expected: it is still one app, with one icon in the tray. After [Quit] the icon is gone.
- Result:

**3. Start it again, sign out of Windows and in again.** Then in Settings, under "This PC", turn "Start with Windows" off, and sign out and in once more. Then turn it on again.
Expected: the tray icon is there after signing in, and no window. With the switch off, neither.
- Result:

**4. Let the PC sleep for 10 minutes.** Then look at the newest file in `logs`, in the folder that Settings names under "This PC".
Expected: one line "woke up".
- Result:

**5. Build version 0.1.1 (the number in the root `Cargo.toml`) and install it over the first one.** If the installer asks, choose "Do not uninstall". (The other choice shows a box "Delete the application data". It empties only what the window keeps for itself, never the folder that Settings names. An update needs neither.)
Expected: the data is still there. After the app was opened once, it starts with Windows again.
- Result:

**6. Tailscale from Section 0, "Phone access" on, then `tailscale serve --bg 8787` on the PC.** Open the address on the phone, and press Allow on the PC.
Expected: the phone shows the app, without the buttons that only work on the PC.
- Result:

**7. From a second device on the same wifi, open `http://<PC address>:8787`.**
Expected: it does not open.
- Result:

**8. After 4 days without a restart, look at Settings, "Backups".**
Expected: the app is still running, and there is a backup for each day.
- Result:

### Also, because no test can do it

**9. Drag the window by its own title bar to an edge of the screen with the mouse.**
Expected: it snaps there, as other windows do.
- Result:

**10. In Edge, open "your devices at Tailscale" from Settings, "Phone".**
Expected: the page opens. Family Safety may block login.tailscale.com. Then allow that site there, or use another browser.
- Result:

**11. In the installed app, before it holds anything that you need: [Back up now], change one setting, then restore that backup.**
Expected: the app restarts by itself, its window opens, and the setting is as it was.
- Result:

**12. After that, "Delete everything", once without the backups.**
Expected: the app restarts by itself and is empty, and the backup from step 11 can still be restored.
- Result:
