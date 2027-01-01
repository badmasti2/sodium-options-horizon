# Assemble an isolated Windows x64 client from the user's existing native runtime.
param([string]$LauncherHome = (Join-Path $env:APPDATA 'horizon-launcher'))
$ErrorActionPreference = 'Stop'
$manifest = Get-Content -LiteralPath "$PSScriptRoot/native-mods.json" -Raw | ConvertFrom-Json
$base = Join-Path $LauncherHome "versions/$($manifest.base)"
$runtime = Join-Path $LauncherHome "native/prebuilt/$($manifest.horizon)-$($manifest.rust_target)/runtime"
$rust = Join-Path $LauncherHome "rust/$($manifest.rust)-$($manifest.rust_target)"
$paths = @("$runtime/bin", "$runtime/deps", "$rust/bin", "$rust/mingw64/bin", $base)
$paths += @(Get-ChildItem -LiteralPath "$LauncherHome/versions" -Directory -Filter 'native-0632bb9-*' |
    Select-Object -ExpandProperty FullName)
$client = Join-Path $PSScriptRoot 'client'
if (Test-Path -LiteralPath $client) { throw 'Use a fresh extraction. The client directory already exists.' }
$copies = @{}
$hashes = Get-Content -Raw -LiteralPath "$PSScriptRoot/runtime.json" | ConvertFrom-Json
foreach ($item in $hashes.PSObject.Properties) {
    $name = $item.Name
    if ($name -notmatch '^[A-Za-z0-9_.-]+\.(dll|exe|wasm)$') { throw 'Invalid runtime file name.' }
    foreach ($path in $paths) {
        $file = Join-Path $path $name
        if ((Test-Path -LiteralPath $file -PathType Leaf) -and
            (Get-FileHash -LiteralPath $file).Hash -eq $item.Value) {
            $copies[$name] = $file
            break
        }
    }
    if (!$copies.ContainsKey($name)) {
        throw "Missing matching $name. Prepare $($manifest.base) with the native runtime or use the launcher .hmod."
    }
}
foreach ($lib in $manifest.libraries) {
    if ($lib.file -notin 'sodium_options.dll','horizon_patch.dll') { throw 'Unexpected native library.' }
    $file = Join-Path $PSScriptRoot $lib.file
    if ((Get-FileHash -LiteralPath $file).Hash -ne $lib.sha256) { throw "$file failed verification." }
    $copies[$lib.file] = $file
}
New-Item -ItemType Directory -Path $client | Out-Null
foreach ($file in $copies.Values) { Copy-Item -LiteralPath $file -Destination $client }
Copy-Item -LiteralPath "$PSScriptRoot/native-mods.json","$PSScriptRoot/horizon-native-mods" -Destination $client -Recurse
Write-Output "Prepared a standalone client in $client. No game was started."
