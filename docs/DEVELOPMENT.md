# Developing WebDeck

## Project library

The embedded library uses `src/ui/shelf.js` and `src/ui/shelf.css`. Keep project commands in the application controller and use the existing preview surface for site content. Run `./build/Test.ps1` and `./build/Test-Preview.ps1 -Sample -Language cs` with the isolated sample projects. The icon source is `build/app.svg`. Run `node build/render-icon.cjs` with `sharp` installed to regenerate the checked-in Windows assets and copy `build/app.png` to `store/webdeck/icon.png` when refreshing the catalog.

## Window and preview behavior

The shell gets its appearance from the saved preference or the Windows app theme. Keep theme tokens in the shell stylesheets and leave the site controller independent. The smoke tests in `tests/ui.js` check computed text contrast for sample content in addition to the theme selector.

WebView messages and Git results wake the native loop directly. The library needs no polling timer with all sites stopped. A running or paused server has a one-second exit check. During preparation and full screen, the interval drops to 80 ms. The exit button uses a separate timer only during animation.

## Local build

Use x64 Windows, PowerShell 7, a stable x64 Rust toolchain, the Windows SDK resource compiler, Microsoft Edge WebView2 Runtime, Git and Node.js 24. The GNU linker also requires MinGW and the Windows x64 .NET Framework resource converter. For packaging, put the WiX 4 CLI on PATH. Set `RC_EXE` to the SDK's rc.exe when it is outside PATH.

From the repository root run these commands in order.

```powershell
cargo fmt --check
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo test --locked --release
.\build\Test.ps1
.\build\Test-Preview.ps1 -Sample
.\build\Test-Preview.ps1 -Sample -Language cs
.\build\Test-Preview.ps1 -Partial
.\build\Package.ps1
.\build\Test-Content.ps1
```

The default target directory is tmp/target. Override CARGO_TARGET_DIR for toolchains requiring an ASCII build path. A GNU executable needs the x64 WebView2Loader.dll beside it. Both scripts copy the matching loader. Set RUST_COPYRIGHT to the toolchain's COPYRIGHT-library.html if the Rust documentation is installed separately.

## Ownership and cleanup

- Rust manages configuration, Git queries, native windows and the lifetime of preview processes. The library and the website run in separate WebView2 controls. Only the application UI accepts commands for the native host.
- The site has its own clipped child window. Position that window above the shell without taking focus and give the site controller local coordinates starting at (0, 0). Hide both during dialogs, pause and library navigation.
- A worker waits for its input until the parent has assigned it to a Windows Job Object. The server and helpers inherit that job. Stop targets that job alone. Pause holds handles to threads confirmed to be in the job.
- History is local to the selected Git path. A revision is streamed as a tar archive into a marked session folder. The worker refuses linked entries. For Vite, the session's parent directory links to installed dependencies. Cleanup detaches that link before removing session files.
- The timeline stores favorite commit IDs per project in the local configuration. File inspection uses a separate worker and NUL-delimited `git diff-tree` output scoped to the website folder. Rename detection, external diff drivers, text conversion and lazy fetching stay disabled. Discard replies for other projects, commits and parents.
- A user action captures the site control into an in-memory PNG stream. The native host checks the header and limits the encoded PNG file to 24 MiB before Base64 transport. The shell checks the capture token, project, attached revision and address before displaying it. The comparison holds one reference and a temporary second view. Only smoke builds support writing sample screenshots to disk.
- For a partial clone, a single local Git batch process reads tree entries and asks for blob metadata. Results are cached by object ID during each scan. If the optional scan times out or the Git client lacks support, the timeline remains usable without the local availability filter. Each selected revision is checked independently before extraction.
- Node serves static files or invokes Vite on IPv4 loopback. The optional generator adapter supports the payload-options and delivery-media predev scripts. Other build steps are the website's responsibility.
- The web project is a trusted input. Job isolation manages lifecycle, not privileges. Do not execute unreviewed repositories or commits.

## Preview controls

