# Creates an independent disposable example. Never reuse an existing folder.
param([string]$Destination=(Join-Path $PSScriptRoot '..\examples\BranchLab'))
$ErrorActionPreference='Stop'
$root=[IO.Path]::GetFullPath($Destination)
if(Test-Path -LiteralPath $root){throw "Existing path, choose an unused folder. $root"}
$null=New-Item -ItemType Directory -Path $root
function Invoke-LabGit {
    git -C $root -c user.name=WebDeck -c user.email=lab@example.invalid -c commit.gpgSign=false -c tag.gpgSign=false -c core.autocrlf=false @args
    if($LASTEXITCODE){throw "Git command failed $args"}
}
function Save-LabStep($message){
    Invoke-LabGit add -- index.html theme.css
    Invoke-LabGit commit -q -m $message
}
function Set-LabTitle($title,$stage){
    $html=@'
<!doctype html>
<html lang="cs">
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Ateliér Sever | WebDeck</title>
<link rel="stylesheet" href="theme.css">
<style>
*{box-sizing:border-box}body{margin:0;color:white;background:linear-gradient(145deg,var(--a),var(--b));font:16px 'Segoe UI',sans-serif;min-height:100vh}
main{width:min(980px,90%);margin:auto;padding:5vh 0;position:relative}
header,footer{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap}
b{font-size:20px;letter-spacing:-.03em}small{font-size:13px;font-weight:600;letter-spacing:.13em}
section{padding:9vh 0 7vh;width:77%}h1{font-size:clamp(35px,6.6vw,84px);line-height:1.04;letter-spacing:-.045em;margin:0 0 25px}
p{font-size:clamp(16px,2vw,21px);line-height:1.5;max-width:510px}
footer{border-top:1px solid #ffffff55;padding:20px 0}
i{border-radius:50%;display:inline-block;width:11px;height:11px;background:var(--star);margin-right:7px}
em{font-style:normal}em::after{content:var(--label)}
aside{position:absolute;top:15vh;right:4%;z-index:-1;width:26%;aspect-ratio:1;border-radius:50%;background:var(--star);box-shadow:0 0 0 2vw #ffffff09,0 0 0 5vw #ffffff09,0 0 0 9vw #ffffff08}
@media(max-width:600px){section{width:93%}aside{opacity:.42}}
</style>
<main><header><b><i></i>Ateliér Sever</b><small>WEBDECK &nbsp; / &nbsp; ZKUŠEBNÍ WEB</small></header>
<aside></aside><section><h1>TITLE_TEXT</h1>
<p>Rozbal dole časovou osu. Na kartách se sloučením můžeš porovnat oba původní návrhy a společný výsledek.</p></section>
<footer><span>Text &nbsp; / &nbsp; STAGE_ID</span><em>Paleta &nbsp; / &nbsp; </em></footer></main>
</html>
'@
    [IO.File]::WriteAllText("$root\index.html",$html.Replace('TITLE_TEXT',$title).Replace('STAGE_ID',$stage))
}
function Set-LabPalette($name,$a,$b,$star){
    [IO.File]::WriteAllText("$root\theme.css",":root{--a:$a;--b:$b;--star:$star;--label:'$name'}")
}
Invoke-LabGit init -q -b main
Set-LabTitle 'Vzhůru na sever.' 'A'
Set-LabPalette 'Modrá' '#102b63' '#1e67c8' '#8bdeff'
Save-LabStep 'Založ úvod s modrou paletou'
Invoke-LabGit tag -a milestone/start -m 'První návrh'
Invoke-LabGit switch -q -c design/lagoon
Set-LabPalette 'Laguna' '#073342' '#057e80' '#a0f7d8'
Save-LabStep 'Vyzkoušej tyrkysovou paletu'
Invoke-LabGit switch -q main
Set-LabTitle 'Objev severní pobřeží.' 'B'
Save-LabStep 'Zkrať nadpis expedice'
Invoke-LabGit merge -q --no-ff design/lagoon -m 'Spoj nový nadpis a tyrkysovou paletu'
Invoke-LabGit tag -a milestone/lagoon -m 'První sloučení'
Invoke-LabGit switch -q -c copy/harbor
Set-LabTitle 'Noc v přístavu.' 'C'
Save-LabStep 'Napiš variantu s přístavem'
Invoke-LabGit switch -q main
Set-LabTitle 'Světla na obzoru.' 'D'
Save-LabStep 'Napiš variantu se světly'
git -C $root -c user.name=WebDeck -c user.email=lab@example.invalid -c rerere.enabled=false merge --no-ff copy/harbor -m 'Porovnej oba nadpisy' |Out-Null
if($LASTEXITCODE -ne 1 -or (Invoke-LabGit diff --name-only --diff-filter=U) -ne 'index.html'){throw 'Expected exactly one title conflict'}
Set-LabTitle 'Světla v přístavu.' 'E'
Save-LabStep 'Vyřeš konflikt obou nadpisů společným textem'
Invoke-LabGit tag milestone/harbor
Invoke-LabGit switch -q -c experiment/night
Set-LabPalette 'Polární noc' '#0b102c' '#512681' '#ffd4a8'
Set-LabTitle 'Za polární září.' 'F'
Save-LabStep 'Ponech fialovou variantu mimo hlavní větev'
Invoke-LabGit switch -q main
if(Invoke-LabGit status --porcelain){throw 'Expected a clean sample'}
Invoke-LabGit log --all --graph --oneline --decorate
