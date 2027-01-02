[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$PinnedRust = "1.100.1"
$Target = "x86_64-pc-windows-msvc"
$ExpectedMsvcToolset = "14.44.35207"
$ExpectedSdk = "10.0.26100.0"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$SmokeRoot = Join-Path $RepoRoot "tooling\toolchain-smoke"

if ([System.Environment]::OSVersion.Platform -ne [System.PlatformID]::Win32NT) {
    throw "Este validador deve ser executado no Windows."
}

function Invoke-CheckedNative {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][string[]]$Arguments
    )
    Write-Host ""
    Write-Host ("> " + $FilePath + " " + ($Arguments -join " "))
    & $FilePath @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Comando falhou com exit code $LASTEXITCODE : $FilePath"
    }
}

$os = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
Write-Host "=== Capri Windows build environment ==="
Write-Host ("OS: {0}; DisplayVersion: {1}; Build: {2}; Edition: {3}" -f $os.ProductName, $os.DisplayVersion, $os.CurrentBuildNumber, $os.EditionID)
Write-Host ("PROCESSOR_ARCHITECTURE: {0}" -f $env:PROCESSOR_ARCHITECTURE)
Write-Host ("CI: {0}; ImageOS: {1}; ImageVersion: {2}" -f $env:CI, $env:ImageOS, $env:ImageVersion)

$rustup = Get-Command rustup -ErrorAction Stop
$rustc = Get-Command rustc -ErrorAction Stop
$cargo = Get-Command cargo -ErrorAction Stop
Write-Host ("rustup: {0}" -f $rustup.Source)

$rustcInfo = & $rustc.Source "+$PinnedRust" -vV
if ($LASTEXITCODE -ne 0) { throw "rustc +$PinnedRust -vV falhou." }
$rustcText = $rustcInfo -join [System.Environment]::NewLine
if ($rustcText -notmatch ("release: " + [regex]::Escape($PinnedRust))) {
    throw "Toolchain Rust divergente. Esperado $PinnedRust."
}
if ($rustcText -notmatch ("host: " + [regex]::Escape($Target))) {
    throw "Host Rust divergente. Esperado $Target."
}
Write-Host $rustcText

$cargoInfo = & $cargo.Source "+$PinnedRust" --version
if ($LASTEXITCODE -ne 0 -or $cargoInfo -notmatch [regex]::Escape($PinnedRust)) {
    throw "Cargo não corresponde ao Rust fixado $PinnedRust."
}
Write-Host $cargoInfo

$installedTargets = & $rustup.Source target list --installed --toolchain $PinnedRust
if ($LASTEXITCODE -ne 0 -or $installedTargets -notcontains $Target) {
    throw "Target Rust ausente: $Target."
}

$PinnedToolchain = "$PinnedRust-$Target"
$installedComponents = & $rustup.Source component list --installed --toolchain $PinnedToolchain
if ($LASTEXITCODE -ne 0) { throw "Não foi possível consultar componentes da toolchain $PinnedToolchain." }
foreach ($component in @("rustfmt", "clippy")) {
    if (-not ($installedComponents | Where-Object { $_ -match ("^" + [regex]::Escape($component) + "-") })) {
        throw "Componente Rust ausente: $component."
    }
}

$programFilesX86 = [System.Environment]::GetEnvironmentVariable("ProgramFiles(x86)")
$vswhereCandidates = @(
    (Join-Path $programFilesX86 "Microsoft Visual Studio\Installer\vswhere.exe"),
    (Join-Path $env:ProgramFiles "Microsoft Visual Studio\Installer\vswhere.exe")
)
$vswhere = $vswhereCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $vswhere) { throw "vswhere.exe não encontrado. Instale Visual Studio Build Tools 2022 com C++ x64/x64." }

$vsInstall = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if ($LASTEXITCODE -ne 0 -or -not $vsInstall -or -not (Test-Path $vsInstall)) {
    throw "Instalação Visual Studio com MSVC x64/x64 não encontrada."
}

$vsVersion = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationVersion
Write-Host ("Visual Studio installation: {0} ({1})" -f $vsInstall, $vsVersion)

