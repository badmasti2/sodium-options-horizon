# Windows x64, after a launcher build for the pinned nightly.
param(
    [Parameter(Mandatory)] [ValidatePattern('^native-[0-9a-f]{7}-[0-9a-f]+$')] [string]$Version,
    [string]$LauncherHome = (Join-Path $env:APPDATA 'horizon-launcher')
)
$ErrorActionPreference = 'Stop'
$native = Join-Path $LauncherHome "versions/$Version"
$metadata = Get-Content -Raw -LiteralPath "$native/native-mods.json" | ConvertFrom-Json
$manifest = Get-Content -Raw -LiteralPath "$PSScriptRoot/horizon-mod.toml"
$pin = [regex]::Match($manifest, '(?m)^horizon = "([a-f0-9]{40})"').Groups[1].Value
if (!$pin -or $metadata.horizon -ne $pin -or 'sodium_options' -notin $metadata.mods.id) {
    throw 'Expected a Sodium Options build for the Horizon revision in horizon-mod.toml.'
}
$rust = Join-Path $LauncherHome 'rust/1.99.1-x86_64-pc-windows-gnu'
$sdk = Join-Path $LauncherHome 'native/prebuilt-package'
$target = Get-ChildItem -LiteralPath "$LauncherHome/native/prebuilt-build" -Directory -Filter '66610a21ef0f-*' | Select-Object -First 1
if (!$target) {throw 'Build the mod with the pinned launcher first.'}
$deps = Join-Path $target.FullName 'target/x86_64-pc-windows-gnu/release/deps'
$hostDeps = Join-Path $target.FullName 'target/release/deps'
$oldPath = $env:Path
$testHome = Join-Path $PSScriptRoot ('dist/test-' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($testHome) | Out-Null
$prev = @{}
foreach ($key in 'HORIZON_HOME','HORIZON_LAUNCHER_HOME','USERPROFILE','HOME') {
    $prev[$key] = [Environment]::GetEnvironmentVariable($key)
}
function Invoke-SodiumTests($suite,$source,$libraries) {
    $exe = Join-Path $testHome "$suite.exe"
    $flags = @('--test','--edition','2024','-C','prefer-dynamic','--cap-lints','allow',
        '-L',"dependency=$sdk/deps",'-L',"dependency=$sdk/host",'-L',"native=$sdk/native",
        '-L',"dependency=$deps",'-L',"dependency=$hostDeps",'--crate-name',$suite,
        '--extern',"mod_api=$sdk/deps/mod_api.dll",'--extern',"mod_vocab=$sdk/deps/mod_vocab.dll")
    foreach ($name in $libraries) {
        $lib = if ($name -eq 'yacl') {'zoomify_yacl'} else {$name}
        $file = Get-ChildItem -LiteralPath $deps -Filter "lib$lib-*.rlib" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
        if (!$file) {throw "Missing dependency $lib"}
        $flags += @('--extern',"$name=$($file.FullName)")
    }
    & "$rust/bin/rustc.exe" @flags -o $exe "$PSScriptRoot/$source"
    if ($LASTEXITCODE) {throw "Could not compile $suite"}
    & $exe --test-threads 1
    if ($LASTEXITCODE) {throw "$suite failed"}
}
Push-Location $testHome
try {
    $env:Path = "$rust/mingw64/bin;$rust/bin;$native;$oldPath"
    foreach ($key in $prev.Keys) {[Environment]::SetEnvironmentVariable($key,$testHome)}
    Invoke-SodiumTests sodium_options src/lib.rs @('yacl','voicechat_engine','serde','serde_json','glam')
    Invoke-SodiumTests voicechat_engine src/engine/src/lib.rs @('aes_gcm','opurs','getrandom','cpal','windows_sys','ipconfig')
} finally {
    Pop-Location
    foreach ($key in $prev.Keys) {[Environment]::SetEnvironmentVariable($key,$prev[$key])}
    $env:Path=$oldPath
}
