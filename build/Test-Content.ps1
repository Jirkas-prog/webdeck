# Run against a released or locally built normal binary. All writes stay in a fresh test directory.
param([string]$Executable=(Join-Path $PSScriptRoot '..\dist\WebDeck.exe'))
$ErrorActionPreference='Stop'
$exe=(Resolve-Path -LiteralPath $Executable).Path
$qa=Join-Path $PWD ('tmp\content-'+[guid]::NewGuid().ToString('N').Substring(0,8))
$sample=Join-Path $qa 'Website'
& "$PSScriptRoot\New-BranchLab.ps1" -Destination $sample
$before=git -C $sample show-ref --head
$previous=$env:LOCALAPPDATA
$expect=$env:WEBDECK_EXPECT
$hold=$env:WEBDECK_HOLD
function Test-Page($folder,$ref,$path,$marker,$failure=''){
    $hash=if($ref){git -C $folder rev-parse "$ref^{commit}"}else{''}
    $env:WEBDECK_EXPECT=$marker
    $args='--check-project "'+$folder+'" 18640 "'+$hash+'" "'+$path+'"'
    $p=Start-Process -FilePath $exe -ArgumentList $args -PassThru -WindowStyle Hidden -RedirectStandardOutput "$qa\out.txt" -RedirectStandardError "$qa\err.txt"
    if(!$p.WaitForExit(20000)){
        if($p.Path -eq $exe){$p.Kill();$p.WaitForExit()}
        throw "Timeout $ref $path"
    }
    $err=Get-Content "$qa\err.txt" -Raw
    if(($failure -and (!$p.ExitCode -or $err -notlike "*$failure*")) -or (!$failure -and $p.ExitCode)){
        throw "Wrong result $ref $path $marker $failure. $err"
    }
    if(Get-ChildItem "$qa\WebDeck\sessions" -Force){throw 'Unreleased project'}
    "PASS  $ref $path $marker $failure"
}
try{
    $env:LOCALAPPDATA=$qa
    $env:WEBDECK_HOLD=$null
    $cases=@(
        @('milestone/start','Vzhůru na sever.','Modrá'),
        @('milestone/lagoon^1','Objev severní pobřeží.','Modrá'),
        @('milestone/lagoon^2','Vzhůru na sever.','Laguna'),
        @('milestone/lagoon','Objev severní pobřeží.','Laguna'),
        @('main^1','Světla na obzoru.','Laguna'),
        @('main^2','Noc v přístavu.','Laguna'),
        @('main','Světla v přístavu.','Laguna'),
        @('experiment/night','Za polární září.','Polární noc')
    )
    foreach($case in $cases){
        Test-Page $sample $case[0] '/?test=1' $case[1]
        Test-Page $sample $case[0] '/theme.css' $case[2]
    }
    if((git -C $sample status --porcelain) -or (git -C $sample branch --show-current) -ne 'main' -or
       (Compare-Object $before (git -C $sample show-ref --head))){throw 'Website modified'}
    $repo=Join-Path $qa 'Nested'
    $web=Join-Path $repo 'Web se žlutým pozadím'
    New-Item -ItemType Directory -Path $web|Out-Null
    git -C $repo init -q -b main
    '<h1>Root page</h1>'|Set-Content "$repo\index.html" -Encoding UTF8
    '<h1>Nested page</h1>'|Set-Content "$web\index.html" -Encoding UTF8
    git -C $repo add -- .
    git -C $repo -c user.name=Tester -c user.email=qa@example.invalid commit -qm 'Original site'
    if($LASTEXITCODE){throw 'Commit failed'}
    Test-Page $web 'HEAD' '/' 'Nested page'
    '{"devDependencies":{"vite":"^7.0.0"}}'|Set-Content "$web\package.json" -Encoding UTF8
    git -C $repo add -- .
    git -C $repo -c user.name=Tester -c user.email=qa@example.invalid commit -qm 'Migrate to Vite'
    if($LASTEXITCODE){throw 'Commit failed'}
    Test-Page $web 'HEAD~1' '/' 'Nested page'
    Test-Page $web 'HEAD' '/' '' 'deps'
    Test-Page $web '' '/' '' 'deps'
    '<h1>Explicit path</h1>'|Set-Content "$qa\page.html" -Encoding UTF8
    Test-Page $qa '' '/' '' 'noEntry'
    Test-Page $qa '' '/page.html' 'Explicit path'
    Test-Page $qa '' '/missing.html' '' 'httpFailed'
}finally{
    $env:LOCALAPPDATA=$previous
    $env:WEBDECK_EXPECT=$expect
    $env:WEBDECK_HOLD=$hold
}