$msvcRoot = Join-Path $vsInstall "VC\Tools\MSVC"
$msvcVersionPath = Join-Path $msvcRoot $ExpectedMsvcToolset
if (-not (Test-Path $msvcVersionPath)) {
    $found = if (Test-Path $msvcRoot) { (Get-ChildItem $msvcRoot -Directory | Select-Object -ExpandProperty Name) -join ", " } else { "(diretório ausente)" }
    throw "MSVC toolset $ExpectedMsvcToolset ausente. Encontrado: $found"
}

$sdkRoot = Join-Path $programFilesX86 "Windows Kits\10"
$sdkInclude = Join-Path $sdkRoot "Include\$ExpectedSdk"
$sdkLib = Join-Path $sdkRoot "Lib\$ExpectedSdk"
if (-not (Test-Path (Join-Path $sdkInclude "um\Windows.h"))) {
    throw "Windows SDK headers $ExpectedSdk ausentes em $sdkInclude."
}
if (-not (Test-Path (Join-Path $sdkLib "um\x64\kernel32.lib"))) {
    throw "Windows SDK x64 libraries $ExpectedSdk ausentes em $sdkLib."
}

$vsDevCmd = Join-Path $vsInstall "Common7\Tools\VsDevCmd.bat"
if (-not (Test-Path $vsDevCmd)) { throw "VsDevCmd.bat não encontrado: $vsDevCmd" }
$devCommand = 'call "{0}" -no_logo -arch=x64 -host_arch=x64 && set' -f $vsDevCmd
$environmentLines = & $env:ComSpec /d /s /c $devCommand
if ($LASTEXITCODE -ne 0) { throw "VsDevCmd.bat falhou ao preparar o ambiente MSVC." }

foreach ($line in $environmentLines) {
    $separator = $line.IndexOf("=")
    if ($separator -le 0) { continue }
    $name = $line.Substring(0, $separator)
    if ($name -match "^[A-Za-z_][A-Za-z0-9_]*$") {
        [System.Environment]::SetEnvironmentVariable($name, $line.Substring($separator + 1), "Process")
    }
}

if ($env:VCToolsVersion -notmatch ("^" + [regex]::Escape($ExpectedMsvcToolset) + "\\?$")) {
    throw "VsDevCmd selecionou VCToolsVersion '$env:VCToolsVersion'; esperado $ExpectedMsvcToolset."
}
if ($env:WindowsSDKVersion -notmatch ("^" + [regex]::Escape($ExpectedSdk) + "\\?$")) {
    throw "VsDevCmd selecionou WindowsSDKVersion '$env:WindowsSDKVersion'; esperado $ExpectedSdk."
}

$cl = Get-Command cl.exe -ErrorAction Stop
$linker = Get-Command link.exe -ErrorAction Stop
Write-Host ("MSVC compiler: {0}" -f $cl.Source)
Write-Host ("MSVC linker: {0}" -f $linker.Source)
Write-Host ("MSVC toolset: {0}" -f $env:VCToolsVersion)
Write-Host ("Windows SDK: {0}" -f $env:WindowsSDKVersion)

$ignoreChecks = @(".env", ".env.local", ".secrets/sample-token", "target/sample.exe", "tooling/toolchain-smoke/target/sample.exe")
foreach ($candidate in $ignoreChecks) {
    & git -C $RepoRoot check-ignore --quiet --no-index -- $candidate
    if ($LASTEXITCODE -ne 0) {
        throw ".gitignore não está protegendo o caminho '$candidate'."
    }
}

$tracked = & git -C $RepoRoot ls-files
if ($LASTEXITCODE -ne 0) { throw "Não foi possível inspecionar os arquivos versionados." }
$unsafeTracked = $tracked | Where-Object {
    (($_ -match '(^|/)\.env($|\.)') -and ($_ -notmatch '(^|/)\.env(\..+)?\.example$')) -or
    $_ -match '(^|/)\.secrets(/|$)' -or
    $_ -match '\.(pfx|p12|key|pem)$'
}
if ($unsafeTracked) {
    throw ("Possíveis arquivos locais sensíveis versionados: " + ($unsafeTracked -join ", "))
}

