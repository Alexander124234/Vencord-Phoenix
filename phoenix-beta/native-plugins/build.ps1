param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot "dist")
)

$ErrorActionPreference = "Stop"
$SunbirdRevision = "845094a992bf85e1c770d7ac5abdb2f1b6c977e2"
$SunbirdDirectory = Join-Path $env:LOCALAPPDATA "VencordPhoenix\sunbird-845094a"
$BinaryenVersion = "134.a"
$BinaryenDirectory = Join-Path $env:LOCALAPPDATA "VencordPhoenix\binaryen-version_$BinaryenVersion"
$BinaryenAsset = "binaryen-version_$BinaryenVersion-x86_64-windows.tar.gz"
$BinaryenBaseUrl = "https://github.com/WebAssembly/binaryen/releases/download/version_$BinaryenVersion"

foreach ($tool in @("git", "cargo", "tar.exe")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Required command '$tool' was not found on PATH."
    }
}

$WasmOpt = $null
$ExistingWasmOpt = Get-Command "wasm-opt" -ErrorAction SilentlyContinue
if ($ExistingWasmOpt) {
    $ExistingHelp = (& $ExistingWasmOpt.Source --help 2>&1 | Out-String)
    if ($ExistingHelp -match "--enable-bulk-memory-opt") {
        $WasmOpt = $ExistingWasmOpt.Source
    }
}

if (-not $WasmOpt) {
    $InstalledWasmOpt = Get-ChildItem -Path $BinaryenDirectory -Filter "wasm-opt.exe" -File -Recurse -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if (-not $InstalledWasmOpt) {
        $Parent = Split-Path $BinaryenDirectory
        New-Item -ItemType Directory -Force -Path $Parent | Out-Null
        $ArchivePath = Join-Path $env:TEMP $BinaryenAsset
        $ChecksumPath = "$ArchivePath.sha256"
        Invoke-WebRequest -Uri "$BinaryenBaseUrl/$BinaryenAsset" -OutFile $ArchivePath
        Invoke-WebRequest -Uri "$BinaryenBaseUrl/$BinaryenAsset.sha256" -OutFile $ChecksumPath
        $ExpectedHash = ((Get-Content $ChecksumPath -Raw).Trim() -split "\s+")[0].ToLowerInvariant()
        $ActualHash = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($ActualHash -ne $ExpectedHash) {
            throw "Binaryen archive checksum mismatch. Expected $ExpectedHash, got $ActualHash."
        }
        New-Item -ItemType Directory -Force -Path $BinaryenDirectory | Out-Null
        & tar.exe -xzf $ArchivePath -C $BinaryenDirectory
        if ($LASTEXITCODE -ne 0) { throw "Could not extract the verified Binaryen archive." }
        $InstalledWasmOpt = Get-ChildItem -Path $BinaryenDirectory -Filter "wasm-opt.exe" -File -Recurse |
            Select-Object -First 1
    }
    if (-not $InstalledWasmOpt) {
        throw "The Binaryen archive did not contain wasm-opt.exe."
    }
    $WasmOpt = $InstalledWasmOpt.FullName
}

$OptimizerHelp = (& $WasmOpt --help 2>&1 | Out-String)
if ($OptimizerHelp -notmatch "--enable-bulk-memory-opt") {
    throw "The selected wasm-opt is too old. Binaryen 121 or later is required."
}
$env:WASM_OPT = $WasmOpt
Write-Host "Using $(& $WasmOpt --version) at $WasmOpt"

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
if ($Built.Count -ne 33) {
    throw "Expected 33 packaged Phoenix components, but found $($Built.Count)."
}
Write-Host "Built $($Built.Count) Phoenix plugin components in $OutputDirectory"
