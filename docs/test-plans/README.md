# Test plan: UI/UX

Manual checks of the app, for what the automated tests in
[CI](../tech/ci-cd.md#ci) cannot prove. What the app should do is in the
[features](../product/README.md#features) and
[screens](../ui-ux/README.md#screens).

Run the smoke subset first, then the rest. Tick the Pass box per case in a
copy, or write the run to `results-<date>.md` in this folder, with the version,
OS and date. Last full run: [2026-12-30](results-2026-12-30.md).
Last partial run: [2026-12-31](results-2026-12-31.md).

## Setup

Build with `cargo build --release` and start the app from `target/release/`.
If you have a usual suspects list, copy it aside first and restore it
afterwards. It is `%APPDATA%\disk-usage\suspects.txt` on Windows and
`~/Library/Application Support/disk-usage/suspects.txt` on macOS. On Windows
you can instead start the app from a PowerShell window where `$env:APPDATA` is
set to an empty scratch folder; your own list is then not used.

Create the test folder (called `T` below) on Windows, in PowerShell 7:

```powershell
$T = "$env:TEMP\du-test"
New-Item -ItemType Directory $T, $T\big, $T\small, $T\empty, $T\long, $T\denied
fsutil file createnew $T\big\a.bin 10485760
fsutil file createnew $T\big\b.bin 5242880
fsutil file createnew $T\small\c.txt 1024
fsutil file createnew "$T\long\$('x' * 150).txt" 0
fsutil file createnew $T\denied\d.bin 1048576
New-Item -ItemType Junction $T\link -Target $T\big
icacls $T\denied /deny "${env:USERNAME}:(RD)"
$T
```

On macOS:

```sh
T="$TMPDIR/du-test"
mkdir -p "$T/big" "$T/small" "$T/empty" "$T/long" "$T/denied"
mkfile 10m "$T/big/a.bin"; mkfile 5m "$T/big/b.bin"; mkfile 1k "$T/small/c.txt"
touch "$T/long/$(printf 'x%.0s' {1..150}).txt"
mkfile 1m "$T/denied/d.bin"
ln -s "$T/big" "$T/link"; chmod 000 "$T/denied"
echo "$T"
```

Clean up afterwards: `icacls $T\denied /remove:d $env:USERNAME`, then delete
`T` (macOS: `chmod 755 "$T/denied"`, then delete `T`).

## macOS differences

- "Ctrl-click" means Cmd-click. "Open in Explorer" reads "Reveal in Finder".
- Drives are `/` and the folders in `/Volumes`, not drive letters.
- Sizes are space allocated on disk, so they can differ from Windows
  ([ADR-0005](../tech/decisions/adr-0005-size-accounting.md)).
- A symlink to a folder is listed as a file and still counted as a link not
  followed. A Windows junction is not listed.
- Privacy protection can deny some folders until access is granted.
- The macOS app has not been checked by hand yet.

## Smoke (about 5 minutes)

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| SM-01 | Start the app. | Window "Disk Usage" with toolbar, "Usual suspects" panel and the hint "Pick a drive or folder, then press Scan." The path is the system drive. | [ ] |
| SM-02 | Type the path of `T` in the path field, click "Scan". | Tree with the root expanded; rows sorted by size, largest first. Disk line, usage bar and status bar appear. | [ ] |
| SM-03 | Click the triangle of `big`, click it again. | It opens to `a.bin` (66.7%) and `b.bin` (33.3%), then closes. | [ ] |
| SM-04 | Click `big`, Ctrl-click `small`. | Both rows highlighted; status bar shows "2 selected: 15.0 MB · 100.0% of scan · N% of disk". | [ ] |
| SM-05 | Right-click the name `small`, choose "Copy full path", paste in a text editor. | The full path of `small`, no quotes, no trailing separator. | [ ] |
| SM-06 | Right-click `big`, "Open in Explorer". | Explorer opens with `big` selected, not entered. | [ ] |
| SM-07 | Right-click `big`, "Add to usual suspects", then click "Scan all". | `big` is in the panel with its size, 15.0 MB; tree root "Usual suspects" holds a row `big`, followed by its muted folder path; its tooltip gives the full path. The path field is empty and says "Showing usual suspects. Type a path to scan it instead." | [ ] |
| SM-08 | In the menu (three lines, top right) choose "Light", then "Dark", then "About"; press Esc. | The theme changes at once, the title bar too, and the menu closes each time; About opens and closes. | [ ] |

## Choose a drive or folder

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| CH-01 | Open "Drives", pick another drive. | The path field shows its root; no scan starts. | [ ] |
| CH-02 | Clear the path field, then type a relative path such as `abc`. | The empty field says "Type a path to scan."; "Scan" is disabled both times. | [ ] |
| CH-03 | With `T` as target, click "Choose folder…". | Window "Choose folder", in the style of About, shows `T`, its subfolders in path order, no files and no `link`. A folder without subfolders says "No subfolders here." | [ ] |
| CH-04 | Click a subfolder, then "Up" repeatedly. | The path follows; "Up" is disabled at the drive root. | [ ] |
| CH-05 | Open a folder and click "Choose this folder". | The picker closes, the path field shows the folder, no scan starts. | [ ] |
| CH-06 | Open the picker, navigate, close it: with "Close", with Esc and by clicking outside. | The target is unchanged each time. | [ ] |
| CH-07 | In the picker, open `denied`. | "Access is denied. (os error 5)" with "Details"; "Up" still works. | [ ] |
| CH-08 | With the picker open, click where "Scan" is. | The picker closes; no scan starts. | [ ] |
| CH-09 | Plug in a drive while the app runs, then open "Drives" with a typed path in the field. | The new drive is listed, at once or a moment later; the typed path stays. | [ ] |
| CH-10 | Unplug that drive, then open "Drives" again. | The drive is gone from the list, at once or a moment later. | [ ] |
| CH-11 | With a network drive that is disconnected or very slow: start the app, open "Drives", then open that drive in the picker. | The window reacts all the time. The other drives are listed. The picker says "Reading…" until the folder or an error shows; "Up", "Close" and Esc work meanwhile. | [ ] |

## Scan and cancel

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| SC-01 | Scan a whole system drive. | Spinner with "Scanning: N folders, N files, size" and, once there are any, "N items couldn't be opened" keeps updating; the window stays responsive. | [ ] |
| SC-02 | During that scan, try "Drives", the path field, "Choose folder…", "Scan" and "Scan all". | All are disabled; "Cancel" is shown. | [ ] |
| SC-03 | Click "Cancel". | "Scan cancelled" at once, no partial tree, no status bar; controls are enabled. | [ ] |
| SC-04 | Cancel a scan, then immediately scan `T`. | The result of `T` only. | [ ] |
| SC-05 | Scan `T`, then scan another folder. | The old tree and selection are cleared as the new scan starts. | [ ] |
| SC-06 | Scan `T` and read the status bar. | "Scanned: 15.0 MB in 4 files", a time, "1 item couldn't be opened · 1 link skipped", no "other errors" (macOS: 5 files). | [ ] |
| SC-07 | Set the path to `T`, click "Scan all" with a whole drive or another large folder listed, then "Cancel". | "Scan cancelled"; the path of `T` is back in the path field. | [ ] |
| SC-08 | Scan a whole system drive, then scan `T`. Scan the drive again and close the app. | The second scan starts without a pause; the window closes at once. | [ ] |
| SC-09 | Scan a folder with many items, scroll to the end, then scan another large folder. | The new tree starts at its top. | [ ] |

## Tree browse and expand

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| TR-01 | Check the columns after scanning `T`. | "Name", "Size", "% of parent", "Files"; sizes and file counts right-aligned; files have no file count. | [ ] |
| TR-02 | Compare `big` and `small`. | `big` has a full bar and "100.0%"; `small` has an empty bar and "<0.1%". | [ ] |
| TR-03 | Look at `empty`. | Folder icon, 0 B, 0.0%, 0 files, no triangle. | [ ] |
| TR-04 | Scan a large folder, open several levels and scroll. | Column titles stay in place; rows are striped and highlight under the pointer. | [ ] |
| TR-05 | Click a row, press Down and Up. | The selection moves one row and stays scrolled into view. | [ ] |
| TR-06 | On a closed folder press Right twice, then Left three times. | Opens, steps to first child, steps back to the folder, closes it, goes to its parent. | [ ] |
| TR-07 | Click in the path field, press arrow keys. | The cursor moves in the text; the tree selection does not move. | [ ] |

## Selection

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| SE-01 | Click a row, then another, away from the name. | The whole row is selected; only one at a time. | [ ] |
| SE-02 | Click a row, Shift-click one further down, then one above the first. | The range runs from the first clicked row each time. | [ ] |
| SE-03 | Ctrl-click two rows, then Ctrl-click one of them again. | Rows are added, then that one is removed. | [ ] |
| SE-04 | Select a row, press Shift-Down twice, Shift-Up once. | The range grows, then shrinks. | [ ] |
| SE-05 | Open `big`, select `big` and `a.bin`. | "2 selected: 15.0 MB" and shares: the file is not counted twice. | [ ] |
| SE-06 | With `a.bin` and `small` selected, close `big`. | `a.bin` is deselected; the status bar says "Shift-click or Ctrl-click to select several rows." (macOS: "Cmd-click"). | [ ] |
| SE-07 | Select `small` and `empty`. | "2 selected: 1.0 KB · <0.1% of scan · <0.1% of disk". | [ ] |
| SE-08 | Ctrl-click a row very fast, then Shift-click another very fast. | The row is added, then a range is selected, as with slow clicks. | [ ] |
| SE-09 | Open a folder with many thousands of items, click the first, Shift-click the last, then scroll. | The status bar shows the total; scrolling stays smooth. | [ ] |

## Context menu

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| CM-01 | Right-click a file name, press Esc, then right-click a folder row beside its name, on the bar and on "Files". | Esc closes the menu. Menu: "Open in Explorer", "Copy full path", "Add to usual suspects", in the same style as the toolbar menu. | [ ] |
| CM-02 | Select two rows, right-click a third. | Only the third is selected. | [ ] |
| CM-03 | Select two rows, right-click one of them, "Add to usual suspects". | The selection stays; both appear in the panel. | [ ] |
| CM-04 | With two rows selected, right-click one, "Copy full path". | Only the right-clicked row's path is copied. | [ ] |
| CM-05 | "Open in Explorer" on `a.bin`, and on a name with spaces. | Explorer selects the item; the file is not opened or run. | [ ] |

## Usual suspects

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| US-01 | Start with no saved list. | "Press + to add a folder."; "Scan all" and the copy icon disabled; no error. | [ ] |
| US-02 | Add `big`, then add it again. | Listed once, as name and size over parent path, with "Already in the list." at the bottom for a few seconds; the tooltip gives the full path beside the panel, covering no entry. | [ ] |
| US-03 | Add `small`, restart the app. | Both entries are still listed. | [ ] |
| US-04 | Hover over the copy icon, click it, paste. | Tooltip "Copy list"; a check mark with tooltip "Copied" for 2 seconds. Full paths, one per line, no quotes. | [ ] |
| US-05 | Add `big\a.bin`, click "Scan all". | No disk line or bar; the line reads "Usual suspects: 3 listed · 1 inside another, counted once". | [ ] |
| US-06 | In that tree, check the root row and the others. | The root "Usual suspects" has no context menu anywhere on its row; other rows expand, select and reveal as usual, with no "% of disk". | [ ] |
| US-07 | Add a new temporary folder, delete it in Explorer, click "Scan all". | Its row in the tree is muted, with "not found" in "Size", a grey folder icon and no bar, percent or file count; in the panel it is last, with "not found"; the line ends "1 not found"; the status bar has no "other error"; the rest are scanned. | [ ] |
| US-08 | Add `denied` from a scan of `T`, click "Scan all". | Its row says "(access denied)", muted; the panel shows "–". | [ ] |
| US-09 | Right-click a panel entry, "Remove". | It leaves the list and stays removed after a restart; the item on disk is untouched. | [ ] |
| US-10 | Drag the panel's edge. | It resizes within limits; at the smallest width the heading and its buttons still fit; long names end in an ellipsis and never touch the size; long paths are cut in the middle, with their last folder visible. | [ ] |
| US-11 | Close the app, add the line `abc` to `suspects.txt`, start the app. | "Couldn't read the usual suspects list." in the panel; "Details" gives the file and "Error: a line is not an absolute path"; the file is not overwritten. Remove the line afterwards. | [ ] |
| US-12 | With `big` and `small` listed, restart, then scan `T`. | "–" before the scan, then sizes with `big` first. `suspects.txt` keeps its order. | [ ] |
| US-13 | List `big\a.bin`, scan `T`, click it in the panel. | `big` opens; `a.bin` is selected and in view. | [ ] |
| US-14 | Scan a folder without `big`, click `big` in the panel. | "Not in the current tree. Press Scan all to see it." at the bottom of the panel for a few seconds; the tree does not change, and `big` keeps its size. | [ ] |
| US-15 | Hover over "+", click it, open a folder, "Choose this folder". | Tooltip "Add a folder"; the folder is listed; the target in the path field is unchanged. | [ ] |
| US-16 | Hover over an entry, then over its "×", click it. | "×" shows on hover with tooltip "Remove from list"; the entry goes, the item on disk stays. | [ ] |
| US-17 | Press Tab until an entry has a ring, press Enter; Tab once more, press Enter. | The first selects it in the tree, the second removes it from the list. | [ ] |
| US-18 | After "Scan all", type the path of `T` and click "Scan"; click "Scan all" again, then "Choose folder…". | `T` is scanned and stays in the path field; then the field is empty again and the picker opens at `T`. | [ ] |
| US-19 | Look at "Scan all" in both themes: idle, under the pointer, and while a drive is scanned. | Outlined in the accent colour, weaker than "Scan"; stronger tint under the pointer; plain and faded while scanning. | [ ] |
| US-20 | Click an entry of the panel while a drive is scanned. | "Wait until the scan ends." at the bottom of the panel for a few seconds; the scan goes on. | [ ] |
| US-21 | Windows: in PowerShell run `$env:APPDATA = ''` and start the app from that window. | "There is no config folder for the list." with "Details"; scanning a folder works. | [ ] |

## Usage bar and unseen space

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| UB-01 | Scan `T` and compare the line with the drive's properties. | "Disk Usage: U GB (P%) out of T GB total. F GB free (Q%)", free part green; U + F = T, P + Q = 100 (a share above zero but under 0.1% reads "<0.1%"); bar filled to P. | [ ] |
| UB-02 | Scan a whole drive that has unreadable system data. | "· N GB couldn't be scanned" if at least 1 GB and 1% of used; its tooltip starts "Used space minus the scan's total." and lists possible causes. | [ ] |
| UB-03 | Scan a folder, not a whole drive. | No unseen-space note. | [ ] |

## Themes, About and window

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| TA-01 | With a tree shown, choose "Light" and "Dark" in the menu. | All panels and the title bar change; text, bars, selection and muted rows stay readable. | [ ] |
| TA-02 | Choose "System" and change the OS theme. | The app and its title bar follow. | [ ] |
| TA-03 | Choose a theme, restart. | "System" is selected again. | [ ] |
| TA-04 | Open "About". | Icon, name, version, "Shows which folders and files take up disk space.", the read-only statement; "Author", "License", "Built with", "AI" with the model names, "Themes"; the repository link, the disclaimer and "Close". | [ ] |
| TA-05 | Hover over the copy icon beside the link, click it, paste. | Tooltip "Copy link"; the icon turns into a check mark with tooltip "Copied"; the repository address is pasted; no browser opens. | [ ] |
| TA-07 | Hover over the repository link in About, then click it. | Tooltip "Open in your browser: " and the address; the default browser opens the repository page. | [ ] |
| TA-10 | Hover over "One Dark" and "Nord Snow Storm" in About, then click them. | Tooltip "Open in your browser: " and the address; the browser opens the site of that theme. | [ ] |
| TA-11 | Hover over "MIT" in About, click it, select some text, press Esc twice. | Tooltip "Show the license"; the full license text shows; the first Esc returns to About, the second closes it. "Back" also returns. | [ ] |
| TA-08 | Hover over the menu button, then open the menu. | Tooltip "Menu"; the menu is aligned to the button, inside the window; the current theme has a check mark. | [ ] |
| TA-12 | Open the menu, press Tab until "Dark" has a ring, press Enter. Open it again, press Esc; open it again, click elsewhere. | The theme changes and the menu closes; it closes both other times without a change. | [ ] |
| TA-09 | Hover over "?" beside "Usual suspects", then click it, then click elsewhere. | The explanation shows on hover, stays after the click and closes on the outside click. | [ ] |
| TA-06 | Close About with "Close", with Esc and by clicking outside. | All three close it. Arrow keys do not move the tree while it is open. | [ ] |
| WI-01 | Shrink the window as far as it goes. | It stops at 880 x 420; toolbar, columns and status bar do not overlap. | [ ] |
| WI-02 | Maximise. | The path field and the "Name" column widen; the other columns stay together at the right, with no large gap before "Files". | [ ] |
| WI-03 | Resize and move the window, restart. | It opens at the default 1000 x 700. | [ ] |
| WI-04 | On Windows, look at the title bar, the taskbar, About and the `.exe` in Explorer. | All show the folder icon, with a white and green capsule on it. | [ ] |

## Long names, access-denied, links and errors

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| ED-01 | Open `long` at the minimum window width. | The name ends in an ellipsis and does not cross into "Size". | [ ] |
| ED-11 | Scan a folder with a long path at the minimum window width. | The root row cuts its path in the middle and keeps the last folder; its tooltip gives the full path. | [ ] |
| ED-02 | "Copy full path" on the long name. | The complete path. | [ ] |
| ED-03 | Look at `denied` after scanning `T`. | Muted, "(access denied)", 0 B; the rest is scanned. No elevation prompt. | [ ] |
| ED-04 | Scan `denied` itself. | "Cannot scan: ..." with "Details" in the middle of the window. | [ ] |
| ED-05 | Scan a path that does not exist. | "Cannot scan: ..."; the app stays usable. | [ ] |
| ED-09 | Click "Details" there, then the copy icon, paste; then press Esc and scan `T`. | Tooltip "Copy details". "Disk Usage" with the version, "System:", "Scanned:" with the path and "Error:" with the exact error, in the window and in the pasted text; the icon turns into a check mark; the new scan clears the error. | [ ] |
| ED-10 | Scan the path of a file, `T\small\c.txt`. | "Cannot scan: The directory name is invalid. (os error 267)" (other wording on macOS). | [ ] |
| ED-06 | Look for `link` in the tree of `T`. | Not listed on Windows; its target is counted once, under `big`. | [ ] |
| ED-07 | Scan `T\link` itself. | The link is followed and `a.bin` and `b.bin` are shown. | [ ] |
| ED-08 | Scan `T`, delete a temporary file in it, then "Open in Explorer" on its row. | No crash; the tree is unchanged. | [ ] |

## Read-only check

Make sure `T` is set up and nothing else is changing it. Take the snapshot
before starting the app and again after all cases above that use `T`, except
those where you change `T` yourself (US-07, ED-08); or repeat smoke on a
fresh `T`.

```powershell
Get-ChildItem $T -Recurse -Force -ErrorAction SilentlyContinue |
  Select-Object FullName, Length, Attributes, CreationTimeUtc, LastWriteTimeUtc |
  Export-Csv "$env:TEMP\du-before.csv"
```

On macOS:
`find "$T" -exec stat -f '%N %z %p %m %c' {} + 2>/dev/null > /tmp/du-before.txt`

| ID | Steps | Expected result | Pass |
| --- | --- | --- | --- |
| RO-01 | Take the snapshot again as `du-after` and compare the two files. | No difference. | [ ] |
| RO-02 | Note the time of `suspects.txt`; scan, browse, copy, reveal, click entries of the panel and "Scan all" without adding or removing. | The file's time is unchanged. | [ ] |
| RO-03 | Check the config folder and the app's folder. | Only `disk-usage/suspects.txt` was written; no settings, log or cache files. | [ ] |
| RO-04 | Go through every button and menu. | Nothing offers to delete, move, rename or change an item. | [ ] |
