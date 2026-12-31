# WebDeck

Run local websites and browse their Git history in one Windows window. Select a project, open **Timeline** and choose a commit to compare it with your work in progress.

**Windows x64** · **English / Čeština** · [Download Setup](https://github.com/Jirkas-prog/webdeck/releases/download/v1.7.0/WebDeck-Setup.exe) · [MSI, portable ZIP and checksums](https://github.com/Jirkas-prog/webdeck/releases/tag/v1.7.0) · [Jirka Hub](https://github.com/Jirkas-prog/Jirkas-prog/blob/main/store.md)

![WebDeck showing two sample projects and recent commits](docs/library.png)

## Appearance

Use **Ctrl+K** to find a project, start or pause it from its card and open recent commits below the library. Expand the window for more columns and direct zoom controls in the preview.

Open **Settings → Appearance**, choose **System** (default), **Light** or **Dark blue**, then select **Save**. System tracks Windows while WebDeck is open. The selection applies to the library, preview controls, timeline and dialogs. Website colors and captured images stay unchanged.

## Start here

1. Use 64-bit Windows with [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), [Node.js 24](https://nodejs.org/en/download) and, for the timeline, [Git for Windows](https://git-scm.com/download/win).
2. In Jirka Hub, select **Install** or **Update** on the WebDeck card. For a manual installation, run **WebDeck-Setup.exe**. The separate MSI installs the same app. For portable use, extract the ZIP and run **WebDeck.exe** beside its DLL.
3. Switch between Czech and English in **Settings**. Choose the Node and Git executables there if they are outside your system path.
4. Choose **Add project**. Select a trusted Vite project with its dependencies already installed or a folder of static HTML files.
5. Press **Start**. Open the bottom drawer to compare commits. Choose **Working tree** to return to today's files, including uncommitted changes.

**Pause** keeps memory and the port reserved. **Stop** releases them. Closing WebDeck stops the servers it started. No background service, automatic startup or desktop shortcut is needed.

## View the website

Press **F11** for a full-screen preview. Press **Esc** to return, or move the pointer to the top edge and click **×**. Open the **…** menu to check the zoom level, adjust it or reset to 100%.

The timeline starts with your working tree on the left. Move right to browse older commits.

## Compare two designs

1. Open a page and choose **Capture A** in the top bar.
2. Select another commit or edit the working tree. Return to the same part of the page and choose **Compare A/B**.
3. Drag the divider or choose **Side by side**. Choose **Use B as A** to keep comparing against the newer design.

WebDeck captures the visible page in memory. Stop the project to discard its reference image.

![Slider comparing the lagoon and night designs of the example website](docs/comparison.png)

## Find a revision

Use **Timeline** in the library to inspect a stopped project. Select **ⓘ** on a card to see which files changed. Star useful commits, then choose **Favorites** to find them again. Stars are local to WebDeck. Search accepts several words and ignores accents.

## Compare a merge

Open **Timeline**, choose **Merges** and select a result. **Before merge** opens its first parent. **Merged branch** opens the other side. **Back to merge** restores the combined result. You can also filter by local branch, remote-tracking branch, tag or first-parent history. Selecting a filter leaves the running website in place until you choose a card.

![WebDeck timeline paused on a sample merge](docs/timeline.png)

## How history works

WebDeck keeps your last working preview open while it prepares a revision. The new server must answer a request for the start page before it takes over. Use **Cancel switch** to stay where you are. Check the address bar after a successful change because the port can change.

In a partial clone, **Available on disk** lists locally complete snapshots. For an incomplete snapshot, **Get from Git** shows the source and object count. Only **Download and open** authorizes a request. Missing Git objects are retained in the local repository.

WebDeck reads the local Git history. It extracts the selected tree to a temporary session directory and starts a local preview using the project's installed packages. Switching revisions, stopping or closing removes that preview. Your current branch, index and working files stay in place. Old dependency sets, private environment files and external services are not reconstructed.

Only run code you trust. A Vite project can execute code with your account's permissions on this PC.

## Maintenance

Close WebDeck before updating. Run the newer MSI, or replace the extracted portable files as a set. Remove the installed edition in **Settings → Apps → Installed apps**. Your project folders and local preferences remain available. A local recovery database protects the project list, ports, favorites and settings. WebDeck waits for you to start a preview after a restart.

[User guide](docs/USER-GUIDE.md) · [Building and testing](docs/DEVELOPMENT.md)

## Verification and credits

The Windows builds are unsigned. Compare the output of `Get-FileHash .\WebDeck-Setup.exe -Algorithm SHA256` with [SHA256SUMS.txt](https://github.com/Jirkas-prog/webdeck/releases/download/v1.7.0/SHA256SUMS.txt) before running a manual download.

The screenshots show fictional sites. The [icon generator](build/icon.ps1) creates the original WebDeck icon. The project specifies no separate open-source license for its own code or artwork. Third-party components retain their licenses. Each distribution includes THIRD-PARTY.txt and COPYRIGHT-library.html.
