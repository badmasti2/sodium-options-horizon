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
$exe = Join-Path $PSScriptRoot 'dist/tests.exe'
[IO.Directory]::CreateDirectory((Split-Path $exe)) | Out-Null
$oldPath = $env:Path
try {
    $env:Path = "$rust\mingw64\bin;$rust\bin;$native;$oldPath"
    $compilerArgs = @(
        '--test', '--edition', '2024', '-C', 'prefer-dynamic',
        '-L', "dependency=$sdk\deps", '-L', "dependency=$sdk\host", '-L', "native=$sdk\native",
        '--crate-name', 'sodium_options', '--extern', "mod_api=$sdk\deps\mod_api.dll",
        '--extern', "mod_vocab=$sdk\deps\mod_vocab.dll", '-o', $exe, "$PSScriptRoot\src\lib.rs"
    )
    & "$rust\bin\rustc.exe" @compilerArgs
    if ($LASTEXITCODE) { throw 'Test compilation failed.' }
    & $exe --test-threads 1
    if ($LASTEXITCODE) { throw 'Test failure.' }
} finally {
    $env:Path = $oldPath
}
