param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot "dist")
)

$ErrorActionPreference = "Stop"
$SunbirdRevision = "845094a992bf85e1c770d7ac5abdb2f1b6c977e2"
$SunbirdDirectory = Join-Path $env:LOCALAPPDATA "VencordPhoenix\sunbird-845094a"

foreach ($tool in @("git", "cargo", "wasm-opt")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Required command '$tool' was not found on PATH."
    }
}

if (-not (Test-Path (Join-Path $SunbirdDirectory ".git"))) {
    New-Item -ItemType Directory -Force -Path (Split-Path $SunbirdDirectory) | Out-Null
    git clone --filter=blob:none --no-checkout https://github.com/sunbird-tools/sunbird.git $SunbirdDirectory
    if ($LASTEXITCODE -ne 0) { throw "Could not clone the pinned Sunbird build tools." }
}

git -C $SunbirdDirectory fetch --depth 1 origin $SunbirdRevision
if ($LASTEXITCODE -ne 0) { throw "Could not fetch the pinned Sunbird revision." }

git -C $SunbirdDirectory checkout --detach $SunbirdRevision
if ($LASTEXITCODE -ne 0) { throw "Could not check out the pinned Sunbird revision." }

$PluginFolders = Get-ChildItem -Path $PSScriptRoot -Directory |
    Where-Object { Test-Path (Join-Path $_.FullName "Cargo.toml") } |
    Sort-Object Name |
    ForEach-Object { $_.FullName }

if ($PluginFolders.Count -ne 33) {
    throw "Expected 33 plugin crates, found $($PluginFolders.Count)."
}

$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$Manifest = Join-Path $SunbirdDirectory "Cargo.toml"
$Arguments = @(
    "run", "--quiet", "--release",
    "--manifest-path", $Manifest,
    "-p", "plugin-pack", "--"
) + $PluginFolders + @("--out", $OutputDirectory)

Push-Location $PSScriptRoot
try {
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Phoenix native plugin build failed with exit code $LASTEXITCODE."
    }
}
finally {
    Pop-Location
}

$Built = Get-ChildItem -Path $OutputDirectory -Filter "*.wasm" -File
Write-Host "Built $($Built.Count) Phoenix plugin components in $OutputDirectory"
