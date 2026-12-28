[CmdletBinding()]
param([ValidateSet('Sight','Entrance','Placement','Residents','Town','Menu','Yard')][string]$Scene='Sight')
$ErrorActionPreference='Stop'
$exe=Join-Path (Split-Path $PSScriptRoot -Parent) 'target/release/hearth-trials.exe'
$proof=Join-Path (Split-Path $PSScriptRoot -Parent) 'target/hearth-checks/verified.sha256'
if (!(Test-Path $proof) -or (Get-Content $proof) -ne (Get-FileHash $exe).Hash) { throw 'Run verify.ps1 -Suite Build first.' }
$dir=Join-Path (Split-Path $PSScriptRoot -Parent) "target/hearth-checks/replays/$Scene"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$log=Join-Path $dir 'replay.log'
$previous=@{}
foreach ($key in 'HEARTH_SIGHT_TEST','HEARTH_LOOT_TEST','HEARTH_UNDEAD_TEST','HEARTH_CAPTURE'){
    $previous[$key]=[Environment]::GetEnvironmentVariable($key)
}
try {
    foreach ($key in $previous.Keys){ Remove-Item -LiteralPath "Env:$key" -ErrorAction SilentlyContinue }
    $flags=switch($Scene){
        Sight {$env:HEARTH_SIGHT_TEST=$dir; '--test-town'}
        Entrance {'--test-town','--entrance-review'}
        Placement {'--test-town','--placement-review'}
        Residents {'--build','--test-town','--eel-review','--residents-review'}
        default {"--test-$($Scene.ToLowerInvariant())"}
    }
    $start=Get-Date
    $p=Start-Process -FilePath $exe -WorkingDirectory $dir -ArgumentList $flags -WindowStyle Hidden -PassThru -RedirectStandardOutput "$log.out" -RedirectStandardError $log
    $null=$p.Handle
    if(!$p.WaitForExit(150000)){$p.Kill();throw "$Scene timeout. See $log"}
    $p.WaitForExit()
    $bad=Select-String -Path $log,"$log.out" -Pattern 'panicked at|\bERROR\b|^error' -Context 0,3
    $frames=@(Get-ChildItem $dir -Filter '*.png' | Where-Object LastWriteTime -ge $start)
    if ($Scene -eq 'Sight') {
        $frames=@($frames | Where-Object Name -in 'sight106.png','sight160.png','sight193.png','sight229.png')
    }
    if ($bad -or $p.ExitCode -ne 0 -or ($Scene -in 'Sight','Entrance','Placement','Residents' -and !(Select-String -Path $log -SimpleMatch "$Scene REPLAY PASSED")) -or ($Scene -eq 'Sight' -and $frames.Count -lt 4)){
        $bad | Select-Object -First 2 | ForEach-Object {$_.Line;$_.Context.PostContext}
        throw "$Scene failed ($($p.ExitCode)). See $log"
    }
    if ($Scene -eq 'Entrance') {
        $frames=@($frames | Where-Object Name -in 'entrance99.png','entrance120.png','entrance140.png','entrance163.png')
        if ($frames.Count -ne 4) { throw 'Missing entrance capture' }
        # Fixed 1280 x 780 replay. Check the stair run, upper floor, shadow and restoration.
        function Measure-HearthReplayChange($from,$to,$threshold,$region) {
            $data=python "$HOME/.codex/workers/reuse.py" run frame_diff "$dir/entrance$from.png" "$dir/entrance$to.png" --threshold $threshold --box @region
            if ($LASTEXITCODE) { throw 'Frame comparison failed' }
            return ($data | ConvertFrom-Json).percent
        }
        $stairs=Measure-HearthReplayChange 99 120 12 @(530,456,610,539)
        $cut=Measure-HearthReplayChange 120 140 12 @(488,106,728,324)
        $shade=Measure-HearthReplayChange 120 140 4 @(290,125,430,465)
        $restored=Measure-HearthReplayChange 99 163 4 @(300,110,900,610)
        if ($stairs -lt 50 -or $cut -lt 50 -or $shade -gt 1 -or $restored -gt 1) {
            throw "Entrance changed pixels (%) stairs $stairs cut $cut shadow $shade restored $restored"
        }
    }
    "$Scene PASS | $($frames.Count) frames | $([math]::Round(((Get-Date)-$start).TotalSeconds,1))s | $dir"
} finally {
    foreach ($key in $previous.Keys){ if ($null -eq $previous[$key]) { Remove-Item -LiteralPath "Env:$key" -ErrorAction SilentlyContinue } else { Set-Item -LiteralPath "Env:$key" -Value $previous[$key] } }
}


