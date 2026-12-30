# Tests on disposable local projects, never on a registered website.
$ErrorActionPreference='Stop'
function Test-ExitCode {if($LASTEXITCODE){throw "Unexpected exit $LASTEXITCODE"}}
$target=(cargo metadata --format-version 1 --no-deps --locked |ConvertFrom-Json).target_directory
if(Get-Process -Name WebDeck -ErrorAction SilentlyContinue|Where-Object Path -eq "$target\release\WebDeck.exe"){throw 'Close the test build before testing.'}
$qa=Join-Path $PWD ('tmp\qa-'+[guid]::NewGuid().ToString('N').Substring(0,8))
New-Item -ItemType Directory -Force "$qa\WebDeck","$qa\One","$qa\Two","$qa\Two-extra"|Out-Null
'<h1>Sample</h1>'|Set-Content "$qa\Two-extra\index.html" -Encoding utf8
$git=(Get-Command git.exe).Source
$node=(Get-Command node.exe).Source
function Invoke-TestCommit($message){
    git -C "$qa\One" add index.html;Test-ExitCode
    git -C "$qa\One" -c user.name=Tester -c user.email=qa@example.invalid commit -q -m $message;Test-ExitCode
}
git -C "$qa\One" init -q -b main;Test-ExitCode
'<h1>Older</h1>'|Set-Content "$qa\One\index.html" -Encoding utf8
Invoke-TestCommit "First homepage"
$old=git -C "$qa\One" rev-parse HEAD
'<h1>Newer</h1>'|Set-Content "$qa\One\index.html" -Encoding utf8
Invoke-TestCommit "Latest homepage"
'<h1>Work in progress</h1>'|Set-Content "$qa\One\index.html" -Encoding utf8
git -C "$qa\One" add index.html
'<h1>Pending change</h1>'|Set-Content "$qa\One\index.html" -Encoding utf8
'<h1>Draft only</h1>'|Set-Content "$qa\One\draft.html" -Encoding utf8
@'
<!doctype html><style>body{height:400vh}</style><h1>Separate project</h1>
<script>
// Only report success after scrolling back up in the same document.
window.addEventListener('load',()=>{
    scrollTo(0,600)
    if(scrollY>0) addEventListener('scroll',()=>{
        if(scrollY===0) location.hash='returned-to-top'
    })
})
</script>
'@|Set-Content "$qa\Two\index.html" -Encoding utf8
$before=(git -C "$qa\One" status --porcelain=v1) -join '|'
$beforeIndex=git -C "$qa\One" ls-files -s
$beforeFile=(Get-FileHash "$qa\One\index.html").Hash
@{node=$node;git=$git;lang='cs';projects=@(
 @{id=1;name='Greenfield';root="$qa\One";path='/';port=18483}
 @{id=2;name='Northline';root="$qa\Two";path='/?lang=cs';port=18483}
)}|ConvertTo-Json -Depth 5 |Set-Content "$qa\WebDeck\projects.json" -Encoding utf8
cargo build --release --locked --features smoke;Test-ExitCode
$exe=Join-Path $target 'release\WebDeck.exe'
$cargoRoot=if($env:CARGO_HOME){$env:CARGO_HOME}else{Join-Path $HOME '.cargo'}
$loader=Get-ChildItem "$cargoRoot\registry\src\*\webview2-com-sys-0.34.0\x64\WebView2Loader.dll"|Select-Object -First 1
Copy-Item $loader.FullName "$target\release" -Force
$prev=$env:LOCALAPPDATA
try{
    $env:LOCALAPPDATA=$qa
    $env:WEBDECK_SMOKE='1'
    $env:WEBDECK_EXPECT='Older'
    $p=Start-Process -FilePath $exe -ArgumentList ('--check-project "'+$qa+'\One" 18483 '+$old) -WindowStyle Hidden -PassThru -RedirectStandardOutput "$qa\out.txt" -RedirectStandardError "$qa\err.txt"
    if(!$p.WaitForExit(30000) -or $p.ExitCode){Get-Content "$qa\err.txt";throw "Server test failed $qa"}
    Get-Content "$qa\out.txt"
    $p=Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
    "$qa PID=$($p.Id)"
    if(!$p.WaitForExit(70000)){if($p.Path -eq $exe){$p.Kill();$p.WaitForExit()};throw "Test process timed out $($p.Id)"}
    $result=Get-Content "$qa\WebDeck\smoke-result.json" -Raw|ConvertFrom-Json
    $result |ConvertTo-Json -Depth 7
    if(!$result.ok -or $p.ExitCode){throw 'UI test failed'}
    if((Get-Content "$qa\WebDeck\projects.json" -Raw|ConvertFrom-Json).lang -ne 'en'){throw 'Preferences'}
    if(((git -C "$qa\One" status --porcelain=v1) -join '|') -ne $before -or (git -C "$qa\One" ls-files -s) -ne $beforeIndex -or (Get-FileHash "$qa\One\index.html").Hash -ne $beforeFile){throw 'Checkout changed'}
    if(Get-ChildItem "$qa\WebDeck\sessions" -Force){throw 'Unreleased project'}
    if(!(Test-Path "$qa\Two-extra\index.html")){throw 'Deleted website'}
    $probe=[System.Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,$result.port)
    try{$probe.Start()}finally{$probe.Stop()}
}finally{$env:LOCALAPPDATA=$prev;$env:WEBDECK_SMOKE=$null;$env:WEBDECK_EXPECT=$null}
