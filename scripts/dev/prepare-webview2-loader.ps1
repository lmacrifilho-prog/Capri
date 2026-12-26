[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("x64", "arm64")]
    [string]$Architecture,
    [Parameter(Mandatory = $true)]
    [string]$DestinationDirectory
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

# Pin the official Microsoft WebView2 SDK package. The loader is native and
# architecture-specific; never let an ARM64 DLL satisfy an x64 process (or vice versa).
$PackageId = "Microsoft.Web.WebView2"
$PackageVersion = "1.0.4443.33"
$PackageIdLower = $PackageId.ToLowerInvariant()
$PackageFile = "$PackageIdLower.$PackageVersion.nupkg"
$PackageBaseUri = "https://api.nuget.org/v3-flatcontainer/$PackageIdLower/$PackageVersion"
$PackageUri = "$PackageBaseUri/$PackageFile"
$PackageHashUri = "$PackageUri.sha512"
$PackageMetadataUri = "https://www.nuget.org/api/v2/Packages(Id='$PackageId',Version='$PackageVersion')"
$RuntimeArchitecture = if ($Architecture -eq "x64") { "win-x64" } else { "win-arm64" }
$ExpectedMachine = if ($Architecture -eq "x64") { [uint16]0x8664 } else { [uint16]0xAA64 }
$RelativeLoaderPath = "runtimes/$RuntimeArchitecture/native/WebView2Loader.dll"

function Get-PeMachine {
    param([Parameter(Mandatory = $true)][string]$Path)

    $stream = [System.IO.File]::OpenRead($Path)
    $reader = [System.IO.BinaryReader]::new($stream)
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) {
            throw "Arquivo não possui assinatura DOS/PE: $Path"
        }
        $stream.Position = 0x3C
        $peOffset = $reader.ReadInt32()
        if ($peOffset -lt 64 -or $peOffset -gt ($stream.Length - 6)) {
            throw "Cabeçalho PE inválido: $Path"
        }
        $stream.Position = $peOffset
        if ($reader.ReadUInt32() -ne 0x00004550) {
            throw "Assinatura PE inválida: $Path"
        }
        return [uint16]$reader.ReadUInt16()
    }
    finally {
        $reader.Dispose()
        $stream.Dispose()
    }
}

function Assert-MicrosoftSignedLoader {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][uint16]$Machine
    )

    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "WebView2Loader.dll não encontrado: $Path"
    }

    $actualMachine = Get-PeMachine -Path $Path
    if ($actualMachine -ne $Machine) {
        throw ("Arquitetura PE divergente em {0}. Esperada 0x{1:X4}; encontrada 0x{2:X4}." -f $Path, $Machine, $actualMachine)
    }

    $signature = Get-AuthenticodeSignature -FilePath $Path
    if ($signature.Status -ne [System.Management.Automation.SignatureStatus]::Valid) {
        throw ("Assinatura Authenticode inválida em {0}: {1}" -f $Path, $signature.Status)
    }
    if (-not $signature.SignerCertificate -or
        $signature.SignerCertificate.Subject -notmatch "O=Microsoft Corporation") {
        throw ("O signatário da DLL não é Microsoft Corporation: {0}" -f $signature.SignerCertificate.Subject)
    }
}

function Get-PublishedPackageHash {
    param(
        [Parameter(Mandatory = $true)][string]$FlatContainerHashUri,
        [Parameter(Mandatory = $true)][string]$MetadataUri,
        [Parameter(Mandatory = $true)][string]$ExpectedId,
        [Parameter(Mandatory = $true)][string]$ExpectedVersion,
        [Parameter(Mandatory = $true)][string]$CachePath
    )

    # Prefer the v3 flat-container hash file. Some package versions may be
    # downloadable while this companion blob is absent, so fall back to the
    # official nuget.org package metadata endpoint without bypassing verification.
    $flatHashDownloaded = $false
    try {
        Invoke-WebRequest -Uri $FlatContainerHashUri -OutFile $CachePath
        $flatHashDownloaded = $true
    }
    catch {
        Remove-Item -LiteralPath $CachePath -Force -ErrorAction SilentlyContinue
        Write-Warning "NuGet flat-container SHA-512 blob was unavailable; resolving the pinned package hash from nuget.org package metadata."
    }

    if ($flatHashDownloaded) {
        $hash = (Get-Content -LiteralPath $CachePath -Raw).Trim()
        if ([string]::IsNullOrWhiteSpace($hash)) {
            throw "NuGet retornou um SHA-512 vazio para o pacote."
        }
        return [pscustomobject]@{
            Hash = $hash
            PackageSize = $null
            Source = "v3-flat-container"
        }
    }

    $metadataResponse = Invoke-WebRequest -Uri $MetadataUri
    [xml]$metadataDocument = $metadataResponse.Content

    $idNodes = $metadataDocument.SelectNodes("//*[local-name()='Id']")
    $versionNodes = $metadataDocument.SelectNodes("//*[local-name()='Version']")
    $hashNodes = $metadataDocument.SelectNodes("//*[local-name()='PackageHash']")
    $algorithmNodes = $metadataDocument.SelectNodes("//*[local-name()='PackageHashAlgorithm']")
    $sizeNodes = $metadataDocument.SelectNodes("//*[local-name()='PackageSize']")

    if ($idNodes.Count -ne 1 -or $versionNodes.Count -ne 1 -or
        $hashNodes.Count -ne 1 -or $algorithmNodes.Count -ne 1 -or
        $sizeNodes.Count -ne 1) {
        throw "Metadados NuGet incompletos ou ambíguos para $ExpectedId $ExpectedVersion."
    }

    if ($idNodes[0].InnerText -ine $ExpectedId -or
        $versionNodes[0].InnerText -cne $ExpectedVersion) {
        throw "A identidade do pacote retornada pelo NuGet não corresponde à versão fixada."
    }

    if ($algorithmNodes[0].InnerText -cne "SHA512") {
        throw "O NuGet não publicou SHA512 para $ExpectedId $ExpectedVersion; algoritmo recebido: $($algorithmNodes[0].InnerText)."
    }

    $hash = $hashNodes[0].InnerText.Trim()
    if ([string]::IsNullOrWhiteSpace($hash)) {
        throw "NuGet retornou um SHA-512 vazio na metadata do pacote."
    }

    [long]$packageSize = 0
    $parsedSize = [long]::TryParse(
        $sizeNodes[0].InnerText,
        [System.Globalization.NumberStyles]::None,
        [System.Globalization.CultureInfo]::InvariantCulture,
        [ref]$packageSize
    )
    if (-not $parsedSize -or $packageSize -le 0) {
        throw "NuGet retornou um tamanho de pacote inválido para $ExpectedId $ExpectedVersion."
    }

    [System.IO.File]::WriteAllText($CachePath, $hash, [System.Text.Encoding]::ASCII)
    return [pscustomobject]@{
        Hash = $hash
        PackageSize = $packageSize
        Source = "nuget.org-package-metadata"
    }
}

