# Enforces the AGENTS.md rule that every registry dependency of a workspace
# member is pinned with "=". Exits non-zero on the first violation set.
$ErrorActionPreference = 'Stop'

$metadata = cargo metadata --format-version 1 --no-deps 2>$null
if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
$packages = ($metadata | ConvertFrom-Json).packages

$violations = @(
    foreach ($package in $packages) {
        foreach ($dependency in $package.dependencies) {
            if (-not $dependency.source) { continue }
            if ($dependency.source -notmatch '^registry\+') {
                "{0}: {1} comes from a non-registry source ({2})" -f $package.name, $dependency.name, $dependency.source
            }
            elseif ($dependency.req -notmatch '^=') {
                "{0}: {1} = `"{2}`" is not pinned with '='" -f $package.name, $dependency.name, $dependency.req
            }
        }
    }
)

if ($violations.Count -gt 0) {
    $violations | ForEach-Object { Write-Host "unpinned: $_" }
    throw "$($violations.Count) dependency declaration(s) violate the '=' pin policy"
}

Write-Host "OK: every registry dependency is pinned with '=' ($($packages.Count) workspace members)"
