[CmdletBinding()]
param(
    [switch]$Main,
    [switch]$Launch,
    [switch]$IncludeCaptures,
    [switch]$SeparateExport,
    [string]$OutputDirectory
)
$ErrorActionPreference='Stop'
$GameRoot=Split-Path $PSScriptRoot -Parent
if($SeparateExport){
    if($Main -or [string]::IsNullOrWhiteSpace($OutputDirectory)){
        throw 'A separate export requires -OutputDirectory and cannot use -Main.'
    }
} else {
    if($PSBoundParameters.ContainsKey('OutputDirectory')){
        throw 'Use -Main for the shared game. Only use -SeparateExport with -OutputDirectory for an explicitly requested copy.'
    }
    $Main = $true
    $OutputDirectory=Join-Path $GameRoot '..'
}
if(($Main) -and $env:HEARTH_BATCH_OWNER -ne '1'){
    python "$PSScriptRoot/batch.py" guard
    if($LASTEXITCODE -ne 0){throw 'Check batch.py status before a shared release.'}
}
Push-Location $GameRoot
try {
$dest=(New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName
$game=Join-Path $dest Hearth.exe
$exe=Get-Item target/release/hearth-trials.exe
$stamp='target/hearth-checks/verified.sha256'
if(!(Test-Path -LiteralPath $stamp) -or (Get-Content -LiteralPath $stamp) -ne (Get-FileHash -LiteralPath $exe.FullName).Hash){
    throw 'Run verify.ps1 -Suite Build first.'
}
$proof=Get-Content 'target/hearth-checks/verified.json' -Raw | ConvertFrom-Json
if($proof.hash -ne (Get-FileHash -LiteralPath $exe.FullName).Hash -or $proof.build -ne (Get-FileHash 'target/hearth-checks/build.log').Hash){throw 'Missing build evidence. Re-run verify.ps1 -Suite Build.'}
$buildOnly = $proof.suite -in @('Build','Town') -and $proof.testsRan -eq $false -and $null -eq $proof.tests
if(!$buildOnly -and $proof.tests -ne (Get-FileHash "target/hearth-checks/verified-tests.log").Hash){throw 'Missing test evidence for tested build.'}
$sourceProof=python ./tools/verify_cargo.py sources
if($LASTEXITCODE -ne 0 -or $sourceProof -ne $proof.sources){throw 'Hearth inputs changed. Run verify.ps1 -Suite Build first.'}
if($IncludeCaptures){
foreach($scene in 'town','menu','yard'){
    $log=Get-Item "target/hearth-checks/$scene.log"
    if($log.LastWriteTime -lt $exe.LastWriteTime -or (Select-String -Path $log.FullName -Pattern 'panicked at|^error|\bERROR\b')){ throw 'Run verify.ps1 -Suite All first.' }
}
}
$old=Get-Process -Name Hearth -ErrorAction SilentlyContinue | Where-Object Path -EQ $game
foreach($instance in $old){
    if(!$Main){throw 'Close Hearth.exe before updating this build.'}
    if(!$instance.CloseMainWindow() -or !$instance.WaitForExit(15000)){
        throw 'Hearth did not close normally. The installed build is unchanged.'
    }
}
$save = Join-Path $env:LOCALAPPDATA 'Hearth/town-0.json'
if(Test-Path -LiteralPath $save){Copy-Item -LiteralPath $save -Destination "$save.pre-indoor-$(Get-Date -Format yyyyMMddHHmmss).bak"}
Copy-Item target/release/hearth-trials.exe -Destination $game -Force
if($Main){
    if((Get-FileHash -LiteralPath $game).Hash -ne (Get-Content -LiteralPath $stamp)){throw 'Installed build hash mismatch.'}
    $shell=New-Object -ComObject WScript.Shell
    $link=$shell.CreateShortcut((Join-Path $dest 'Hearth Settlement.lnk'))
    $link.TargetPath=$game
    $link.WorkingDirectory=$dest
    $link.Arguments=''
    $link.Save()
}else{
Compress-Archive -LiteralPath Cargo.lock,Cargo.toml,iteration.toml,src,assets,definitions,tools,README.md,.gitignore -DestinationPath $dest/Hearth-source.zip -Force
}
if($Launch){
$p=Start-Process -FilePath $game -PassThru -RedirectStandardOutput ./townlaunch.log -RedirectStandardError ./townlauncherr.log
Start-Sleep -Seconds 3
$p.Refresh()
$p|Select-Object Id,Responding,MainWindowTitle
Get-Content townlauncherr.log -Tail 5
}
} finally { Pop-Location }