$workspaceLock = Join-Path $RepoRoot "Cargo.lock"
if (-not (Test-Path $workspaceLock)) {
    throw "Cargo.lock do workspace ausente. Gere-o com cargo +$PinnedRust generate-lockfile e versione-o."
}

Push-Location $SmokeRoot
try {
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "fmt", "--all", "--", "--check")
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "clippy", "--locked", "--all-targets", "--", "-D", "warnings")
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "test", "--locked", "--target", $Target)
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "build", "--release", "--locked", "--target", $Target)
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "run", "--release", "--locked", "--target", $Target)
}
finally {
    Pop-Location
}

Push-Location $RepoRoot
try {
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "fmt", "--all", "--", "--check")
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "tree", "--workspace", "--locked", "--target", $Target, "--prefix", "none")

    $architectureBoundaryScript = Join-Path $RepoRoot "scripts\dev\test-architecture-boundaries.ps1"
    if (-not (Test-Path -LiteralPath $architectureBoundaryScript -PathType Leaf)) {
        throw "Validador de fronteiras arquiteturais ausente: $architectureBoundaryScript"
    }
    & $architectureBoundaryScript -CargoPath $cargo.Source -RustToolchain $PinnedRust -Target $Target -RepoRoot $RepoRoot
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "clippy", "--workspace", "--all-targets", "--locked", "--target", $Target, "--", "-D", "warnings")
    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "test", "--workspace", "--all-targets", "--locked", "--target", $Target)

    $realOllamaSmoke = Join-Path $RepoRoot "scripts\dev\test-ollama-real.ps1"
    if (-not (Test-Path -LiteralPath $realOllamaSmoke -PathType Leaf)) {
        throw "Smoke de integração real com Ollama ausente: $realOllamaSmoke"
    }
    & $realOllamaSmoke -CargoPath $cargo.Source -RustToolchain $PinnedRust -Target $Target

    Invoke-CheckedNative -FilePath $cargo.Source -Arguments @("+$PinnedRust", "build", "--workspace", "--release", "--locked", "--target", $Target)

    $desktopExecutable = Join-Path $RepoRoot ("target\{0}\release\capri.exe" -f $Target)
    $windowSmokeScript = Join-Path $RepoRoot "scripts\dev\test-window-lifecycle.ps1"
    if (-not (Test-Path $desktopExecutable)) {
        throw "Binário desktop Capri não encontrado: $desktopExecutable"
    }
    if (-not (Test-Path $windowSmokeScript)) {
        throw "Smoke test de janela nativa não encontrado: $windowSmokeScript"
    }
    $previousWgcPolicy = [Environment]::GetEnvironmentVariable("CAPRI_CI_EXPECT_WGC_UNSUPPORTED", "Process")
    $server2022WgcCapabilityProbe = (
        $os.ProductName -eq "Windows Server 2022 Datacenter" -and
        $os.CurrentBuildNumber -eq "20348" -and
        $env:ImageOS -eq "win22"
    )
    try {
        # This hosted Server 2022 image can report GraphicsCaptureSession.IsSupported() = false.
        # Accept only that explicit capability result here; the interactive Windows 11 job
        # does not set this policy and must produce a real live BGRA frame.
        if ($server2022WgcCapabilityProbe) {
            [Environment]::SetEnvironmentVariable("CAPRI_CI_EXPECT_WGC_UNSUPPORTED", "1", "Process")
            Write-Host "WGC policy: accept explicit Unsupported on the verified Windows Server 2022 runner; Windows 11 live capture remains required."
        }
        else {
            [Environment]::SetEnvironmentVariable("CAPRI_CI_EXPECT_WGC_UNSUPPORTED", $null, "Process")
        }
        & $windowSmokeScript -ExecutablePath $desktopExecutable -UiaReadOnlySmoke -CargoPath $cargo.Source -RustToolchain $PinnedRust -Target $Target
    }
    finally {
        [Environment]::SetEnvironmentVariable("CAPRI_CI_EXPECT_WGC_UNSUPPORTED", $previousWgcPolicy, "Process")
    }
}
finally {
    Pop-Location
}

Write-Host ""
Write-Host "PASS: toolchain, MSVC, SDK, secrets, smoke crate e workspace Capri."
