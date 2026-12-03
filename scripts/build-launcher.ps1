# Builds the launcher (launcher\Launcher.cs) into target\launcher\Foxhound.exe with the C# compiler of the
# .NET Framework that Windows 10 and 11 have; nothing to install.
#   .\scripts\build-launcher.ps1
#   .\scripts\build-launcher.ps1 -Package              also builds victory.exe (profile dist: fat LTO, CGU=1, target-cpu=native for this PC)
#   .\scripts\build-launcher.ps1 -Package -Portable    portable x86-64-v3 dist build
#   .\scripts\build-launcher.ps1 -Package -PgoProfile target\pgo-data\merged.profdata   PGO-guided dist build
param([switch]$Package, [switch]$Portable, [string]$PgoProfile, [string]$PackageDir)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) { throw "No $csc (the .NET Framework 4 compiler)." }
$out = if ($PackageDir) { Join-Path $PackageDir 'launcher-build' } else { Join-Path $repo 'target\launcher' }
New-Item -ItemType Directory -Force $out | Out-Null
$exe = Join-Path $out 'Foxhound.exe'
$ico = Join-Path $repo 'launcher\Foxhound.ico'
if (Test-Path $ico) {
    & $csc -nologo -target:winexe -platform:x64 -optimize+ "-win32icon:$ico" "-out:$exe" -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $repo 'launcher\Launcher.cs')
} else {
    & $csc -nologo -target:winexe -platform:x64 -optimize+ "-out:$exe" -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $repo 'launcher\Launcher.cs')
}
if ($LASTEXITCODE -ne 0) { throw 'the launcher did not compile' }
"built $exe"
if ($Package) {
    # The layer, built here so that no path of this PC is left in the program (the compiler writes source paths
    # into it for its error messages): into a target folder of its own, so the usual one keeps its build.
    # On this custom RTX 4060 Laptop / i7-13620H branch, target-cpu=native enables Raptor Lake scheduling plus
    # AVX2, FMA, BMI2, ADX, SHA, VAES, VPCLMULQDQ, GFNI and AVX-VNNI (and /arch:AVX2 for bundled mimalloc C code).
    $cpu = if ($Portable) { 'x86-64-v3' } else { 'native' }
    $flags = "--remap-path-prefix=$($env:USERPROFILE)=~ --remap-path-prefix=$repo=. -C target-cpu=$cpu"
    if ($PgoProfile) {
        $pgoPath = (Resolve-Path -LiteralPath $PgoProfile).Path
        $flags += " -C profile-use=$pgoPath"
        Write-Host "Using PGO profile: $pgoPath"
    }
    $env:RUSTFLAGS = $flags
    $prevCflags = $env:CFLAGS
    $prevTemp = $env:TEMP
    $prevTmp = $env:TMP
    $buildTemp = Join-Path $repo 'target\build-temp'
    New-Item -ItemType Directory -Force $buildTemp | Out-Null
    $env:TEMP = $buildTemp
    $env:TMP = $buildTemp
    if (-not $Portable) { $env:CFLAGS = '/arch:AVX2' }
    Push-Location $repo
    # (cargo writes its progress to the error stream: that must not end this script)
    $ErrorActionPreference = 'Continue'
    try { & cargo build --profile dist --locked -p victory --target-dir (Join-Path $repo 'target\dist'); $built = $LASTEXITCODE }
    finally {
        Pop-Location
        Remove-Item Env:RUSTFLAGS
        $env:TEMP = $prevTemp
        $env:TMP = $prevTmp
        if ($null -eq $prevCflags) { Remove-Item Env:CFLAGS -ErrorAction SilentlyContinue } else { $env:CFLAGS = $prevCflags }
        $ErrorActionPreference = 'Stop'
    }
    if ($built -ne 0) { throw 'the layer did not build' }
    $victory = Join-Path $repo 'target\dist\dist\victory.exe'
    $dir = if ($PackageDir) { $PackageDir } else { Join-Path $repo 'target\foxhound-windows-x64' }
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item $exe, $victory $dir
    Copy-Item (Join-Path $repo 'launcher\README.txt') $dir
    Copy-Item (Join-Path $repo 'LICENSE') $dir
    # Windows-10-Patch: the Agility SDK runtime beside victory.exe (see apps\victory\src\agility.rs)
    $agility = Join-Path $repo 'agility\D3D12'
    if (Test-Path $agility) { Copy-Item -Recurse $agility $dir }
    $zip = "$dir.zip"
    $packageFiles = Get-ChildItem -LiteralPath $dir | Where-Object Name -in 'Foxhound.exe','victory.exe','README.txt','LICENSE','D3D12'
    Compress-Archive -LiteralPath $packageFiles.FullName -DestinationPath $zip -Force
    $packageFiles + (Get-Item -LiteralPath $zip) | Where-Object { -not $_.PSIsContainer } | ForEach-Object {
        '{0,12:N0}  {1}  {2}' -f $_.Length, (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash, $_.Name
    }
}