The shell owns the zoom menu in generated UI code from src/ui/display.js. Keep its percentage in sync with WebView2 zoom changes. The native window code in src/screen.rs restores the previous window placement after full screen. The overlay in src/exit_button.rs draws the exit button above the preview.

When testing, enter full screen from both a restored and a maximized window. Check that the pointer can reach the exit button from either top corner, move down to trigger the fade, then return mid-fade. Verify Esc, F11 and a click on the button each restore the window. Try zooming from the menu and keyboard before returning to 100%.

## Verification

Close any previous test build first. The installed edition can stay open because the smoke build uses a different window class. Test.ps1 creates two local sites, a temporary Git repository with both staged and unstaged changes, and an isolated user profile. The smoke build exercises the actual window and preview controls. It captures the sample library for documentation, checks port conflicts, history, navigation, pause, restart and shutdown, and compares Git state and file hashes. Review the generated sample library.png before updating docs/library.png.

The UI tests compare the frontmost visible child window's bounds with the expected viewport in physical pixels. An HTTP response, a navigation event and a successful WebView2 capture can all occur while the shell still covers the page. Before distribution, also open both sites in a visible release window. Maximize, use Home, toggle the timeline and phone view, then close a dialog. Check that the page stays visible and accepts input.

For an additional test of a trusted site already registered in WebDeck, run `.\build\Test-Preview.ps1 -ProjectName 'Sample'` with its unique name. This explicitly runs the current project and the preceding commit in a temporary profile with the user's normal PATH. Do not run it on unknown code. The scripts use the smoke feature for testing only. **Always package after smoke tests** to restore the normal build.

The sample test builds a disposable repository with four branches, an unmerged design, a clean merge, a resolved conflict and three tags. It opens both parents in the UI and verifies that the original branch, files and refs are intact. The optional `-Merge` argument to the named-site test accepts a full 40-character commit ID. It checks a selected two-parent merge, including recovery after a missing local object. The content test uses a normal packaged binary. It compares page text and CSS in all eight sample commits and checks a nested site, a change of build engine and missing entry points.

The sample also exercises accent-insensitive search, favorite persistence, changed paths for both parents, and comparison of two distinct previews at equal dimensions. Review the sample's library.png and comparison.png under its temporary WebDeck profile before copying them to docs/timeline.png and docs/comparison.png. The two-project smoke test checks that stopping one project discards its image and leaves the other server running. The partial-clone fixture checks that listing changes works for a root commit with missing blobs while the site is stopped.

To keep a local example for manual browsing, run `.\build\New-BranchLab.ps1` once. Add `examples\BranchLab` in the library. It is an independent Git repository with no configured remote. Regenerate it only in an unused directory. The supplied demo content is in Czech.

The partial-clone test uses a newly generated file-only remote under tmp. It verifies cancellation, a scoped download, preservation of the old address, availability refresh and unchanged refs and index. It checks that the unrelated blob stays missing. The named-site test never accepts a download. The normal preview requests the entry page over loopback before promoting a new server. Switching keeps at most one live and one pending server per project. A failed or cancelled candidate only drops its own job.

## Release

Update Cargo.toml, Cargo.lock, build/app.rc and the visible version in src/ui/app.js together. Regenerate build/app.ico with build/icon.ps1 only when the design changes. Keep the MSI UpgradeCode stable.

Package.ps1 builds a normal release, collects notices and creates the per-user MSI and portable ZIP. It decompiles the MSI, verifies the Start shortcut, compares the payload hashes and embeds the MSI in WebDeck-Setup.exe. Setup supports `--extract <unused-file.msi>` for verification and `--quiet` for unattended per-user installation. The script checks the extracted MSI against the original and writes dist/SHA256SUMS.txt. The packages contain no project library or user paths.

After verifying the public release downloads, update the version, URL and SHA-256 for WebDeck-Setup.exe in jirka-store.json. The Store uses this filename for verified downloads. Keep the app ID, the MSI UpgradeCode and the English and Czech fields stable across releases.

Before a public release, validate install, major upgrade and uninstall in a separate Windows profile. Verify the Start shortcut, saved settings, display scaling and lack of background processes. Keep temporary output, archives, local configuration and private websites out of Git.
