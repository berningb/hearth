[CmdletBinding()]
param([ValidateSet('Unit','Build','Town','All')][string]$Suite='Build',[string]$Filter='',[ValidateRange(1,7200)][int]$CargoTimeoutSec=1200)
$ErrorActionPreference='Stop'
if($Filter -and !$PSBoundParameters.ContainsKey('Suite')){ $Suite='Unit' }
if(($Suite -ne 'Unit') -and $env:HEARTH_BATCH_OWNER -ne '1'){
    python "$PSScriptRoot/batch.py" guard
    if($LASTEXITCODE -ne 0){throw 'Check batch.py status before a shared release.'}
}
$GameRoot=Split-Path $PSScriptRoot -Parent
$env:CARGO_HOME=Join-Path $GameRoot 'work/rustlocal/cargo'
$env:RUSTUP_HOME=Join-Path $GameRoot 'work/rustlocal/rustup'
$env:Path="$env:CARGO_HOME/bin;$env:Path"
$env:CARGO_TERM_COLOR='never'
$log=Join-Path $GameRoot 'target/hearth-checks'
New-Item -ItemType Directory -Force -Path $log | Out-Null
function Assert-HearthResult($name,$code,$file) {
    $issues=Select-String -Path $file -Pattern '^error|panicked at|\bERROR\b|test result: FAILED' -Context 0,4
    if($code -ne 0 -or $issues){
        if($issues){$issues|Select-Object -First 3|ForEach-Object {$_.Line;$_.Context.PostContext}}else{Get-Content $file -Tail 10}
        throw "$name failed ($code). See $file"
    }
    $result=Select-String -Path $file -Pattern '^test result:'
    if($result){Write-Output "$name $($result.Line)"}else{Write-Output "$name passed"}
}
$guard=[IO.File]::Open((Join-Path $log 'verify.lock'),'OpenOrCreate','ReadWrite','None')
Push-Location $GameRoot
try{
    if($Filter -and $Suite -ne 'Unit'){throw 'Use -Filter with Unit only.'}
    $runTests = $Suite -in @('Unit','All')
    $stamp=Join-Path $log 'verified.sha256'
    if($Suite -ne 'Unit'){Set-Content -LiteralPath $stamp -Value 'pending'}
    $cargo=(Get-Command cargo.exe).Source
    if($Suite -ne 'Unit'){
        & node ./assets/icons/painted/additions.cjs --check
        if($LASTEXITCODE -ne 0){throw 'Painted inventory icons incomplete. Run hearth_refs.py sync.'}
        $sourceProof=python ./tools/verify_cargo.py sources
        if($LASTEXITCODE -ne 0){throw 'Cannot fingerprint Hearth inputs'}
    }
    foreach($task in @('test','build')){
        if($task -eq 'test' -and !$runTests){continue}
        if($task -eq 'build' -and $Suite -eq 'Unit'){break}
        # Only the game binary skips cross-unit LLVM optimization. Keep dependency
        # artifacts shared with Cargo's regular release profile.
        if($task -eq 'build'){
            $argsList=@('rustc','--release','--locked','--bin','hearth-trials','--timings','--','-C','lto=off')
        }else{
            $argsList=@('test','--release','--locked')
        }
        if($task -eq 'test' -and $Filter){$argsList+=$Filter}
        $file=Join-Path $log "$task.log"
        $started=Get-Date
        & python "$PSScriptRoot/verify_cargo.py" $file $CargoTimeoutSec $cargo @argsList
        $status=$LASTEXITCODE
        Get-Content "$file.err","$file.out"|Set-Content $file
        Assert-HearthResult $task $status $file
        if($task -eq 'test' -and !(Select-String -Path $file -Pattern '^test result: ok[.] [1-9][0-9]* passed; 0 failed')){throw 'Missing positive test result'}
        if($task -eq 'build' -and !(Select-String -Path $file -Pattern 'Finished .+release')){throw 'Missing release completion'}
        Write-Output "$task elapsed $([math]::Round(((Get-Date)-$started).TotalSeconds,2)) seconds"
        if($task -eq 'test' -and $Filter -and (Select-String -Path $file -Pattern '^running 0 tests')){throw 'No tests matched filter'}
    }
    $runs=switch($Suite){Town{'town'} All{'town';'menu';'yard'}}
    foreach($mode in $runs){
        $file=Join-Path $log "$mode.log"
        $p=Start-Process './target/release/hearth-trials.exe' -ArgumentList "--test-$mode" -WindowStyle Hidden -PassThru -RedirectStandardOutput "$file.out" -RedirectStandardError $file
        $null=$p.Handle
        if(!$p.WaitForExit(90000)){ $p.Kill(); throw "Timeout in $mode. See $file" }
        $p.WaitForExit()
        Assert-HearthResult $mode $p.ExitCode $file
    }
    if($Suite -ne 'Unit'){
        $hash=(Get-FileHash -LiteralPath './target/release/hearth-trials.exe').Hash
        $testHash = $null
        if($runTests){
            Copy-Item "$log/test.log" "$log/verified-tests.log" -Force
            $testHash = (Get-FileHash "$log/verified-tests.log").Hash
        }
        $afterProof=python ./tools/verify_cargo.py sources
        if($LASTEXITCODE -ne 0 -or $afterProof -ne $sourceProof){throw 'Hearth inputs changed during verification'}
        @{sources=$sourceProof; suite=$Suite; filter=$Filter; hash=$hash; tests=$testHash; testsRan=$runTests; build=(Get-FileHash "$log/build.log").Hash; finished=[datetime]::UtcNow.ToString('o')} | ConvertTo-Json | Set-Content "$log/verified.json"
        $hash | Set-Content -LiteralPath $stamp
    }
}finally{Pop-Location;$guard.Dispose()}
