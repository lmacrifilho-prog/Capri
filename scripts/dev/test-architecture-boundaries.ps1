[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$CargoPath,
    [Parameter(Mandatory = $true)]
    [string]$RustToolchain,
    [Parameter(Mandatory = $true)]
    [string]$Target,
    [Parameter(Mandatory = $true)]
    [string]$RepoRoot
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path

function Get-PackageTree {
    param([Parameter(Mandatory = $true)][string]$PackageName)

    Write-Host ("> cargo +{0} tree --locked --target {1} --package {2} --prefix none" -f $RustToolchain, $Target, $PackageName)
    $output = & $CargoPath "+$RustToolchain" tree --locked --target $Target --package $PackageName --prefix none
    if ($LASTEXITCODE -ne 0) {
        throw ("Não foi possível obter a árvore de dependências de {0}." -f $PackageName)
    }
    return @($output)
}

Push-Location $RepoRoot
try {
    foreach ($package in @("capri-domain", "capri-application", "capri-infrastructure")) {
        $tree = Get-PackageTree -PackageName $package
        $treeText = $tree -join [Environment]::NewLine

        if ($treeText -match '(?m)^gpui(?:_platform)?\s+v') {
            throw ("Violação arquitetural: {0} depende de GPUI." -f $package)
        }
        if ($package -eq "capri-domain" -and $treeText -match '(?m)^capri-(?:application|infrastructure)\s+v') {
            throw "Violação arquitetural: Domain depende de Application ou Infrastructure."
        }
        if ($package -eq "capri-application" -and $treeText -notmatch '(?m)^capri-domain\s+v') {
            throw "Violação arquitetural: Application não referencia capri-domain."
        }
        if ($package -eq "capri-application" -and $treeText -match '(?m)^capri-infrastructure\s+v') {
            throw "Violação arquitetural: Application não pode depender de Infrastructure."
        }
        if ($package -eq "capri-infrastructure" -and $treeText -match '(?m)^capri-desktop\s+v') {
            throw "Violação arquitetural: Infrastructure não pode depender de Desktop."
        }

        Write-Host ("PASS: {0} respeita a direção arquitetural de dependências." -f $package)
    }

    $desktopTree = (Get-PackageTree -PackageName "capri-desktop") -join [Environment]::NewLine
    foreach ($required in @("gpui", "gpui_platform", "capri-application")) {
        if ($desktopTree -notmatch ("(?m)^" + [regex]::Escape($required) + "\s+v")) {
            throw ("A camada Desktop não declara a dependência esperada: {0}." -f $required)
        }
    }
    Write-Host "PASS: GPUI e Application permanecem na composição Desktop."

    $presentationPath = Join-Path $RepoRoot "apps\capri-desktop\src\lib.rs"
    if (-not (Test-Path -LiteralPath $presentationPath -PathType Leaf)) {
        throw "View raiz da apresentação ausente: $presentationPath"
    }
    $presentationSource = Get-Content -LiteralPath $presentationPath -Raw
    $forbiddenViewReferences = @(
        '(?m)\bcapri_domain::',
        '(?m)\bcapri_infrastructure::',
        '(?m)\bstd::(?:fs|io|net|process)::',
        '(?m)\b(?:reqwest|ureq|hyper)::',
        '(?m)\btokio::(?:fs|net|process)::'
    )
    foreach ($pattern in $forbiddenViewReferences) {
        if ($presentationSource -match $pattern) {
            throw ("Violação arquitetural: a view referencia diretamente Domain/Infrastructure ou executa I/O/rede/processos: {0}" -f $pattern)
        }
    }
    Write-Host "PASS: a view não importa Domain/Infrastructure nem executa I/O/rede/processos diretamente."

    $computerUseSources = @(
        "crates\capri-domain\src\computer_use.rs",
        "crates\capri-application\src\computer_use.rs",
        "crates\capri-infrastructure\src\windows_uia_observation.rs",
        "apps\capri-desktop\src\main.rs"
    )
    $forbiddenComputerUsePatterns = @(
        '\buiautomation::inputs\b',
        '\bwindows::Win32::UI::Input\b',
        '\b(?:Invoke|Value|Toggle|SelectionItem|ExpandCollapse|RangeValue|Transform|Scroll|Window)Pattern\b',
        '\.(?:click|double_click|right_click|send_keys|set_value|set_focus|invoke|toggle|select|expand|collapse)\s*\(',
        '\b(?:SendInput|mouse_event|keybd_event|SetCursorPos|SendMessage(?:Timeout)?|PostMessage|SetWindowPos|ShowWindow|SetForegroundWindow)\s*\(',
        '\b(?:OpenClipboard|GetClipboardData|SetClipboardData|EmptyClipboard|CloseClipboard)\s*\('
    )
    foreach ($relativePath in $computerUseSources) {
        $sourcePath = Join-Path $RepoRoot $relativePath
        if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
            throw ("Computer Use source ausente: {0}." -f $relativePath)
        }
        $source = Get-Content -LiteralPath $sourcePath -Raw
        $source = [regex]::Replace($source, '(?s)/\*.*?\*/', '')
        $source = [regex]::Replace($source, '(?m)^\s*//.*
        "crates\capri-domain\src\lib.rs",
        "crates\capri-application\src\lib.rs",
        "crates\capri-infrastructure\src\lib.rs",
        "apps\capri-desktop\src\lib.rs",
        "apps\capri-desktop\src\main.rs"
    )
    foreach ($relativePath in $unsafeRoots) {
        $sourcePath = Join-Path $RepoRoot $relativePath
        if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
            throw ("Raiz de crate ausente: {0}." -f $relativePath)
        }
        $source = Get-Content -LiteralPath $sourcePath -Raw
        if ($source -notmatch '(?m)^#!\[forbid\(unsafe_code\)\]') {
            throw ("A raiz {0} não proíbe unsafe_code." -f $relativePath)
        }
    }
    Write-Host "PASS: todos os crates Capri proíbem unsafe_code."
}
finally {
    Pop-Location
}
, '')
        foreach ($pattern in $forbiddenComputerUsePatterns) {
            if ($source -match $pattern) {
                throw ("Violação read-only em {0}: padrão mutável encontrado: {1}" -f $relativePath, $pattern)
            }
        }
    }
    Write-Host "PASS: Domain/Application/UIA/desktop composition não expõem APIs de input, mutação UIA ou clipboard."
    
    $unsafeRoots = @(
        "crates\capri-domain\src\lib.rs",
        "crates\capri-application\src\lib.rs",
        "crates\capri-infrastructure\src\lib.rs",
        "apps\capri-desktop\src\lib.rs",
        "apps\capri-desktop\src\main.rs"
    )
    foreach ($relativePath in $unsafeRoots) {
        $sourcePath = Join-Path $RepoRoot $relativePath
        if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
            throw ("Raiz de crate ausente: {0}." -f $relativePath)
        }
        $source = Get-Content -LiteralPath $sourcePath -Raw
        if ($source -notmatch '(?m)^#!\[forbid\(unsafe_code\)\]') {
            throw ("A raiz {0} não proíbe unsafe_code." -f $relativePath)
        }
    }
    Write-Host "PASS: todos os crates Capri proíbem unsafe_code."
}
finally {
    Pop-Location
}
