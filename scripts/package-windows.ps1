# Makes the installer, the portable copy and their checksums out of a built Mystify.exe.
# -ExePath defaults to the normal release build. Pass the Windows-7 target's binary and a
# -Tag of "Win7" to package that variant instead, into the same dist folder.
param(
    [string]$ExePath = "target/release/Mystify.exe",
    [string]$Tag = ""
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = (Select-String '^version = "([^"]+)"' "$root/Cargo.toml").Matches[0].Groups[1].Value
$suffix = if ($Tag) { "-$Tag" } else { "" }
$out = New-Item -ItemType Directory -Force -Path "$root/dist/windows"
$portable = Join-Path $out "Mystify-$version$suffix-Portable.exe"
$setup = Join-Path $out "Mystify-$version$suffix-Setup.exe"
Copy-Item (Join-Path $root $ExePath) $portable -Force
Copy-Item $portable $setup -Force
# The app opens as its own installer when it ends with this. See crates/mystify/src/setup/install.rs.
[IO.File]::AppendAllText($setup, 'Mystify.Setup.v1', [Text.Encoding]::ASCII)
$toSum = @($setup, $portable)
if (-not $Tag) {
    # Keep the previous filename alongside Mystify so older Stopify installs can upgrade in-app.
    $legacyPortable = Join-Path $out "Stopify-$version-Portable.exe"
    Copy-Item $portable $legacyPortable -Force
    $toSum += $legacyPortable
}
$sumsFile = Join-Path $out 'SHA256SUMS.txt'
$existing = if (Test-Path $sumsFile) { Get-Content $sumsFile } else { @() }
$new = Get-Item $toSum | ForEach-Object {
    "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)"
}
[IO.File]::WriteAllText($sumsFile, (($existing + $new) -join "`n") + "`n")
Get-ChildItem $out
