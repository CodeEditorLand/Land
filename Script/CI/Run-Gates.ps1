#requires -Version 5.1
<#
.SYNOPSIS
Run the Land validation gates locally, mirroring .github/workflows/Gates.yml.

.DESCRIPTION
Builds Maintain (unless -SkipBuild), runs the Maintain derivation, validation and
gate test targets (unless -SkipTests), then runs every canonical gate and prints
a summary. Every gate runs even when an earlier one fails, so one invocation
shows every drifted artifact. Exit code 0 means every requested gate passed.

The CI workflow also verifies its checkout: -VerifySubmodules fails when a
submodule is missing, uninitialised or ahead of its recorded gitlink, and
-VerifyClean fails when a gate rewrote the working tree. Both are opt-in
locally because a developer's tree is normally dirty.

.PARAMETER Strict
Run "Maintain Validate --Strict" instead of "Maintain Validate" (warnings fail).

.PARAMETER SkipBuild
Do not run "cargo build --locked -p Maintain".

.PARAMETER SkipTests
Do not run the Maintain integration test targets.

.PARAMETER SkipNode
Do not run the Node self-tests (node --test Script/Test/test).

.PARAMETER VerifySubmodules
Fail when "git submodule status --recursive" reports a missing, uninitialised
or mismatched submodule.

.PARAMETER VerifyClean
Fail when the working tree is dirty after the gates finish.

.EXAMPLE
pwsh -NoProfile -File Script/CI/Run-Gates.ps1

.EXAMPLE
pwsh -NoProfile -File Script/CI/Run-Gates.ps1 -Strict -SkipTests
#>
[CmdletBinding()]
param(
    [switch]$Strict,
    [switch]$SkipBuild,
    [switch]$SkipTests,
    [switch]$SkipNode,
    [switch]$VerifySubmodules,
    [switch]$VerifyClean
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not (Test-Path -LiteralPath (Join-Path $Root 'Cargo.toml'))) {
    throw "Run-Gates.ps1 must live in Script/CI inside the Land checkout (resolved root: $Root)."
}

$script:Failures = New-Object System.Collections.ArrayList

function Invoke-Gate {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$Exe,
        [Parameter(Mandatory = $true)][string[]]$Arguments
    )

    Write-Host ''
    Write-Host "==> $Name" -ForegroundColor Cyan
    Write-Host "    $Exe $($Arguments -join ' ')" -ForegroundColor DarkGray

    $global:LASTEXITCODE = 0
    & $Exe @Arguments
    $code = $LASTEXITCODE

    if ($code -ne 0) {
        [void]$script:Failures.Add("$Name (exit $code)")
        Write-Host "FAIL: $Name (exit $code)" -ForegroundColor Red
    } else {
        Write-Host "PASS: $Name" -ForegroundColor Green
    }
}

function Invoke-Maintain {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string[]]$MaintainArgs
    )
    Invoke-Gate -Name $Name -Exe 'cargo' -Arguments (@('-q', '--locked', 'run', '-p', 'Maintain', '--') + $MaintainArgs)
}

