$ErrorActionPreference = "Stop"

# Regression evidence for BAN-PF-05 and BAN-INV-06.
$repoRoot = Split-Path -Parent $PSScriptRoot
$cargo = if ($env:CARGO) { $env:CARGO } else { "cargo" }
$expectedScope = "prototype-evidence-not-release-ready"

$commands = @(
    @{ Name = "manifest"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-manifest", "--priority", "continuity") },
    @{ Name = "handoff"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-handoff", "--priority", "continuity") },
    @{ Name = "ui"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-ui", "--priority", "continuity") },
    @{ Name = "start"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-start", "--priority", "continuity") },
    @{ Name = "receipt"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-card-export-receipt", "--priority", "continuity") },
    @{ Name = "adoption"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-adoption-packet", "--priority", "continuity") },
    @{ Name = "render"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-ui-render-packet", "--priority", "continuity") },
    @{ Name = "screen"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-ui-screen", "--priority", "continuity") },
    @{ Name = "command"; Args = @("run", "--quiet", "--", "--stream", "playable", "--seed", "slice-smoke", "--launcher-command-receipt", "--priority", "continuity", "--choice", "resume") }
)

Push-Location $repoRoot
try {
    foreach ($command in $commands) {
        $output = & $cargo @($command.Args) 2>&1
        if ($LASTEXITCODE -ne 0) {
            throw "launcher $($command.Name) command failed: $output"
        }
        $text = $output -join "`n"
        if ($text -notmatch "readiness_scope=$expectedScope") {
            throw "launcher $($command.Name) output missing readiness_scope=$expectedScope"
        }
        $overclaimLines = $text -split "`n" | Where-Object {
            ($_ -notmatch "readiness_scope=") -and ($_ -match "(release-ready|production-ready|shippable)")
        }
        if ($overclaimLines) {
            throw "launcher $($command.Name) output contains release-readiness overclaim: $($overclaimLines -join '; ')"
        }
    }
}
finally {
    Pop-Location
}

Write-Host "launcher readiness scope policy passed"
