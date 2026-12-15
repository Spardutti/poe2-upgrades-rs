# Windows twin of setup-pob.sh. Run it from a Visual Studio developer shell, so cl.exe is found.
$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true

$PobTag = "v0.26.0"
$LuajitCommit = "2460b3ff93a1c955de3d62cfc825de7d68dc272e"

$Vendor = Join-Path $PSScriptRoot "..\vendor"
$Pob = Join-Path $Vendor "PathOfBuilding-PoE2"
$Luajit = Join-Path $Vendor "luajit"
$Utf8 = Join-Path $Vendor "lua-utf8"

New-Item -ItemType Directory -Force $Vendor, $Utf8 | Out-Null

if (-not (Test-Path $Pob)) {
    git -c advice.detachedHead=false clone --depth 1 --branch $PobTag https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2 $Pob
}

if (-not (Test-Path $Luajit)) {
    git clone https://github.com/LuaJIT/LuaJIT $Luajit
}
git -C $Luajit -c advice.detachedHead=false checkout --quiet $LuajitCommit
Push-Location (Join-Path $Luajit "src")
try { cmd /c msvcbuild.bat } finally { Pop-Location }

# PoB's Windows release already ships a lua-utf8 built against LuaJIT's lua51.dll.
Copy-Item (Join-Path $Pob "runtime\lua-utf8.dll") $Utf8
# LuaJIT and lua-utf8 need the VC++ runtime, which a fresh Windows may lack.
Copy-Item (Join-Path $Pob "runtime\vcruntime140.dll"), (Join-Path $Pob "runtime\vcruntime140_1.dll") (Join-Path $Luajit "src")

Write-Host "PoB $PobTag ready in $Vendor"