$cacheRoot = if ($env:LOCALAPPDATA) {
    Join-Path $env:LOCALAPPDATA "Capri\build-cache\Microsoft.Web.WebView2\$PackageVersion"
} else {
    Join-Path ([System.IO.Path]::GetTempPath()) "Capri\Microsoft.Web.WebView2\$PackageVersion"
}
$packagePath = Join-Path $cacheRoot $PackageFile
$hashPath = "$packagePath.sha512"
$zipPath = Join-Path $cacheRoot "$PackageIdLower.$PackageVersion.zip"
$extractRoot = Join-Path $cacheRoot "package"
$sourceDll = Join-Path $extractRoot ($RelativeLoaderPath -replace "/", [string][System.IO.Path]::DirectorySeparatorChar)
$destination = [System.IO.Path]::GetFullPath($DestinationDirectory)
$destinationDll = Join-Path $destination "WebView2Loader.dll"

New-Item -ItemType Directory -Path $cacheRoot -Force | Out-Null
New-Item -ItemType Directory -Path $destination -Force | Out-Null

if (-not (Test-Path -LiteralPath $packagePath -PathType Leaf)) {
    Write-Host "Downloading pinned Microsoft.Web.WebView2 $PackageVersion ($RuntimeArchitecture)."
    Invoke-WebRequest -Uri $PackageUri -OutFile $packagePath
}

if (-not (Test-Path -LiteralPath $hashPath -PathType Leaf)) {
    $hashMetadata = Get-PublishedPackageHash -FlatContainerHashUri $PackageHashUri -MetadataUri $PackageMetadataUri -ExpectedId $PackageId -ExpectedVersion $PackageVersion -CachePath $hashPath
} else {
    $hashMetadata = [pscustomobject]@{
        Hash = (Get-Content -LiteralPath $hashPath -Raw).Trim()
        PackageSize = $null
        Source = "verified-cache"
    }
}

$publishedHash = $hashMetadata.Hash
try {
    $publishedHashBytes = [Convert]::FromBase64String($publishedHash)
}
catch {
    throw "NuGet retornou um SHA-512 inválido para $PackageFile."
}
if ($publishedHashBytes.Length -ne 64) {
    throw "O SHA-512 publicado pelo NuGet não tem 64 bytes."
}

$packageBytes = [System.IO.File]::ReadAllBytes($packagePath)
if ($null -ne $hashMetadata.PackageSize -and
    $packageBytes.LongLength -ne $hashMetadata.PackageSize) {
    throw "O tamanho do pacote baixado diverge da metadata publicada pelo NuGet."
}
$actualHashBytes = [System.Security.Cryptography.SHA512]::HashData($packageBytes)
$actualHash = [Convert]::ToBase64String($actualHashBytes)
if ($actualHash -cne $publishedHash) {
    Remove-Item -LiteralPath $packagePath, $hashPath -Force -ErrorAction SilentlyContinue
    throw "SHA-512 do pacote NuGet não corresponde ao hash publicado pelo feed."
}

Write-Host ("Package SHA-512 verified using {0}." -f $hashMetadata.Source)

if (-not (Test-Path -LiteralPath $sourceDll -PathType Leaf)) {
    if (Test-Path -LiteralPath $extractRoot) {
        Remove-Item -LiteralPath $extractRoot -Recurse -Force
    }
    New-Item -ItemType Directory -Path $extractRoot -Force | Out-Null
    Copy-Item -LiteralPath $packagePath -Destination $zipPath -Force
    Expand-Archive -LiteralPath $zipPath -DestinationPath $extractRoot -Force
}

Assert-MicrosoftSignedLoader -Path $sourceDll -Machine $ExpectedMachine
Copy-Item -LiteralPath $sourceDll -Destination $destinationDll -Force
Assert-MicrosoftSignedLoader -Path $destinationDll -Machine $ExpectedMachine

$sha256 = (Get-FileHash -LiteralPath $destinationDll -Algorithm SHA256).Hash
Write-Host ("PASS: WebView2Loader.dll {0} ({1}) staged beside the executable." -f $PackageVersion, $Architecture)
Write-Host ("Path: {0}" -f $destinationDll)
Write-Host ("SHA256: {0}" -f $sha256)
