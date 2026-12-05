# Regenerates the vendored GPUI patch from the official crate recorded in
# vendor/GPUI-SOURCE.toml plus the current vendor tree, then runs gpui-verify.ps1.
# A temporary git repository keeps hunk paths crate-relative and prevents local
# diff drivers, autocrlf, or commit signing from changing the generated patch.
[CmdletBinding()]
param(
    # Keep the temporary working directory for inspection.
    [switch] $Keep
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$root = (git rev-parse --show-toplevel).Trim()
if (-not $root) { throw 'gpui-refresh-patch: not inside a git repository' }
$source = Get-Content (Join-Path $root 'vendor/GPUI-SOURCE.toml') -Raw

function Get-SourceField([string] $Name) {
    $match = [regex]::Match($source, "(?m)^$Name\s*=\s*`"([^`"]+)`"")
    if (-not $match.Success) { throw "GPUI-SOURCE.toml has no $Name" }
    $match.Groups[1].Value
}

$package = Get-SourceField 'package'
$version = Get-SourceField 'version'
$sha256 = Get-SourceField 'archive_sha256'
$recordedToolchain = Get-SourceField 'rust_toolchain'
$vendor = Join-Path $root (Get-SourceField 'build_path')
$patch = Join-Path $root (Get-SourceField 'patch_file')
$verify = Join-Path $root 'scripts/gpui-verify.ps1'
if (-not (Test-Path -LiteralPath $vendor -PathType Container)) {
    throw "vendor directory missing: $vendor"
}
if (-not (Test-Path -LiteralPath $verify -PathType Leaf)) {
    throw "verify script missing: $verify"
}

$currentToolchain = ((rustc --version) -split '\s+')[1]
if ($currentToolchain -ne $recordedToolchain) {
    Write-Warning "GPUI-SOURCE.toml records rust_toolchain $recordedToolchain; current rustc is $currentToolchain"
}

$work = Join-Path ([System.IO.Path]::GetTempPath()) "gpui-refresh-$version-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $work | Out-Null
$patchBackup = $null

try {
    $crateName = "$package-$version.crate"
    $crate = Join-Path $work $crateName
    if (-not $env:USERPROFILE) {
        throw 'USERPROFILE is not set; cannot locate the cargo registry cache'
    }
    $cacheRoot = Join-Path $env:USERPROFILE '.cargo/registry/cache'
    $cached = Get-ChildItem $cacheRoot -Recurse -Filter $crateName -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($cached) {
        Copy-Item -LiteralPath $cached.FullName -Destination $crate
        $actual = (Get-FileHash -LiteralPath $crate -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -ne $sha256) {
            Write-Warning "cached $crateName failed sha256; downloading from crates.io"
            Remove-Item -LiteralPath $crate -Force
        }
    }
    if (-not (Test-Path -LiteralPath $crate)) {
        Write-Host "downloading $crateName"
        Invoke-WebRequest -Uri "https://static.crates.io/crates/$package/$crateName" -OutFile $crate
    }
    $actual = (Get-FileHash -LiteralPath $crate -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $sha256) {
        throw "sha256 mismatch for ${crateName}: expected $sha256, got $actual"
    }

    tar -xzf $crate -C $work
    if ($LASTEXITCODE -ne 0) { throw "extracting $crateName failed" }
    $official = Join-Path $work "$package-$version"
    if (-not (Test-Path -LiteralPath $official -PathType Container)) {
        throw "official crate did not contain $package-$version"
    }

    # Build the patch against a throwaway repository: paths stay crate-relative
    # and the committed official tree gives git a stable diff base.
    $repo = Join-Path $work 'repo'
    New-Item -ItemType Directory -Path $repo | Out-Null
    # robocopy uses 0..7 for success; 8+ means at least one file failed.
    robocopy $official $repo /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "copying the official crate failed: robocopy $LASTEXITCODE" }

    git -C $repo init -q
    if ($LASTEXITCODE -ne 0) { throw 'git init failed' }
    git -C $repo config core.autocrlf false
    git -C $repo config core.eol lf
    git -C $repo config commit.gpgsign false
    git -C $repo config user.name 'gpui-patch-refresh'
    git -C $repo config user.email 'gpui-patch-refresh@example.invalid'
    git -C $repo add -A -f
    if ($LASTEXITCODE -ne 0) { throw 'staging the official crate failed' }
    git -C $repo commit -qm base
    if ($LASTEXITCODE -ne 0) { throw 'committing the official crate failed' }

    $gitDir = Join-Path $repo '.git'
    robocopy $vendor $repo /MIR /XD $gitDir /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "copying the vendor tree failed: robocopy $LASTEXITCODE" }

    git -C $repo add -A -f
    if ($LASTEXITCODE -ne 0) { throw 'staging the vendor tree failed' }
    $generated = Join-Path $work 'gpui.patch'
    git -C $repo diff --cached --no-ext-diff --no-color --output=$generated
    if ($LASTEXITCODE -ne 0) { throw 'git diff failed' }
    if (-not (Test-Path -LiteralPath $generated)) { throw 'git diff produced no patch' }

    $text = [System.IO.File]::ReadAllText($generated)
    if ($text.Contains("`r")) { throw 'generated patch contains CR; check git core.autocrlf' }
    if (-not $text.StartsWith('diff --git ')) {
        throw 'generated patch does not start with diff --git'
    }
    $files = ([regex]::Matches($text, '(?m)^diff --git ')).Count
    if ($files -eq 0) { throw 'vendor tree matches the official crate; no patch to write' }
    $shortstat = ((git -C $repo diff --cached --no-ext-diff --no-color --shortstat) -join ' ').Trim()

    if (Test-Path -LiteralPath $patch) {
        $patchBackup = Join-Path $work ((Split-Path -Leaf $patch) + '.old')
        Copy-Item -LiteralPath $patch -Destination $patchBackup
    }
    Copy-Item -LiteralPath $generated -Destination $patch -Force

    Write-Host "verifying with $(Split-Path -Leaf $verify)"
    try {
        & $verify
        if ($LASTEXITCODE -ne 0) {
            throw "gpui-verify.ps1 failed with exit code $LASTEXITCODE"
        }
    } catch {
        if ($patchBackup) {
            Copy-Item -LiteralPath $patchBackup -Destination $patch -Force
        } else {
            Remove-Item -LiteralPath $patch -Force -ErrorAction SilentlyContinue
        }
        throw
    }

    Write-Host "OK: wrote $($patch.Substring($root.Length + 1)) ($files file sections; $shortstat)"
    Write-Host 'Remember to update local_patch (and rust_toolchain if needed) in vendor/GPUI-SOURCE.toml'
}
finally {
    if ($Keep) {
        Write-Host "kept temporary directory: $work"
    } elseif (Test-Path -LiteralPath $work) {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