Push-Location -LiteralPath $Root
try {
    if ($VerifySubmodules) {
        Write-Host ''
        Write-Host '==> Submodule gitlink integrity' -ForegroundColor Cyan
        $global:LASTEXITCODE = 0
        $status = @(& git submodule status --recursive)
        $code = $LASTEXITCODE
        $bad = @($status | Where-Object { $_ -match '^[+\-U]' })
        if ($code -ne 0 -or $bad.Count -gt 0) {
            $status | ForEach-Object { Write-Host $_ }
            [void]$script:Failures.Add('Submodule gitlink integrity')
            Write-Host 'FAIL: Submodule gitlink integrity (missing, uninitialised or mismatched submodules)' -ForegroundColor Red
        } else {
            Write-Host 'PASS: Submodule gitlink integrity' -ForegroundColor Green
        }
    }

    if (-not $SkipNode) {
        Invoke-Gate -Name 'Node self-tests' -Exe 'node' -Arguments @('--test', 'Script/Test/test')
    }

    if (-not $SkipBuild) {
        Invoke-Gate -Name 'Build Maintain' -Exe 'cargo' -Arguments @('build', '--locked', '-p', 'Maintain')
    }

    if (-not $SkipTests) {
        Invoke-Gate -Name 'Maintain tests' -Exe 'cargo' -Arguments @(
            'test', '--locked', '-p', 'Maintain', '--no-fail-fast',
            '--test', 'Validate', '--test', 'FactKeys', '--test', 'ServiceGraph', '--test', 'KnowledgeDCE',
            '--test', 'Deriver', '--test', 'DerivationStatic', '--test', 'FeatureMatrix'
        )
    }

    # Specific freshness and tooling gates run before the aggregate Validate
    # and Gate steps, mirroring .github/workflows/Gates.yml.
    Invoke-Maintain -Name 'Facts --Check' -MaintainArgs @('Facts', '--Check')
    Invoke-Maintain -Name 'FactKeys --Check' -MaintainArgs @('FactKeys', '--Check')
    Invoke-Maintain -Name 'KnowledgeDCE --Check' -MaintainArgs @('KnowledgeDCE', '--Check')
    Invoke-Maintain -Name 'ServiceGraph' -MaintainArgs @('ServiceGraph')
    Invoke-Maintain -Name 'Provenance --Check' -MaintainArgs @('Provenance', '--Check')
    Invoke-Maintain -Name 'FeatureMatrix --Check' -MaintainArgs @('FeatureMatrix', '--Check')
    Invoke-Maintain -Name 'ContributionGraph Check' -MaintainArgs @('ContributionGraph', 'Check')
    Invoke-Maintain -Name 'Tools TauriSurface Verify' -MaintainArgs @('Tools', 'TauriSurface', 'Verify')
    Invoke-Maintain -Name 'Tools TauriSurface Generate --Check' -MaintainArgs @('Tools', 'TauriSurface', 'Generate', '--Check')
    Invoke-Maintain -Name 'Tools TauriScripts' -MaintainArgs @('Tools', 'TauriScripts')
    Invoke-Maintain -Name 'Tools TauriGlobalAPI' -MaintainArgs @('Tools', 'TauriGlobalAPI')
    Invoke-Maintain -Name 'Tools TauriPatchBoundary' -MaintainArgs @('Tools', 'TauriPatchBoundary')
    Invoke-Maintain -Name 'Tools BuildConfig' -MaintainArgs @('Tools', 'BuildConfig')
    Invoke-Maintain -Name 'Tools CoverageMatrix' -MaintainArgs @('Tools', 'CoverageMatrix')

    if ($Strict) {
        Invoke-Maintain -Name 'Validate --Strict' -MaintainArgs @('Validate', '--Strict')
    } else {
        Invoke-Maintain -Name 'Validate' -MaintainArgs @('Validate')
    }

    Invoke-Maintain -Name 'Gate' -MaintainArgs @('Gate')

    if ($VerifyClean) {
        Write-Host ''
        Write-Host '==> Working tree is unchanged by the gates' -ForegroundColor Cyan
        $global:LASTEXITCODE = 0
        # .gitmodules sets ignore = all, so --ignore-submodules=none is required
        # for a dirty submodule or a moved gitlink to show up.
        $dirty = @(& git status --porcelain --ignore-submodules=none --untracked-files=all)
        $code = $LASTEXITCODE
        $subDirty = @(& git submodule foreach --recursive --quiet 'test -z "$(git status --porcelain)" || { echo "DIRTY $displaypath"; exit 1; }')
        $subCode = $LASTEXITCODE
        if ($code -ne 0 -or $dirty.Count -gt 0 -or $subCode -ne 0 -or $subDirty.Count -gt 0) {
            $dirty | ForEach-Object { Write-Host $_ }
            $subDirty | ForEach-Object { Write-Host $_ }
            [void]$script:Failures.Add('Working tree changed by the gates')
            Write-Host 'FAIL: The gates modified the working tree or a submodule; regenerate the artifacts and commit them.' -ForegroundColor Red
        } else {
            Write-Host 'PASS: Working tree is unchanged by the gates' -ForegroundColor Green
        }
    }

    Write-Host ''
    if ($script:Failures.Count -eq 0) {
        Write-Host 'All requested gates passed.' -ForegroundColor Green
    } else {
        Write-Host ("Failed gates ({0}):" -f $script:Failures.Count) -ForegroundColor Red
        foreach ($item in $script:Failures) {
            Write-Host "  - $item" -ForegroundColor Red
        }
        exit 1
    }
} finally {
    Pop-Location
}
