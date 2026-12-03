# Verifies that vendor/gpui-0.2.2 equals the official crate recorded in
# vendor/GPUI-SOURCE.toml plus the patch named there. Exits non-zero on drift.
[CmdletBinding()]
param(
    # Keep the unpacked official crate for inspection.
    [switch] $Keep
)

$ErrorActionPreference = 'Stop'

$root = (git rev-parse --show-toplevel).Trim()
$source = Get-Content (Join-Path $root 'vendor/GPUI-SOURCE.toml') -Raw

function Get-SourceField([string] $Name) {
    $match = [regex]::Match($source, "(?m)^$Name\s*=\s*`"([^`"]+)`"")
    if (-not $match.Success) { throw "GPUI-SOURCE.toml has no $Name" }
    $match.Groups[1].Value
}

$package = Get-SourceField 'package'
$version = Get-SourceField 'version'
$sha256 = Get-SourceField 'archive_sha256'
$vendor = Join-Path $root (Get-SourceField 'build_path')
$patch = Join-Path $root (Get-SourceField 'patch_file')
if (-not (Test-Path $patch)) { throw "patch file missing: $patch" }

$work = Join-Path ([System.IO.Path]::GetTempPath()) "gpui-verify-$version"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
New-Item -ItemType Directory -Path $work | Out-Null

# Prefer the cargo registry cache; fall back to crates.io.
$crateName = "$package-$version.crate"
$crate = Join-Path $work $crateName
$cached = Get-ChildItem (Join-Path $env:USERPROFILE '.cargo/registry/cache') -Recurse -Filter $crateName `
    -ErrorAction SilentlyContinue | Select-Object -First 1
if ($cached) {
    Copy-Item $cached.FullName $crate
    Write-Host "crate: cargo cache"
} else {
    Invoke-WebRequest -Uri "https://static.crates.io/crates/$package/$crateName" -OutFile $crate
    Write-Host "crate: crates.io"
}

$actual = (Get-FileHash $crate -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $sha256) { throw "sha256 mismatch: expected $sha256, got $actual" }

tar -xzf $crate -C $work
if ($LASTEXITCODE -ne 0) { throw "extracting $crateName failed" }
$official = Join-Path $work "$package-$version"

# The user's global git config may route diffs through an external tool.
$git = { git -c diff.external= -c core.pager=cat @args }

Push-Location $official
try {
    & $git apply --check --whitespace=nowarn $patch
    if ($LASTEXITCODE -ne 0) { throw "patch does not apply to the official crate" }
    & $git apply --whitespace=nowarn $patch
    if ($LASTEXITCODE -ne 0) { throw "applying the patch failed" }
} finally {
    Pop-Location
}

& $git diff --no-index --no-ext-diff --no-color --quiet -- $official $vendor
if ($LASTEXITCODE -ne 0) {
    & $git diff --no-index --no-ext-diff --no-color --stat -- $official $vendor
    throw "$($vendor.Substring($root.Length + 1)) differs from $package $version + patch"
}

if (-not $Keep) { Remove-Item $work -Recurse -Force }
Write-Host "OK: $($vendor.Substring($root.Length + 1)) == $package $version + $($patch.Substring($root.Length + 1))"
