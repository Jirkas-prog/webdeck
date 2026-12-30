# Explicit opt-in. Runs the trusted site and the preceding commit in a temporary WebDeck profile.
param([Parameter(Mandatory,ParameterSetName='Site')][string]$ProjectName,
      [Parameter(ParameterSetName='Site')][ValidatePattern('^[a-f0-9]{40}$')][string]$Merge,
      [Parameter(Mandatory,ParameterSetName='Sample')][switch]$Sample,
      [Parameter(ParameterSetName='Sample')][ValidateSet('en','cs')][string]$Language='en',
      [Parameter(Mandatory,ParameterSetName='Partial')][switch]$Partial)
$ErrorActionPreference='Stop'
$prev=$env:LOCALAPPDATA
$qa=Join-Path $PWD ('tmp\site-'+[guid]::NewGuid().ToString('N').Substring(0,8))
if($Sample -or $Partial){
    $sitePath=Join-Path $qa 'Sample'
    & "$PSScriptRoot\New-BranchLab.ps1" -Destination $sitePath
    if($Partial){
        git -C $sitePath config uploadpack.allowFilter true
        git -C $sitePath config uploadpack.allowAnySHA1InWant true
        $url=([uri]$sitePath).AbsoluteUri
        $sitePath=Join-Path $qa 'Partial'
        $lazy=$env:GIT_NO_LAZY_FETCH
        try{
            $env:GIT_NO_LAZY_FETCH=$null
            git -c protocol.allow=never -c protocol.file.allow=always clone --quiet --filter=blob:none --single-branch $url $sitePath
            if($LASTEXITCODE){throw 'Sample clone failed'}
        }finally{$env:GIT_NO_LAZY_FETCH=$lazy}
        $originalIndex=git -C $sitePath ls-files -s
        $other=git --no-lazy-fetch -C $sitePath rev-list --objects --no-object-names --missing=print 'main^1:' |Where-Object {$_.StartsWith('?')}
        if(!$other){throw 'Expected unrelated missing blob'}
    }
    $cfg=@{node=(Get-Command node.exe).Source;git=(Get-Command git.exe).Source;lang=$Language;projects=@(
        @{id=1;name='BranchLab';root=$sitePath;path='/';port=18531}
    )}
    $before=git -C $sitePath show-ref --head
}else{
    $cfg=Get-Content -LiteralPath "$prev\WebDeck\projects.json" -Raw|ConvertFrom-Json
    $cfg.projects=@($cfg.projects|Where-Object name -eq $ProjectName)
    if($cfg.projects.Count -ne 1){throw 'Choose one unique name from your library.'}
}
$target=(cargo metadata --format-version 1 --no-deps --locked |ConvertFrom-Json).target_directory
$exe=Join-Path $target 'release\WebDeck.exe'
if(Get-Process -Name WebDeck -ErrorAction SilentlyContinue|Where-Object Path -eq $exe){throw 'Close the test build before testing.'}
cargo build --locked --release --features smoke
if($LASTEXITCODE){throw 'Build failed'}
if(!(Test-Path "$target\release\WebView2Loader.dll")){throw 'Run build/Test.ps1 first.'}
New-Item -ItemType Directory -Force "$qa\WebDeck"|Out-Null
$cfg|ConvertTo-Json -Depth 6 |Set-Content "$qa\WebDeck\projects.json" -Encoding utf8
$pathBefore=$env:Path
try{
    $env:LOCALAPPDATA=$qa
    $env:WEBDECK_SMOKE='1'
    $env:WEBDECK_CHECK_MERGE=$Merge
    $env:WEBDECK_PARTIAL_FIXTURE=if($Partial){'1'}else{$null}
    # Match the user's normal Windows environment outside the build terminal.
    $env:Path=[Environment]::GetEnvironmentVariable('Path','Machine')+';'+[Environment]::GetEnvironmentVariable('Path','User')
    $p=Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
    "$qa PID=$($p.Id)"
    if(!$p.WaitForExit(160000)){
        if($p.Path -eq $exe){$p.Kill();$p.WaitForExit()}
        throw "Timed out $qa"
    }
    $result=Get-Content "$qa\WebDeck\smoke-result.json" -Raw|ConvertFrom-Json
    $result|ConvertTo-Json -Depth 5
    if(!$result.ok -or $p.ExitCode){throw 'Preview test failed'}
    if($Sample){
        $saved=Get-Content "$qa\WebDeck\projects.json" -Raw|ConvertFrom-Json
        if($saved.favorites.'1' -notcontains (& $cfg.git -C $sitePath rev-parse HEAD)){throw 'Missing favorite after exit'}
    }
    if($Sample -or $Partial){
        if((& $cfg.git -C $sitePath status --porcelain) -or (& $cfg.git -C $sitePath branch --show-current) -ne 'main' -or
            (Compare-Object $before (& $cfg.git -C $sitePath show-ref --head))){throw 'Sample refs or contents changed'}
    }
    if($Partial){
        if(Test-Path "$sitePath\.git\FETCH_HEAD"){throw 'Unexpected FETCH_HEAD'}
        if(Compare-Object $originalIndex (& $cfg.git -C $sitePath ls-files -s)){throw 'Index modified'}
        $remain=& $cfg.git --no-lazy-fetch -C $sitePath rev-list --objects --no-object-names --missing=print 'milestone/start:' |Where-Object {$_.StartsWith('?')}
        $otherNow=& $cfg.git --no-lazy-fetch -C $sitePath rev-list --objects --no-object-names --missing=print 'main^1:' |Where-Object {$_.StartsWith('?')}
        if($remain -or !$otherNow -or (Compare-Object @($other) @($otherNow))){throw 'Wrong objects retrieved'}
    }
    if(Get-ChildItem "$qa\WebDeck\sessions" -Force){throw 'Temporary files remain'}
    $probe=[System.Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,$result.port)
    try{$probe.Start()}finally{$probe.Stop()}
}finally{
    $env:Path=$pathBefore
    $env:LOCALAPPDATA=$prev
    $env:WEBDECK_SMOKE=$null
    $env:WEBDECK_CHECK_MERGE=$null
    $env:WEBDECK_PARTIAL_FIXTURE=$null
}
