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

    # UI Automation is deliberately vendored as a restricted, read-only subset.
    $uiaRoot = Join-Path $RepoRoot "vendor\uiautomation\src"
    $uiaLibPath = Join-Path $uiaRoot "lib.rs"
    $uiaCorePath = Join-Path $uiaRoot "core.rs"
    $uiaManifestPath = Join-Path (Split-Path -Parent $uiaRoot) "Cargo.toml"
    foreach ($requiredPath in @($uiaLibPath, $uiaCorePath, $uiaManifestPath)) {
        if (-not (Test-Path -LiteralPath $requiredPath -PathType Leaf)) {
            throw ("Vendor UIA incompleto: {0}" -f $requiredPath)
        }
    }
    $uiaLib = Get-Content -LiteralPath $uiaLibPath -Raw
    $uiaCore = Get-Content -LiteralPath $uiaCorePath -Raw
    $uiaManifest = Get-Content -LiteralPath $uiaManifestPath -Raw
    if ($uiaLib -match '(?m)^\s*pub\s+mod\s+(?:inputs|patterns|events|clipboards|screenshots|controls|actions|processes|dialogs)\s*;') {
        throw "Violação de segurança: módulo mutável/externo de UIA foi reexportado."
    }
    if ($uiaManifest -match '(?m)^\s*input\s*=') {
        throw "Violação de segurança: feature UIA input não pode ser habilitada."
    }
    $disabledUiaMethods = @(
        "add_automation_event_handler", "remove_automation_event_handler",
        "add_property_changed_event_handler", "remove_property_changed_event_handler",
        "add_structure_changed_event_handler", "remove_structure_changed_event_handler",
        "add_focus_changed_event_handler", "remove_focus_changed_event_handler",
        "remove_all_event_handlers", "set_focus", "try_focus", "show_context_menu",
        "send_keys", "hold_send_keys", "send_text", "send_text_by_clipboard",
        "click", "hold_click", "double_click", "right_click", "screenshot", "drag_to",
        "add_pattern", "add_property", "set_element_mode", "set_tree_filter", "set_tree_scope",
        "get_focused_element", "get_focused_element_build_cache",
        "get_pattern", "get_cached_pattern", "process_id"
    )
    foreach ($method in $disabledUiaMethods) {
        $escapedMethod = [regex]::Escape($method)
        $disabledMethodPattern = "(?m)^\s*#\[cfg\(any\(\)\)\]\s*\r?\n\s*pub fn $escapedMethod(?:<[^\r\n]*>)?\s*\("
        if ($uiaCore -notmatch $disabledMethodPattern) {
            throw ("Violação de segurança: método UIA mutável não está compilado fora: {0}" -f $method)
        }
    }
    Write-Host "PASS: vendor UIA não exporta módulos de input e mantém 32 métodos de input/mutação/foco/eventos compilados fora."
}
finally {
    Pop-Location
}
