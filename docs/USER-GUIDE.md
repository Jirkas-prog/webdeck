# WebDeck user guide

## Find a project and review changes

Press **Ctrl+K** in the project library to focus the search field. Use the controls on a card to start, pause or stop its server. The recent commits panel has its own project selector. Open the timeline to browse revisions, with the newest commits on the left. To compare two views, capture A, switch revisions and capture B. Drag the divider to inspect the difference.

The preview toolbar shows the current zoom. In wide windows you can use the adjacent minus and plus buttons. In narrow windows open the zoom menu.

## Appearance

Open **Settings → Appearance**, choose **System** (default), **Light** or **Dark blue**, then select **Save**. System tracks Windows while WebDeck is open. The selection applies to the library, preview controls, timeline and dialogs. Website colors and captured images stay unchanged.

## Set up once

WebDeck runs on x64 Windows. It uses Microsoft Edge WebView2 to display both the project library and a local website.

| Component | When you need it | Download |
| --- | --- | --- |
| Edge WebView2 Runtime | To open WebDeck | [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) |
| Node.js | To run either kind of website. Version 24 is recommended. | [Node.js](https://nodejs.org/en/download) |
| Git for Windows | To browse commits | [Git](https://git-scm.com/download/win) |

In Jirka Store, find **WebDeck**, save **WebDeck-Setup.exe** and run it. Confirm installation for your Windows account. Setup opens your project library. You can reopen WebDeck from Start. The separate MSI installs the same application. To use the portable build, extract the ZIP first. Keep WebDeck.exe and WebView2Loader.dll together. Both editions use the same library for this Windows account.

The initial language is Czech. Open **Nastavení**, choose **English** under **Jazyk** and press **Uložit** to change it. WebDeck remembers your choice. In **Settings**, leave the tool paths blank to use system installations, or choose **node.exe** and **git.exe**. If a tool moves, update its path and try Start or Refresh again.

## Add a website

1. Select **Add project** and choose the folder that contains the website.
2. Enter a recognizable name. The library stores a reference to this folder.
3. Pick a preferred local port between 1024 and 65535. If another program is using that port, WebDeck picks a free one. Check the address bar for the actual port.
4. Choose the start path. Use `/` for the home page, `/?lang=cs` for a language setting or `/demo.html` for a specific file.
5. Save and press **Start**.

For a **Vite** site, use the directory with package.json and an installed local copy of Vite. Prepare its dependencies with the project's usual package manager. WebDeck uses the Vite development server directly. It does not install packages or run arbitrary npm start commands. For **static HTML**, select the directory containing index.html or specify a file in the start path. Projects that require another application server, a database or a separate API need their own setup.

Only add projects and revisions you trust. Build configuration and plug-ins can run code with your account's permissions. Avoid using a folder of private documents as a web root.

## Preview and compare

The folder button returns to the library while a server keeps running. Multiple projects can run at once. The top bar provides Back, Forward, Reload, Home, the local address, a phone-width preview, developer tools and a server log. Enter a path beginning with a slash and press Enter. The preview stays on the selected local server.

**Home** opens the configured start page, including its query string or section link. On an already loaded start page without a section link, **Home** scrolls to the top without reloading. Use **Reload** to request a fresh copy.

### Full screen and zoom

Press **F11** or click the full-screen button to hide the toolbars. To return to the window, press **Esc** or **F11**, or move the pointer to the top edge and click the round **×** at the center. The button stays visible as you move along the edge toward it. Move down into the page and it fades away.

Open **…** to see the current zoom level. Use **−** and **+** to adjust the preview from 25% to 500%. Click the percentage to reset it to 100%. The toolbar shows the percentage whenever the zoom differs from 100%.

| Action | Shortcut |
| --- | --- |
| Zoom in | Ctrl and + |
| Zoom out | Ctrl and − |
| Reset zoom | Ctrl and 0 |

### Browse the timeline

Open **Timeline** from the project library to browse a stopped project without starting its server. During a preview, expand **Timeline** at the bottom. The working tree is on the left, followed by commits from newest to oldest. Scroll horizontally or use the mouse wheel. Select a commit or use the older and newer arrows to run a version. Collapse the drawer for more space.

While a revision starts, your existing preview stays available. **Cancel switch** discards the pending server. **Stop** ends both. The new server is checked with a local request to your configured start path. If startup fails, the current server and address stay in place. On success the port may change. Always use the URL in the address bar. Forms, browser storage and sign-in state may differ across ports.

WebDeck tries to reopen the same page. When that address returns HTTP 404 or 410 after switching, the preview returns to the project's start page. If a site displays its own error page with HTTP 200, press **Home** manually.

**Working tree** returns to the files on disk, including edits that are not committed. Save meaningful steps in your usual Git tool and use Refresh to see the new entries. The timeline initially follows commits reachable from HEAD. It does not commit, stash, switch branches, restore files or publish anything.

### Find and inspect a commit

Search the current view by message, author, short hash, branch or tag name, or displayed date. Use several words in any order. The search ignores case and accents. For example, `pristav` matches `přístav`.

Click the **star** on a card to bookmark the commit. Choose **Favorites** in the filter list to see your selections across branches. WebDeck stores these per project in its local preferences. Changing the folder or removing the project clears its bookmarks. Stars create no Git refs and cannot preserve commits removed from Git.

Select **ⓘ** to inspect a card. You can copy the full hash and search the added, modified and deleted paths within the registered website folder. For a merge, choose a parent to change the comparison. A renamed file appears once as deleted and once as added. Narrow the search to see matches beyond the first 300. Only **Preview version** starts that revision from the dialog.

### Compare two views

1. Open the first version and scroll to the area you want to check. Choose **Capture A** in the top bar.
2. Open another commit, return to **Working tree**, or change the current page. Match the scroll position manually. Keep the same window size, phone mode and timeline position for a precise overlay.
3. Choose **Compare A/B**. Drag anywhere on the image to move the divider or focus it and use the arrow keys. **Side by side** shows both images in full and opens automatically for different image sizes.
4. Close the dialog to keep A, choose **Use B as A** for the next comparison, or select **Discard A**. The small × beside **Compare A/B** also clears the reference.

Each snapshot shows only the visible page at the moment of capture. WebDeck holds one reference in memory across the application. Capturing A in another project replaces it. Stopping its project or closing WebDeck clears it. Comparing images requires no additional preview server. If capture fails, wait for the page to finish loading or try a smaller window.

### Branches, tags and merges

Use the list next to the search field to choose what the cards show. Click a card to start its preview. The arrows follow the visible list, which can include parallel lines of development.

| Filter | Use it to |
| --- | --- |
| First parents | Follow the first parent at each merge along the current line. |
| Local branches | Explore a saved alternative without switching the checkout. |
| Remote-tracking branches | View the last locally known branch tips. WebDeck does not refresh them from a server. |
| All branches | Include commits outside the current branch and commits reachable only by tags. |
| Available on disk | In a partial clone, show revisions with local Git files. Installed packages and external services are checked separately. |
| Tags and milestones | Locate a named checkpoint. Enter all or part of its tag name in the search field. |
| Merges | Open a combined result and compare the two sides. |

On a merge card, **Before merge** opens the first parent. **Merged branch** opens the other parent's exact commit, even if the branch has since moved. Choose **Back to merge** to compare the combined result. Fast-forward updates and squashed changes have no separate merge node.

The history covers the entire repository. For a website in a subfolder, that folder must exist under the same name in the chosen revision.

### Retrieve a missing revision

Browsing history uses local Git data. For a partial clone, choose **Available on disk** to work offline. To inspect an incomplete revision, click its card and choose **Get from Git** when available.

1. Check the project, short commit ID, configured remote, host and missing object count. The transfer size is unknown.
2. Select **Cancel** to keep working offline, or **Download and open** to request the missing Git objects for the selected tree. This also starts the preview, so use only a trusted project.
3. If the server requires sign-in, authenticate in your normal Git tooling and retry. WebDeck uses the existing Git credentials without opening a sign-in prompt. Some servers do not allow individual object requests. Only HTTPS and local file remotes configured for a partial clone are supported.

Downloaded data stays in the local Git database after stopping the preview. Cancelling a transfer may leave already received objects. No other branch is checked out. A shared file may make more than one historical revision usable. Git LFS downloads, submodule setup and historical package installation are separate tasks.

WebDeck reads tracked files into a temporary directory for the selected revision. No extra Git repository is created. Current dependencies are reused. A lockfile warning means packages may have changed. Ignored files, Git submodules, links, Git LFS assets and old services can prevent an exact reconstruction. Use the log to check build errors. A preview is for comparison only.

## Finish a session

| Action | Result |
| --- | --- |
| Pause | Suspends the local server. Its memory and port stay reserved. |
| Resume | Restarts processing and loads the remembered address. Unsaved form state in the page can be lost. |
| Stop | Ends this project's server and removes its temporary files. |
| Stop all | Ends every server started by WebDeck. |
| Close the window | Ends WebDeck and all of its servers. |

Stop a project before using the three dots to edit its folder, name, port or path. **Remove from library** forgets the entry and leaves the original website in place.

## Update or remove

Close WebDeck, then install the newer MSI or replace all extracted portable files. To uninstall, use Windows **Settings → Apps → Installed apps**. For the portable edition, delete the extracted program folder. Keep your websites separate from the program folder.

Preferences live in `%LOCALAPPDATA%\WebDeck\projects.json`. This file contains local paths, the library and favorite commit IDs. It remains after uninstall. The same directory also stores WebView2 browsing data and temporary sessions. After an interrupted exit, reopen WebDeck to clean up old sessions.

WebDeck reads a valid `projects.json` first and keeps a recovery copy in `state.redb` beside it. Both files live outside the installation directory. The first load imports your existing library. Subsequent saves update the database. If the JSON is missing or invalid, WebDeck tries the saved copy, including projects on disconnected drives. Reconnect a drive before starting its site.

To back up the library, close WebDeck and copy both files together. Keep this backup private. Website sources, Git objects, snapshots and running processes are outside the database. Reopen previews explicitly after signing in.
