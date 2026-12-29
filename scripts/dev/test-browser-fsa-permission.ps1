[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$ExecutablePath,
    [ValidateRange(10, 180)]
    [int]$StartupTimeoutSeconds = 60
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest
$ExecutablePath = (Resolve-Path -LiteralPath $ExecutablePath).Path
$profileRoot = Join-Path (Join-Path $env:LOCALAPPDATA "Capri") "BrowserProfiles"
$runId = if ($env:GITHUB_RUN_ID) { $env:GITHUB_RUN_ID } else { [guid]::NewGuid().ToString("N") }
$navigationPath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.navigation.txt"
$proxyPath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.proxy.txt"
$readyPath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.ready.txt"
$permissionBasePath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.event"
$evidencePath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.evidence.txt"
$stdoutPath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.stdout.log"
$stderrPath = Join-Path $env:RUNNER_TEMP "capri-fsa-permission-$runId.stderr.log"

foreach ($pathToClear in @($navigationPath, $proxyPath, $readyPath, $evidencePath, $stdoutPath, $stderrPath)) {
    Remove-Item -LiteralPath $pathToClear -Force -ErrorAction SilentlyContinue
}
Get-ChildItem -LiteralPath $env:RUNNER_TEMP -Filter "capri-fsa-permission-$runId.event-*.txt" -ErrorAction SilentlyContinue |
    Remove-Item -Force -ErrorAction SilentlyContinue

$profilesBefore = @()
if (Test-Path -LiteralPath $profileRoot -PathType Container) {
    $profilesBefore = @(
        Get-ChildItem -LiteralPath $profileRoot -Directory -Filter "Session-*" |
            Select-Object -ExpandProperty FullName
    )
}

Remove-Item Env:\CAPRI_CI_BROWSER_EXTERNAL_FILE_CHOOSER_TRIGGER -ErrorAction SilentlyContinue
Remove-Item Env:\CAPRI_CI_BROWSER_FILE_CHOOSER_POLICY_RESULT_PATH -ErrorAction SilentlyContinue
Remove-Item Env:\CAPRI_CI_BROWSER_FILE_CHOOSER_TRIGGER_RESULT_PATH -ErrorAction SilentlyContinue
Remove-Item Env:\CAPRI_CI_BROWSER_FILE_CHOOSER_EVENT_RESULT_PATH -ErrorAction SilentlyContinue
$env:CAPRI_CI_BROWSER_SESSION_SMOKE = "1"
$env:CAPRI_CI_BROWSER_FSA_PERMISSION_SMOKE = "1"
$env:CAPRI_CI_BROWSER_ENABLE_REMOTE_DEBUGGING = "1"
$env:CAPRI_CI_BROWSER_SESSION_RESULT_PATH = $navigationPath
$env:CAPRI_CI_BROWSER_PROXY_RESULT_PATH = $proxyPath
$env:CAPRI_CI_BROWSER_FSA_PERMISSION_READY_RESULT_PATH = $readyPath
$env:CAPRI_CI_BROWSER_FSA_PERMISSION_EVENT_RESULT_PATH = $permissionBasePath

$process = $null
$socket = $null
$script:CapriFsaChooserEvents = [System.Collections.Generic.List[object]]::new()
$results = [System.Collections.Generic.List[string]]::new()

function Send-CapriFsaCdpCommand {
    param(
        [System.Net.WebSockets.ClientWebSocket]$Socket,
        [int]$Id,
        [string]$Method,
        [hashtable]$Parameters
    )
    $body = @{ id = $Id; method = $Method; params = $Parameters } | ConvertTo-Json -Depth 32 -Compress
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($body)
    $segment = [System.ArraySegment[byte]]::new($bytes)
    $Socket.SendAsync(
        $segment,
        [System.Net.WebSockets.WebSocketMessageType]::Text,
        $true,
        [System.Threading.CancellationToken]::None
    ).GetAwaiter().GetResult()
}

$script:CapriFsaPendingReceive = $null
$script:CapriFsaPendingStream = $null
$script:CapriFsaPendingBuffer = $null

function Receive-CapriFsaCdpMessage {
    param(
        [System.Net.WebSockets.ClientWebSocket]$Socket,
        [int]$TimeoutSeconds = 2
    )
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ([DateTime]::UtcNow -lt $deadline) {
        if (-not $script:CapriFsaPendingReceive) {
            $script:CapriFsaPendingStream = [System.IO.MemoryStream]::new()
            $script:CapriFsaPendingBuffer = [byte[]]::new(8192)
            $segment = [System.ArraySegment[byte]]::new($script:CapriFsaPendingBuffer)
            # Never cancel an in-flight ClientWebSocket ReceiveAsync operation.
            # Cancellation aborts the WebSocket itself on current .NET runtimes.
            $script:CapriFsaPendingReceive = $Socket.ReceiveAsync(
                $segment,
                [System.Threading.CancellationToken]::None
            )
        }

        $remaining = [Math]::Max(1, [int]($deadline - [DateTime]::UtcNow).TotalMilliseconds)
        $delay = [System.Threading.Tasks.Task]::Delay($remaining)
        $completed = [System.Threading.Tasks.Task]::WhenAny(
            [System.Threading.Tasks.Task]$script:CapriFsaPendingReceive,
            $delay
        ).GetAwaiter().GetResult()
        if (-not [object]::ReferenceEquals($completed, $script:CapriFsaPendingReceive)) {
            # Keep the receive task alive and reuse it on the next poll.
            return $null
        }

        $result = $script:CapriFsaPendingReceive.GetAwaiter().GetResult()
        $script:CapriFsaPendingStream.Write(
            $script:CapriFsaPendingBuffer,
            0,
            $result.Count
        )
        $script:CapriFsaPendingReceive = $null
        $script:CapriFsaPendingBuffer = $null

        if ($result.MessageType -eq [System.Net.WebSockets.WebSocketMessageType]::Close) {
            $script:CapriFsaPendingStream.Dispose()
            $script:CapriFsaPendingStream = $null
            throw "Embedded WebView2 CDP WebSocket closed unexpectedly."
        }
        if ($result.EndOfMessage) {
            $json = [System.Text.Encoding]::UTF8.GetString($script:CapriFsaPendingStream.ToArray())
            $script:CapriFsaPendingStream.Dispose()
            $script:CapriFsaPendingStream = $null
            return ($json | ConvertFrom-Json -Depth 64)
        }
    }
    return $null
}

function Save-CapriFsaChooserEvent {
    param([object]$Message)
    $methodProperty = $Message.PSObject.Properties["method"]
    if (-not $methodProperty -or $methodProperty.Value -cne "Page.fileChooserOpened") {
        return
    }
    $paramsProperty = $Message.PSObject.Properties["params"]
    $script:CapriFsaChooserEvents.Add($(if ($paramsProperty) { $paramsProperty.Value } else { $null }))
}

function Wait-CapriFsaCdpResponse {
    param(
        [System.Net.WebSockets.ClientWebSocket]$Socket,
        [int]$Id,
        [int]$TimeoutSeconds = 10
    )
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ([DateTime]::UtcNow -lt $deadline) {
        $message = Receive-CapriFsaCdpMessage -Socket $Socket -TimeoutSeconds 2
        if (-not $message) { continue }
        Save-CapriFsaChooserEvent -Message $message
        $idProperty = $message.PSObject.Properties["id"]
        if ($idProperty -and $idProperty.Value -eq $Id) {
            return $message
        }
    }
    throw "Embedded WebView2 CDP command id=$Id timed out."
}

function Drain-CapriFsaCdpEvents {
    param(
        [System.Net.WebSockets.ClientWebSocket]$Socket,
        [int]$DurationMilliseconds = 1200
    )
    $deadline = [DateTime]::UtcNow.AddMilliseconds($DurationMilliseconds)
    while ([DateTime]::UtcNow -lt $deadline) {
        $message = Receive-CapriFsaCdpMessage -Socket $Socket -TimeoutSeconds 1
        if ($message) { Save-CapriFsaChooserEvent -Message $message }
    }
}

try {
    Write-Host "=== Capri WebView2 FileReadWrite permission smoke ==="
    Write-Host "Executable=$ExecutablePath"
    Write-Host "RuntimeVersion=$env:CAPRI_CI_BROWSER_RUNTIME_VERSION"
    $process = Start-Process -FilePath $ExecutablePath -PassThru -NoNewWindow -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath
    Write-Host "Started Capri PID=$($process.Id)"

    $readyDeadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds)
    while ([DateTime]::UtcNow -lt $readyDeadline -and
        (-not (Test-Path -LiteralPath $readyPath -PathType Leaf) -or
         -not (Test-Path -LiteralPath $navigationPath -PathType Leaf))) {
        $process.Refresh()
        if ($process.HasExited) {
            $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
            $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
            throw ("Capri exited before the permission fixture navigated. ExitCode={0}; STDOUT={1}; STDERR={2}" -f $process.ExitCode, $stdout, $stderr)
        }
        Start-Sleep -Milliseconds 200
    }
    if (-not (Test-Path -LiteralPath $readyPath -PathType Leaf)) {
        throw "Capri did not confirm that the FSA permission handler was registered before navigation."
    }
    if (-not (Test-Path -LiteralPath $navigationPath -PathType Leaf)) {
        throw "Capri did not report NavigationCompleted for the FSA permission fixture."
    }
    $ready = Get-Content -LiteralPath $readyPath -Raw
    if ($ready -notmatch "(?m)^permission-policy=deny-all\s*$" -or
        $ready -notmatch "(?m)^file-read-write-observer=enabled\s*$") {
        throw "The application did not confirm the expected deny-all FileReadWrite fixture."
    }

    $navigation = Get-Content -LiteralPath $navigationPath -Raw
    if ($navigation -notmatch "(?m)^success=true\s*$" -or
        $navigation -notmatch "(?m)^source=https://example\.com/\s*$" -or
        $navigation -notmatch "(?m)^title=Example Domain\s*$") {
        throw ("Unexpected FSA fixture navigation result: {0}" -f $navigation)
    }

    $proxyDeadline = [DateTime]::UtcNow.AddSeconds(10)
    while ([DateTime]::UtcNow -lt $proxyDeadline -and -not (Test-Path -LiteralPath $proxyPath -PathType Leaf)) {
        Start-Sleep -Milliseconds 200
    }
    if (-not (Test-Path -LiteralPath $proxyPath -PathType Leaf)) {
        throw "Example.com navigation completed without a DNS-pinned proxy CONNECT marker."
    }
    $proxyTargets = Get-Content -LiteralPath $proxyPath
    if ($proxyTargets -notcontains "target=example.com:443") {
        throw ("The DNS-pinned proxy did not confirm CONNECT example.com:443. Targets: {0}" -f ($proxyTargets -join ", "))
    }

    $newProfiles = @()
    $profileDeadline = [DateTime]::UtcNow.AddSeconds(15)
    while ([DateTime]::UtcNow -lt $profileDeadline) {
        if (Test-Path -LiteralPath $profileRoot -PathType Container) {
            $newProfiles = @(
                Get-ChildItem -LiteralPath $profileRoot -Directory -Filter "Session-*" |
                    Where-Object { $profilesBefore -notcontains $_.FullName } |
                    Select-Object -ExpandProperty FullName
            )
        }
        if ($newProfiles.Count -eq 1) { break }
        if ($newProfiles.Count -gt 1) { throw "FSA smoke created more than one isolated WebView2 profile." }
        Start-Sleep -Milliseconds 200
    }
    if ($newProfiles.Count -ne 1) {
        throw "FSA smoke did not create exactly one fresh Session-* profile."
    }

    $portFiles = @(
        (Join-Path $newProfiles[0] "DevToolsActivePort"),
        (Join-Path (Join-Path $newProfiles[0] "EBWebView") "DevToolsActivePort")
    )
    $portFile = $null
    foreach ($candidate in $portFiles) {
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            $portFile = $candidate
            break
        }
    }
    if (-not $portFile) {
        throw ("The WebView2 process did not publish DevToolsActivePort. Checked: {0}" -f ($portFiles -join "; "))
    }
    $port = [int](Get-Content -LiteralPath $portFile -TotalCount 1)
    $targets = Invoke-RestMethod -Uri ("http://127.0.0.1:{0}/json/list" -f $port) -TimeoutSec 10
    $target = $targets | Where-Object { $_.type -eq "page" } | Select-Object -First 1
    if (-not $target) { throw "No embedded WebView2 page target was exposed." }
    $webSocketUri = [Uri]$target.webSocketDebuggerUrl
    if (-not $webSocketUri.IsLoopback) { throw "The FSA CDP observer was not loopback-only." }

    $socket = [System.Net.WebSockets.ClientWebSocket]::new()
    $socket.ConnectAsync($webSocketUri, [System.Threading.CancellationToken]::None).GetAwaiter().GetResult()
    $commandId = 1

    Send-CapriFsaCdpCommand -Socket $socket -Id $commandId -Method "Page.enable" -Parameters @{}
    $pageEnabled = Wait-CapriFsaCdpResponse -Socket $socket -Id $commandId
    $pageEnableError = $pageEnabled.PSObject.Properties["error"]
    if ($pageEnableError) { throw ("Page.enable failed: " + ($pageEnableError.Value | ConvertTo-Json -Compress)) }
    $commandId++

    # Legacy interception is enabled only in this disposable CI fixture so an
    # unexpected chooser request is observed and held before any native dialog.
    # No Page.handleFileChooser command or filesystem path is ever supplied.
    Send-CapriFsaCdpCommand -Socket $socket -Id $commandId -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $true }
    $interceptEnabled = Wait-CapriFsaCdpResponse -Socket $socket -Id $commandId
    $interceptError = $interceptEnabled.PSObject.Properties["error"]
    if ($interceptError) { throw ("Chooser observer setup failed: " + ($interceptError.Value | ConvertTo-Json -Compress)) }
    $commandId++

    $probes = @(
        [pscustomobject]@{
            Api = "showOpenFilePicker"
            Variable = "__capriFsaOpen"
            Expression = '(() => { if (typeof window.showOpenFilePicker !== "function") return "unsupported"; window.__capriFsaOpen = window.showOpenFilePicker().then(() => ({status:"resolved"}), e => ({status:"rejected",name:e && e.name ? e.name : "unknown",message:String(e)})); return "triggered"; })()'
        },
        [pscustomobject]@{
            Api = "showSaveFilePicker"
            Variable = "__capriFsaSave"
            Expression = '(() => { if (typeof window.showSaveFilePicker !== "function") return "unsupported"; window.__capriFsaSave = window.showSaveFilePicker({suggestedName:"capri-ci-permission-probe.txt"}).then(() => ({status:"resolved"}), e => ({status:"rejected",name:e && e.name ? e.name : "unknown",message:String(e)})); return "triggered"; })()'
        },
        [pscustomobject]@{
            Api = "showDirectoryPicker"
            Variable = "__capriFsaDirectory"
            Expression = '(() => { if (typeof window.showDirectoryPicker !== "function") return "unsupported"; window.__capriFsaDirectory = window.showDirectoryPicker({mode:"read"}).then(() => ({status:"resolved"}), e => ({status:"rejected",name:e && e.name ? e.name : "unknown",message:String(e)})); return "triggered"; })()'
        }
    )

    foreach ($probe in $probes) {
        $eventsBefore = $script:CapriFsaChooserEvents.Count
        Send-CapriFsaCdpCommand -Socket $socket -Id $commandId -Method "Runtime.evaluate" -Parameters @{
            expression = $probe.Expression
            userGesture = $true
            returnByValue = $true
        }
        $trigger = Wait-CapriFsaCdpResponse -Socket $socket -Id $commandId
        $commandId++
        $triggerError = $trigger.PSObject.Properties["error"]
        if ($triggerError) {
            throw ("{0} trigger failed: {1}" -f $probe.Api, ($triggerError.Value | ConvertTo-Json -Compress -Depth 8))
        }
        $triggerResult = $trigger.PSObject.Properties["result"]
        $triggerRemote = if ($triggerResult) { $triggerResult.Value } else { $null }
        $triggerNested = if ($triggerRemote) { $triggerRemote.PSObject.Properties["result"] } else { $null }
        $triggerValueProperty = if ($triggerNested -and $triggerNested.Value) { $triggerNested.Value.PSObject.Properties["value"] } else { $null }
        $triggerValue = if ($triggerValueProperty) { [string]$triggerValueProperty.Value } else { "missing" }
        if ($triggerValue -cne "triggered") {
            throw ("{0} did not start on this secure origin; result={1}" -f $probe.Api, $triggerValue)
        }

        Drain-CapriFsaCdpEvents -Socket $socket -DurationMilliseconds 1400
        if ($script:CapriFsaChooserEvents.Count -gt $eventsBefore) {
            $unexpected = $script:CapriFsaChooserEvents[$eventsBefore] | ConvertTo-Json -Compress -Depth 12
            throw ("{0} reached Page.fileChooserOpened despite FileReadWrite denial. Event: {1}" -f $probe.Api, $unexpected)
        }

        Send-CapriFsaCdpCommand -Socket $socket -Id $commandId -Method "Runtime.evaluate" -Parameters @{
            expression = "window.$($probe.Variable)"
            awaitPromise = $true
            returnByValue = $true
        }
        $promise = Wait-CapriFsaCdpResponse -Socket $socket -Id $commandId -TimeoutSeconds 8
        $commandId++
        $promiseError = $promise.PSObject.Properties["error"]
        if ($promiseError) {
            throw ("{0} promise evaluation failed: {1}" -f $probe.Api, ($promiseError.Value | ConvertTo-Json -Compress -Depth 8))
        }
        $promiseResult = $promise.PSObject.Properties["result"]
        $promiseRemote = if ($promiseResult) { $promiseResult.Value } else { $null }
        $promiseNested = if ($promiseRemote) { $promiseRemote.PSObject.Properties["result"] } else { $null }
        $promiseValueProperty = if ($promiseNested -and $promiseNested.Value) { $promiseNested.Value.PSObject.Properties["value"] } else { $null }
        $value = if ($promiseValueProperty) { $promiseValueProperty.Value } else { $null }
        if (-not $value -or $value.status -cne "rejected") {
            throw ("{0} did not reject after permission denial. Result: {1}" -f $probe.Api, ($value | ConvertTo-Json -Compress -Depth 8))
        }
        $results.Add("API=$($probe.Api); Promise=$($value.status); Exception=$($value.name); ChooserEvents=0")
        Write-Host ("PASS: {0} rejected with {1}; no file chooser event." -f $probe.Api, $value.name)
    }

    $permissionMarkers = @(
        Get-ChildItem -LiteralPath $env:RUNNER_TEMP -Filter "capri-fsa-permission-$runId.event-*.txt" -File |
            Sort-Object Name
    )
    if ($permissionMarkers.Count -lt 1) {
        throw "No WebView2 FileReadWrite PermissionRequested event was recorded."
    }
    foreach ($marker in $permissionMarkers) {
        $text = Get-Content -LiteralPath $marker.FullName -Raw
        if ($text -notmatch "(?m)^kind=FileReadWrite\s*$" -or
            $text -notmatch "(?m)^decision=Deny\s*$" -or
            $text -notmatch "(?m)^set_state=accepted\s*$" -or
            $text -notmatch "(?m)^uri=https://example\.com/") {
            throw ("Unexpected FileReadWrite permission evidence in {0}: {1}" -f $marker.Name, $text)
        }
    }

    @(
        "RuntimeVersion=$env:CAPRI_CI_BROWSER_RUNTIME_VERSION",
        "Origin=https://example.com/",
        "Policy=WebView2 PermissionRequested; FileReadWrite=Deny",
        "PermissionEvents=$($permissionMarkers.Count)",
        "ChooserEvents=$($script:CapriFsaChooserEvents.Count)",
        "Observer=loopback CDP; legacy chooser interception only to hold unexpected dialog requests",
        "NoHandleFileChooser=true",
        $results
    ) | Set-Content -LiteralPath $evidencePath -Encoding utf8
    Write-Host "PASS: all three File System Access pickers were denied before any native chooser event."
}
catch {
    Write-Error $_
    if (Test-Path -LiteralPath $stdoutPath) { Get-Content -LiteralPath $stdoutPath -Tail 80 }
    if (Test-Path -LiteralPath $stderrPath) { Get-Content -LiteralPath $stderrPath -Tail 80 }
    throw
}
finally {
    if ($socket -and $socket.State -eq [System.Net.WebSockets.WebSocketState]::Open) {
        try {
            $commandId++
            Send-CapriFsaCdpCommand -Socket $socket -Id $commandId -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $false }
            [void](Wait-CapriFsaCdpResponse -Socket $socket -Id $commandId -TimeoutSeconds 3)
        } catch {}
        try {
            $socket.CloseAsync(
                [System.Net.WebSockets.WebSocketCloseStatus]::NormalClosure,
                "FSA permission probe complete",
                [System.Threading.CancellationToken]::None
            ).GetAwaiter().GetResult()
        } catch {}
    }
    if ($socket) { $socket.Dispose() }
    if ($process) {
        try {
            $process.Refresh()
            if (-not $process.HasExited) {
                Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
                [void]$process.WaitForExit(5000)
            }
        } catch {}
    }
    foreach ($name in @(
        "CAPRI_CI_BROWSER_SESSION_SMOKE",
        "CAPRI_CI_BROWSER_FSA_PERMISSION_SMOKE",
        "CAPRI_CI_BROWSER_ENABLE_REMOTE_DEBUGGING",
        "CAPRI_CI_BROWSER_SESSION_RESULT_PATH",
        "CAPRI_CI_BROWSER_PROXY_RESULT_PATH",
        "CAPRI_CI_BROWSER_FSA_PERMISSION_READY_RESULT_PATH",
        "CAPRI_CI_BROWSER_FSA_PERMISSION_EVENT_RESULT_PATH"
    )) {
        Remove-Item "Env:\$name" -ErrorAction SilentlyContinue
    }
}
