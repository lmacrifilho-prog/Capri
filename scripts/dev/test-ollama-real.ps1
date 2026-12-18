[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$CargoPath,
    [Parameter(Mandatory = $true)][string]$RustToolchain,
    [Parameter(Mandatory = $true)][string]$Target,
    [string]$Model = "qwen2.5:0.5b"
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$endpoint = "http://127.0.0.1:11434"
$env:OLLAMA_MODELS = Join-Path $env:RUNNER_TEMP "capri-ollama-models"
$env:CAPRI_OLLAMA_REAL_ENDPOINT = $endpoint
$env:CAPRI_OLLAMA_REAL_MODEL = $Model
New-Item -ItemType Directory -Path $env:OLLAMA_MODELS -Force | Out-Null

function Test-OllamaApi {
    try {
        $null = Invoke-RestMethod -Uri "$endpoint/api/version" -TimeoutSec 3
        return $true
    }
    catch {
        return $false
    }
}

$ollamaProcess = $null
try {
    Write-Host "=== Capri real Ollama integration smoke ==="
    Write-Host "Installing the official stable Windows Ollama distribution."
    $installerPath = Join-Path $env:RUNNER_TEMP "ollama-install.ps1"
    Invoke-WebRequest -Uri "https://ollama.com/install.ps1" -OutFile $installerPath -UseBasicParsing
    if (-not (Test-Path -LiteralPath $installerPath -PathType Leaf) -or
        (Get-Item -LiteralPath $installerPath).Length -eq 0) {
        throw "The official Ollama Windows installation script could not be retrieved."
    }
    & $installerPath
    if ($LASTEXITCODE -ne 0) {
        throw "The official Ollama Windows installation script failed with exit code $LASTEXITCODE."
    }

    $ollamaCandidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs\Ollama\ollama.exe"),
        (Join-Path $env:ProgramFiles "Ollama\ollama.exe")
    )
    $ollamaCommand = Get-Command ollama.exe -ErrorAction SilentlyContinue
    $ollamaPath = if ($ollamaCommand) { $ollamaCommand.Source } else {
        $ollamaCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }
    if (-not $ollamaPath) {
        throw "The official installer completed but ollama.exe was not found."
    }
    Write-Host ("Ollama executable: {0}" -f $ollamaPath)
    & $ollamaPath --version
    if ($LASTEXITCODE -ne 0) { throw "ollama --version failed." }

    if (-not (Test-OllamaApi)) {
        $ollamaProcess = Start-Process -FilePath $ollamaPath -ArgumentList "serve" -PassThru -WindowStyle Hidden
    }
    $deadline = [DateTime]::UtcNow.AddMinutes(3)
    while ([DateTime]::UtcNow -lt $deadline -and -not (Test-OllamaApi)) {
        if ($ollamaProcess) {
            $ollamaProcess.Refresh()
            if ($ollamaProcess.HasExited) {
                throw "ollama serve exited before the HTTP API became ready."
            }
        }
        Start-Sleep -Seconds 2
    }
    if (-not (Test-OllamaApi)) {
        throw "The real Ollama HTTP API did not become ready within three minutes."
    }

    Write-Host ("Pulling real CPU-friendly model: {0}" -f $Model)
    & $ollamaPath pull $Model
    if ($LASTEXITCODE -ne 0) { throw "ollama pull $Model failed." }
    & $ollamaPath list
    if ($LASTEXITCODE -ne 0) { throw "ollama list failed." }

    Write-Host "Running Capri's real Ollama discovery + profile identity + streaming integration test."
    & $CargoPath "+$RustToolchain" test -p capri-infrastructure --lib ollama_chat_generation_adapter::tests::real_ollama_runtime_streams_a_response_when_configured --locked --target $Target -- --exact --nocapture
    if ($LASTEXITCODE -ne 0) {
        throw "Capri's real Ollama integration test failed."
    }
    Write-Host "PASS: real Ollama installed, model pulled, model identity verified and /api/chat streamed through Capri."
}
finally {
    if ($ollamaProcess) {
        $ollamaProcess.Refresh()
        if (-not $ollamaProcess.HasExited) {
            Stop-Process -Id $ollamaProcess.Id -Force -ErrorAction SilentlyContinue
        }
    }
}
