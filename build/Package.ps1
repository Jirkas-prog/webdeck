# Run from the repository root in PowerShell 7 on x64 Windows.
$ErrorActionPreference='Stop'
function Test-ExitCode {if($LASTEXITCODE){throw "Unexpected exit $LASTEXITCODE"}}
function Copy-VerifiedFile($source,$dest) {
    Copy-Item -LiteralPath $source -Destination $dest -Force
    if((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $dest).Hash){throw "Mismatch in $dest"}
}
$targetTriple=(((rustc -vV) -match '^host: ') -replace '^host: ','')[0]
if($targetTriple -notmatch '^x86_64-pc-windows-'){throw 'Use a native x64 Windows Rust toolchain'}
$meta=cargo metadata --format-version 1 --locked --filter-platform $targetTriple|ConvertFrom-Json -AsHashtable
Test-ExitCode
$version=($meta.packages|Where-Object name -eq 'web-deck').version
if(!(Select-String -Path src/ui/app.js -SimpleMatch -Pattern "WebDeck $version")){throw 'Update application version'}
$target=$meta.target_directory
$loader=Join-Path (Split-Path ($meta.packages|Where-Object name -eq 'webview2-com-sys').manifest_path) 'x64\WebView2Loader.dll'
$work=Join-Path $PWD ('tmp\pack-'+[guid]::NewGuid().ToString('N').Substring(0,8))
New-Item -ItemType Directory -Force $work,dist|Out-Null
cargo build --locked --release --no-default-features
Test-ExitCode
Copy-VerifiedFile "$target\release\WebDeck.exe" 'dist\WebDeck.exe'
Copy-VerifiedFile $loader 'dist\WebView2Loader.dll'
Copy-VerifiedFile 'docs\USER-GUIDE.md' 'dist\USER-GUIDE.md'
$notices=[Text.StringBuilder]::new()
[void]$notices.AppendLine('WebDeck | Windows x64 dependency notices')
[void]$notices.AppendLine('WebView2Loader.dll | Microsoft Corporation | Microsoft Edge WebView2 SDK')
[void]$notices.AppendLine('https://www.nuget.org/packages/Microsoft.Web.WebView2/')
foreach($p in $meta.packages | Sort-Object name,version) {
    if($p.name -eq 'web-deck'){continue}
    [void]$notices.AppendLine("----- $($p.name) $($p.version) | $($p.license) -----")
    [void]$notices.AppendLine("https://crates.io/crates/$($p.name)/$($p.version)")
    $base=Split-Path $p.manifest_path
    foreach($notice in Get-ChildItem -LiteralPath $base -File | Where-Object Name -Match '^(COPYING|license|notice)' | Sort-Object Name) {
        [void]$notices.AppendLine($notice.Name)
        [void]$notices.AppendLine([IO.File]::ReadAllText($notice.FullName))
    }
}
Set-Content -LiteralPath dist/THIRD-PARTY.txt -Value $notices.ToString() -Encoding utf8
$notice=if($env:RUST_COPYRIGHT){$env:RUST_COPYRIGHT}else{Join-Path (rustc --print sysroot) 'share/doc/rust/COPYRIGHT-library.html'}
Copy-VerifiedFile $notice 'dist\COPYRIGHT-library.html'
$files=[ordered]@{WebDeckExe='WebDeck.exe';Loader='WebView2Loader.dll';UserGuide='USER-GUIDE.md';ThirdParty='THIRD-PARTY.txt';RustNotices='COPYRIGHT-library.html'}
$msi="WebDeck-$version-x64.msi"
$zip="WebDeck-$version-windows-x64.zip"
wix build 'installer\WebDeck.wxs' -arch x64 -d "Version=$version" -intermediateFolder "$work\obj" -pdb "$work\WebDeck.wixpdb" -o "$work\$msi"
Test-ExitCode
wix msi decompile "$work\$msi" -o "$work\result.wxs" -x "$work\check"
Test-ExitCode
[xml]$xml=Get-Content "$work\result.wxs" -Raw
$links=$xml.SelectNodes("//*[local-name()='Shortcut']")
if($xml.Wix.Package.Version -ne $version -or $links.Count -ne 1 -or $links[0].Directory -ne 'ProgramMenuFolder' -or $links[0].Target -ne '[#WebDeckExe]'){throw 'Invalid installer metadata'}
foreach($pair in $files.GetEnumerator()){
    if((Get-FileHash -LiteralPath "$work\check\File\$($pair.Key)").Hash -ne (Get-FileHash -LiteralPath "dist\$($pair.Value)").Hash){throw "MSI payload mismatch $($pair.Key)"}
}
$payload=$files.Values|ForEach-Object {"dist\$_"}
Compress-Archive -LiteralPath $payload -DestinationPath "$work\$zip"
$archive=[IO.Compression.ZipFile]::OpenRead("$work\$zip")
try{
    if($archive.Entries.Count -ne $files.Count){throw 'ZIP file count'}
    foreach($name in $files.Values){
        $stream=$archive.GetEntry($name).Open()
        try {
            if((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath "dist\$name").Hash){throw "ZIP payload mismatch $name"}
        }finally{$stream.Dispose()}
    }
}finally{$archive.Dispose()}
Copy-VerifiedFile "$work\$zip" "dist\$zip"
Copy-VerifiedFile "$work\$msi" "dist\$msi"
# The Windows Store client recognizes the -Setup.exe suffix. Embed exactly the
# same MSI offered for manual installation and check it before distribution.
$setup='WebDeck-Setup.exe'
$rc=if ($env:RC_EXE) {$env:RC_EXE} else {(Get-Command rc.exe).Source}
$out=Join-Path $target (Split-Path -Leaf $work)
New-Item -ItemType Directory -Force $out|Out-Null
Push-Location build
try {
    & $rc /nologo /dWEBDECK_SETUP /fo "$out\setup.res" app.rc
    Test-ExitCode
} finally { Pop-Location }
$obj="$out\setup.res"
if($targetTriple.EndsWith('-gnu')){
    $obj="$out\setup.obj"
    & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\cvtres.exe" /nologo /machine:x64 "/out:$obj" "$out\setup.res"
    Test-ExitCode
}
$sysrootFlags=@($env:RUSTFLAGS -split ' ' | Where-Object {$_ -like '--sysroot=*'})
$prevMsi=$env:WEBDECK_MSI
try {
    $env:WEBDECK_MSI=(Get-Item -LiteralPath "dist\$msi").FullName
    & rustc @sysrootFlags --edition 2021 --target $targetTriple --remap-path-prefix "$PWD=/source" --remap-path-prefix "$env:USERPROFILE=/user" -C "link-arg=$obj" -C strip=symbols -O build/setup.rs -o "$out\$setup"
    Test-ExitCode
} finally { $env:WEBDECK_MSI=$prevMsi }
$extracted="$work\embedded.msi"
$proc=Start-Process -FilePath "$out\$setup" -ArgumentList ('--extract "'+$extracted+'"') -Wait -WindowStyle Hidden -PassThru
if($proc.ExitCode -ne 0 -or (Get-FileHash $extracted).Hash -ne (Get-FileHash "dist\$msi").Hash){throw 'Embedded MSI mismatch'}
Copy-VerifiedFile "$out\$setup" "dist\$setup"
@($files.Values)+@($msi,$zip,$setup)|ForEach-Object {"$((Get-FileHash -LiteralPath "dist\$_").Hash)  $_"}|Set-Content 'dist\SHA256SUMS.txt' -Encoding ascii
Get-Content dist\SHA256SUMS.txt
