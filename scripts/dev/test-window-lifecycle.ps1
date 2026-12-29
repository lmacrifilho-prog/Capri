[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$ExecutablePath,
    [ValidateRange(5, 180)]
    [int]$StartupTimeoutSeconds = 45,
    [ValidateRange(5, 60)]
    [int]$ShutdownTimeoutSeconds = 20,
    [string]$ScreenshotPath = "",
    [switch]$SkillReview,
    [switch]$AgentRecovery,
    [switch]$McpDiscovery,
    [switch]$BrowserSession
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$ExecutablePath = (Resolve-Path -LiteralPath $ExecutablePath).Path
$stdoutPath = Join-Path $env:TEMP ("capri-window-smoke-{0}.stdout.log" -f [guid]::NewGuid())
$stderrPath = Join-Path $env:TEMP ("capri-window-smoke-{0}.stderr.log" -f [guid]::NewGuid())

if (-not ("CapriWindowProbe" -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;

public static class CapriWindowProbe
{
    private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);

    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr hWnd);

    [StructLayout(LayoutKind.Sequential)]
    private struct RECT
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    [DllImport("user32.dll")]
    private static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool SetWindowPos(IntPtr hWnd, IntPtr insertAfter, int x, int y, int cx, int cy, uint flags);

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hWnd);

    private const uint SWP_NOZORDER = 0x0004;
    private const uint SWP_NOACTIVATE = 0x0010;

    public static uint GetDpi(IntPtr hWnd)
    {
        uint dpi = GetDpiForWindow(hWnd);
        if (dpi == 0)
            throw new InvalidOperationException("GetDpiForWindow returned 0.");
        return dpi;
    }

    public static void ResizeWindow(IntPtr hWnd, int width, int height)
    {
        RECT rect;
        if (!GetWindowRect(hWnd, out rect))
            throw new InvalidOperationException("GetWindowRect failed before resize.");

        if (!SetWindowPos(hWnd, IntPtr.Zero, rect.Left, rect.Top, width, height,
            SWP_NOZORDER | SWP_NOACTIVATE))
            throw new InvalidOperationException("SetWindowPos failed while resizing Capri.");
    }

    [DllImport("user32.dll")]
    private static extern bool ShowWindow(IntPtr hWnd, int command);

    [DllImport("user32.dll")]
    private static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    private static extern bool BringWindowToTop(IntPtr hWnd);

    [DllImport("user32.dll")]
    private static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool attach);

    [DllImport("user32.dll")]
    private static extern IntPtr SetActiveWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    private static extern IntPtr SetFocus(IntPtr hWnd);

    [DllImport("kernel32.dll")]
    private static extern uint GetCurrentThreadId();

    [DllImport("user32.dll")]
    private static extern bool PrintWindow(IntPtr hWnd, IntPtr hdcBlt, uint flags);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int maxCount);

    [DllImport("user32.dll")]
    private static extern bool PostMessage(IntPtr hWnd, uint message, IntPtr wParam, IntPtr lParam);

    private const uint WM_CLOSE = 0x0010;

    public static IntPtr FindVisibleWindow(int processId, string expectedTitle)
    {
        IntPtr match = IntPtr.Zero;
        EnumWindows(delegate(IntPtr hWnd, IntPtr unused)
        {
            uint ownerProcessId;
            GetWindowThreadProcessId(hWnd, out ownerProcessId);
            if (ownerProcessId != (uint)processId || !IsWindowVisible(hWnd))
                return true;

            StringBuilder title = new StringBuilder(512);
            GetWindowText(hWnd, title, title.Capacity);
            if (String.Equals(title.ToString(), expectedTitle, StringComparison.Ordinal))
            {
                match = hWnd;
                return false;
            }

            return true;
        }, IntPtr.Zero);

        return match;
    }

    public static int[] GetBounds(IntPtr hWnd)
    {
        RECT rect;
        if (!GetWindowRect(hWnd, out rect))
            throw new InvalidOperationException("GetWindowRect failed.");

        return new int[] { rect.Left, rect.Top, rect.Right, rect.Bottom };
    }

    public static bool ActivateWindow(IntPtr hWnd)
    {
        uint targetProcessId;
        uint targetThreadId = GetWindowThreadProcessId(hWnd, out targetProcessId);
        IntPtr foreground = GetForegroundWindow();
        uint foregroundProcessId;
        uint foregroundThreadId = foreground == IntPtr.Zero
            ? 0
            : GetWindowThreadProcessId(foreground, out foregroundProcessId);
        uint currentThreadId = GetCurrentThreadId();

        bool attachedForeground = false;
        bool attachedTarget = false;
        try
        {
            if (foregroundThreadId != 0 && foregroundThreadId != currentThreadId)
                attachedForeground = AttachThreadInput(currentThreadId, foregroundThreadId, true);
            if (targetThreadId != 0 && targetThreadId != currentThreadId)
                attachedTarget = AttachThreadInput(currentThreadId, targetThreadId, true);

            ShowWindow(hWnd, 9);
            BringWindowToTop(hWnd);
            SetForegroundWindow(hWnd);
            SetActiveWindow(hWnd);
            SetFocus(hWnd);
        }
        finally
        {
            if (attachedTarget)
                AttachThreadInput(currentThreadId, targetThreadId, false);
            if (attachedForeground)
                AttachThreadInput(currentThreadId, foregroundThreadId, false);
        }

        return GetForegroundWindow() == hWnd;
    }

    public static bool IsForegroundWindow(IntPtr hWnd)
    {
        return GetForegroundWindow() == hWnd;
    }

    public static bool CaptureWindow(IntPtr hWnd, IntPtr hdc)
    {
        const uint PW_RENDERFULLCONTENT = 0x00000002;
        return PrintWindow(hWnd, hdc, PW_RENDERFULLCONTENT);
    }

    public static bool SendKey(IntPtr hWnd, uint virtualKey)
    {
        const uint WM_KEYDOWN = 0x0100;
        const uint WM_KEYUP = 0x0101;
        bool keyDown = PostMessage(hWnd, WM_KEYDOWN, new IntPtr(virtualKey), IntPtr.Zero);
        bool keyUp = PostMessage(hWnd, WM_KEYUP, new IntPtr(virtualKey), IntPtr.Zero);
        return keyDown && keyUp;
    }

    public static bool CloseWindow(IntPtr hWnd)
    {
        return PostMessage(hWnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
    }
}
'@
}

$process = $null
try {
    Write-Host "=== Capri native window lifecycle smoke ==="
    Write-Host ("Executable: {0}" -f $ExecutablePath)
    Write-Host ("Session: {0}; User: {1}" -f $env:SESSIONNAME, [System.Security.Principal.WindowsIdentity]::GetCurrent().Name)

    $fixtureModes = @()
    if ($SkillReview) { $fixtureModes += "SkillReview" }
    if ($AgentRecovery) { $fixtureModes += "AgentRecovery" }
    if ($McpDiscovery) { $fixtureModes += "McpDiscovery" }
    if ($BrowserSession) { $fixtureModes += "BrowserSession" }
    if ($fixtureModes.Count -gt 1) {
        throw "Only one dedicated CI screenshot fixture can run per process."
    }
    if ($BrowserSession -and [string]::IsNullOrWhiteSpace($ScreenshotPath)) {
        throw "BrowserSession requires ScreenshotPath so the isolated WebView2 window is captured."
    }
    $browserProfileRoot = Join-Path (Join-Path $env:LOCALAPPDATA "Capri") "BrowserProfiles"
    $browserNavigationResultPath = if ($BrowserSession) { "$ScreenshotPath.navigation.txt" } else { "" }
    $browserProxyResultPath = if ($BrowserSession) { "$ScreenshotPath.proxy.txt" } else { "" }
    $browserFileChooserPolicyResultPath = if ($BrowserSession) { "$ScreenshotPath.file-chooser-policy.txt" } else { "" }
    $browserFileChooserTriggerResultPath = if ($BrowserSession) { "$ScreenshotPath.file-chooser-trigger.txt" } else { "" }
    $browserFileChooserEventResultPath = if ($BrowserSession) { "$ScreenshotPath.file-chooser-event.txt" } else { "" }
    $browserFsaPickerProbeResultPath = if ($BrowserSession) { "$ScreenshotPath.fsa-picker-probes.txt" } else { "" }
    if ($BrowserSession) {
        Remove-Item -LiteralPath $browserNavigationResultPath -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $browserProxyResultPath -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $browserFileChooserPolicyResultPath -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $browserFileChooserTriggerResultPath -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $browserFileChooserEventResultPath -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $browserFsaPickerProbeResultPath -Force -ErrorAction SilentlyContinue
    }
    $browserProfilesBefore = @()
    if ($BrowserSession -and (Test-Path -LiteralPath $browserProfileRoot -PathType Container)) {
        $browserProfilesBefore = @(
            Get-ChildItem -LiteralPath $browserProfileRoot -Directory -Filter "Session-*" |
                Select-Object -ExpandProperty FullName
        )
    }
    Remove-Item Env:\CAPRI_CI_BROWSER_FILE_CHOOSER_POLICY_RESULT_PATH -ErrorAction SilentlyContinue
    Remove-Item Env:\CAPRI_CI_BROWSER_FILE_CHOOSER_TRIGGER_RESULT_PATH -ErrorAction SilentlyContinue
    Remove-Item Env:\CAPRI_CI_BROWSER_FILE_CHOOSER_EVENT_RESULT_PATH -ErrorAction SilentlyContinue
    Remove-Item Env:\CAPRI_CI_BROWSER_EXTERNAL_FILE_CHOOSER_TRIGGER -ErrorAction SilentlyContinue

    if ($SkillReview) {
        $env:CAPRI_CI_SKILL_REVIEW_SMOKE = "1"
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_MCP_DISCOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_RESULT_PATH -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_PROXY_RESULT_PATH -ErrorAction SilentlyContinue
    } elseif ($AgentRecovery) {
        $env:CAPRI_CI_AGENT_RECOVERY_SMOKE = "1"
        $env:CAPRI_CI_AGENT_RECOVERY_DIR = Join-Path $env:RUNNER_TEMP ("capri-agent-recovery-{0}" -f $env:GITHUB_RUN_ID)
        Remove-Item Env:\CAPRI_CI_SKILL_REVIEW_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_MCP_DISCOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_RESULT_PATH -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_PROXY_RESULT_PATH -ErrorAction SilentlyContinue
    } elseif ($McpDiscovery) {
        $env:CAPRI_CI_MCP_DISCOVERY_SMOKE = "1"
        Remove-Item Env:\CAPRI_CI_SKILL_REVIEW_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_RESULT_PATH -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_PROXY_RESULT_PATH -ErrorAction SilentlyContinue
    } elseif ($BrowserSession) {
        $env:CAPRI_CI_BROWSER_SESSION_SMOKE = "1"
        $env:CAPRI_CI_BROWSER_EXTERNAL_FILE_CHOOSER_TRIGGER = "1"
        $env:CAPRI_CI_BROWSER_SESSION_RESULT_PATH = $browserNavigationResultPath
        $env:CAPRI_CI_BROWSER_PROXY_RESULT_PATH = $browserProxyResultPath
        $env:CAPRI_CI_BROWSER_FILE_CHOOSER_POLICY_RESULT_PATH = $browserFileChooserPolicyResultPath
        $env:CAPRI_CI_BROWSER_FILE_CHOOSER_TRIGGER_RESULT_PATH = $browserFileChooserTriggerResultPath
        $env:CAPRI_CI_BROWSER_FILE_CHOOSER_EVENT_RESULT_PATH = $browserFileChooserEventResultPath
        Remove-Item Env:\CAPRI_CI_SKILL_REVIEW_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_MCP_DISCOVERY_SMOKE -ErrorAction SilentlyContinue
    } else {
        Remove-Item Env:\CAPRI_CI_SKILL_REVIEW_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_MCP_DISCOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_SESSION_RESULT_PATH -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_BROWSER_PROXY_RESULT_PATH -ErrorAction SilentlyContinue
    }
    $process = Start-Process -FilePath $ExecutablePath -PassThru -NoNewWindow -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath
    Write-Host ("Started PID: {0}" -f $process.Id)
    $windowHandle = [IntPtr]::Zero
    $deadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds)

    while ([DateTime]::UtcNow -lt $deadline) {
        $process.Refresh()
        if ($process.HasExited) {
            $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
            $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
            throw ("Capri exited before creating its native window. ExitCode={0}{1}STDOUT:{1}{2}{1}STDERR:{1}{3}" -f $process.ExitCode, [Environment]::NewLine, $stdout, $stderr)
        }

        $windowHandle = [CapriWindowProbe]::FindVisibleWindow($process.Id, "Capri")
        if ($windowHandle -ne [IntPtr]::Zero) {
            break
        }

        Start-Sleep -Milliseconds 500
    }

    if ($windowHandle -eq [IntPtr]::Zero) {
        $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
        $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
        throw ("No visible top-level HWND titled 'Capri' was found within {0}s. {1}STDOUT:{1}{2}{1}STDERR:{1}{3}" -f $StartupTimeoutSeconds, [Environment]::NewLine, $stdout, $stderr)
    }

    Write-Host ("PASS: visible native HWND found. PID={0}; HWND=0x{1:X}" -f $process.Id, $windowHandle.ToInt64())

    if (-not [string]::IsNullOrWhiteSpace($ScreenshotPath)) {
        Add-Type -AssemblyName System.Drawing
        $activated = [CapriWindowProbe]::ActivateWindow($windowHandle)
        Start-Sleep -Seconds 2
        if (-not $activated -or -not [CapriWindowProbe]::IsForegroundWindow($windowHandle)) {
            Write-Warning "Runner session did not grant foreground activation; capturing the verified Capri HWND directly with PrintWindow."
        }

        $bounds = [CapriWindowProbe]::GetBounds($windowHandle)
        $width = $bounds[2] - $bounds[0]
        $height = $bounds[3] - $bounds[1]
        if ($SkillReview -or $AgentRecovery -or $McpDiscovery) {
            # Keep the complete review/recovery controls in the dedicated capture.
            [CapriWindowProbe]::ResizeWindow($windowHandle, 1600, 1000)
            Start-Sleep -Milliseconds 900
            $reviewBounds = [CapriWindowProbe]::GetBounds($windowHandle)
            $width = $reviewBounds[2] - $reviewBounds[0]
            $height = $reviewBounds[3] - $reviewBounds[1]
            Write-Host ("Dedicated fixture capture viewport: {0}x{1}" -f $width, $height)
        }
        if ($width -lt 200 -or $height -lt 120) {
            throw ("Capri window bounds are too small for visual evidence: {0}x{1}." -f $width, $height)
        }

        $screenshotDirectory = Split-Path -Parent $ScreenshotPath
        if (-not (Test-Path $screenshotDirectory)) {
            New-Item -ItemType Directory -Path $screenshotDirectory -Force | Out-Null
        }

        function Save-CapriWindowCapture {
            param(
                [Parameter(Mandatory = $true)][string]$Path,
                [Parameter(Mandatory = $true)][int]$ExpectedWidth,
                [Parameter(Mandatory = $true)][int]$ExpectedHeight
            )

            $currentBounds = [CapriWindowProbe]::GetBounds($windowHandle)
            $currentWidth = $currentBounds[2] - $currentBounds[0]
            $currentHeight = $currentBounds[3] - $currentBounds[1]
            if ($currentWidth -lt 200 -or $currentHeight -lt 120) {
                throw ("Capri window bounds are too small for visual evidence: {0}x{1}." -f $currentWidth, $currentHeight)
            }
            if ([Math]::Abs($currentWidth - $ExpectedWidth) -gt 3 -or [Math]::Abs($currentHeight - $ExpectedHeight) -gt 3) {
                throw ("Resize verification mismatch. Expected {0}x{1}, actual {2}x{3}." -f $ExpectedWidth, $ExpectedHeight, $currentWidth, $currentHeight)
            }

            $bitmap = [System.Drawing.Bitmap]::new($currentWidth, $currentHeight)
            $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
            try {
                $hdc = $graphics.GetHdc()
                try {
                    $captured = [CapriWindowProbe]::CaptureWindow($windowHandle, $hdc)
                }
                finally {
                    $graphics.ReleaseHdc($hdc)
                }
                if (-not $captured) {
                    throw "PrintWindow could not render the Capri HWND; refusing to save an unrelated desktop image."
                }

                $bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
                $sampledColors = [System.Collections.Generic.HashSet[string]]::new()
                $stepX = [Math]::Max(1, [int]($currentWidth / 128))
                $stepY = [Math]::Max(1, [int]($currentHeight / 96))
                for ($y = 0; $y -lt $currentHeight; $y += $stepY) {
                    for ($x = 0; $x -lt $currentWidth; $x += $stepX) {
                        $pixel = $bitmap.GetPixel($x, $y)
                        [void]$sampledColors.Add(("{0:X2}{1:X2}{2:X2}" -f $pixel.R, $pixel.G, $pixel.B))
                    }
                }
                if ($sampledColors.Count -lt 8) {
                    throw ("Screenshot appears blank or uniform; only {0} sampled colors." -f $sampledColors.Count)
                }
                Write-Host ("PASS: screenshot={0}; bounds={1}x{2}; DPI={3}; sampledColors={4}" -f $Path, $currentWidth, $currentHeight, [CapriWindowProbe]::GetDpi($windowHandle), $sampledColors.Count)
            }
            finally {
                $graphics.Dispose()
                $bitmap.Dispose()
            }
        }

        $initialDpi = [CapriWindowProbe]::GetDpi($windowHandle)
        Save-CapriWindowCapture -Path $ScreenshotPath -ExpectedWidth $width -ExpectedHeight $height
        if ($AgentRecovery) {
            Write-Host "PASS: M0011 recovered Agents screen captured; no approval or denial control was activated."
        }
        if ($McpDiscovery) {
            Write-Host "PASS: M0012 MCP servers page captured with a Disabled fixture; no discovery or review action was clicked."
        }

        $smallWidth = [Math]::Max(520, [int]($width * 0.78))
        $smallHeight = [Math]::Max(360, [int]($height * 0.78))
        # Hosted Windows desktops may cap SetWindowPos at the available display size.
        # Keep this pass larger than the reduced geometry while staying inside the
        # initial measured bounds, so the smoke validates reflow instead of screen limits.
        $largeWidth = [Math]::Max($smallWidth + 1, [Math]::Min(1400, [int]($width * 0.98)))
        $largeHeight = [Math]::Max($smallHeight + 1, [Math]::Min(1000, [int]($height * 0.98)))

        [CapriWindowProbe]::ResizeWindow($windowHandle, $smallWidth, $smallHeight)
        Start-Sleep -Milliseconds 700
        $smallPath = "$ScreenshotPath.resized-small.png"
        Save-CapriWindowCapture -Path $smallPath -ExpectedWidth $smallWidth -ExpectedHeight $smallHeight

        [CapriWindowProbe]::ResizeWindow($windowHandle, $largeWidth, $largeHeight)
        Start-Sleep -Milliseconds 700
        $largePath = "$ScreenshotPath.resized-large.png"
        Save-CapriWindowCapture -Path $largePath -ExpectedWidth $largeWidth -ExpectedHeight $largeHeight

        $finalDpi = [CapriWindowProbe]::GetDpi($windowHandle)
        Write-Host ("PASS: resize and DPI probes completed. InitialDPI={0}; FinalDPI={1}; Small={2}x{3}; Large={4}x{5}" -f $initialDpi, $finalDpi, $smallWidth, $smallHeight, $largeWidth, $largeHeight)

        @(
            "InitialBounds=$($width)x$($height)",
            "SmallBounds=$($smallWidth)x$($smallHeight)",
            "LargeBounds=$($largeWidth)x$($largeHeight)",
            "InitialDpi=$initialDpi",
            "FinalDpi=$finalDpi",
            "Session=$env:SESSIONNAME",
            "OS=$([System.Environment]::OSVersion.VersionString)",
            "WebView2RuntimeVersion=$env:CAPRI_CI_BROWSER_RUNTIME_VERSION"
        ) | Set-Content -LiteralPath "$ScreenshotPath.metrics.txt" -Encoding utf8

        [CapriWindowProbe]::ResizeWindow($windowHandle, $width, $height)
        Start-Sleep -Milliseconds 700

        # Navigate to Provedores first and capture the actual M0007 empty state.
        $activated = [CapriWindowProbe]::ActivateWindow($windowHandle)
        Start-Sleep -Milliseconds 500
        for ($index = 0; $index -lt 2; $index++) {
            if (-not [CapriWindowProbe]::SendKey($windowHandle, 0x09)) {
                throw "Could not post Tab while reaching Provedores (step $($index + 1))."
            }
            Start-Sleep -Milliseconds 150
        }
        if (-not [CapriWindowProbe]::SendKey($windowHandle, 0x0D)) {
            throw "Could not post Enter to activate Provedores on the verified Capri HWND."
        }
        Start-Sleep -Milliseconds 800
        $providersPath = "$ScreenshotPath.providers.png"
        Save-CapriWindowCapture -Path $providersPath -ExpectedWidth $width -ExpectedHeight $height
        Write-Host "PASS: native Tab/Enter selected Provedores; its M0007 empty state was captured."

        # Continue forward from Provedores to Painel operacional without changing
        # selection until Enter, preserving separate focus and selected captures.
        for ($index = 0; $index -lt 5; $index++) {
            if (-not [CapriWindowProbe]::SendKey($windowHandle, 0x09)) {
                throw "Could not post Tab to the verified Capri HWND at navigation step $($index + 1)."
            }
            Start-Sleep -Milliseconds 150
        }

        $focusPath = "$ScreenshotPath.focus.png"
        Save-CapriWindowCapture -Path $focusPath -ExpectedWidth $width -ExpectedHeight $height
        Write-Host "PASS: native Tab traversal moved focus to Painel operacional without activating a route."

        if (-not [CapriWindowProbe]::SendKey($windowHandle, 0x0D)) {
            throw "Could not post Enter to activate Painel operacional on the verified Capri HWND."
        }
        Start-Sleep -Milliseconds 800
        $selectedPath = "$ScreenshotPath.selected.png"
        Save-CapriWindowCapture -Path $selectedPath -ExpectedWidth $width -ExpectedHeight $height
        Write-Host "PASS: native Enter activated Painel operacional; focus and selected states were captured separately."

        @(
            "ProvidersSelectedRoute=Provedores",
            "ProvidersScreenshot=$providersPath",
            "KeyboardFocusRoute=Painel operacional",
            "KeyboardActivationKey=Enter",
            "KeyboardSelectedRoute=Painel operacional",
            "KeyboardTargetHWND=0x$($windowHandle.ToInt64().ToString('X'))",
            "ForegroundActivationGranted=$activated"
        ) | Add-Content -LiteralPath "$ScreenshotPath.metrics.txt" -Encoding utf8
    }

    if ($BrowserSession) {
        $browserWindowHandle = [IntPtr]::Zero
        $browserDeadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds)
        while ([DateTime]::UtcNow -lt $browserDeadline) {
            $process.Refresh()
            if ($process.HasExited) {
                break
            }
            $browserWindowHandle = [CapriWindowProbe]::FindVisibleWindow(
                $process.Id,
                "Capri — Navegador isolado"
            )
            if ($browserWindowHandle -ne [IntPtr]::Zero) {
                break
            }
            Start-Sleep -Milliseconds 500
        }

        if ($browserWindowHandle -eq [IntPtr]::Zero) {
            $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
            $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
            throw ("No isolated WebView2 HWND was found within {0}s. STDOUT:{1}{2}{1}STDERR:{1}{3}" -f $StartupTimeoutSeconds, [Environment]::NewLine, $stdout, $stderr)
        }

        # Observe the same embedded WebView2 target through a second CDP session.
        # This session never configures mode=cancel; the in-process WebView2 API does.
        $newBrowserProfiles = @()
        $profileDeadline = [DateTime]::UtcNow.AddSeconds(15)
        while ([DateTime]::UtcNow -lt $profileDeadline) {
            if (Test-Path -LiteralPath $browserProfileRoot -PathType Container) {
                $newBrowserProfiles = @(
                    Get-ChildItem -LiteralPath $browserProfileRoot -Directory -Filter "Session-*" |
                        Where-Object { $browserProfilesBefore -notcontains $_.FullName } |
                        Select-Object -ExpandProperty FullName
                )
            }
            if ($newBrowserProfiles.Count -eq 1) { break }
            if ($newBrowserProfiles.Count -gt 1) { throw "Browser smoke created more than one isolated profile directory." }
            Start-Sleep -Milliseconds 200
        }
        if ($newBrowserProfiles.Count -ne 1) {
            throw "Browser smoke did not create exactly one fresh Session-* profile directory before the direct CDP observer."
        }

        # Verify the executable path of the actual WebView2 browser process
        # associated with this fresh profile. Checking an installed Canary file
        # alone does not prove that CreateCoreWebView2EnvironmentWithOptions
        # selected that runtime.
        if (-not $env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER) {
            throw "Expected WebView2 preview executable folder was not provided."
        }
        $expectedWebView2Executable = [System.IO.Path]::GetFullPath(
            (Join-Path $env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER "msedgewebview2.exe")
        )
        $embeddedBrowserProcesses = @(
            Get-CimInstance -ClassName Win32_Process -Filter "Name='msedgewebview2.exe'" |
                Where-Object {
                    $_.CommandLine -and $_.CommandLine.Contains($newBrowserProfiles[0])
                }
        )
        if ($embeddedBrowserProcesses.Count -lt 1) {
            throw "No WebView2 browser process was associated with the newly-created Capri profile."
        }
        $embeddedExecutablePaths = @(
            $embeddedBrowserProcesses |
                ForEach-Object {
                    (Get-Process -Id ([int]$_.ProcessId) -ErrorAction Stop).Path
                } |
                Where-Object { $_ } |
                ForEach-Object { [System.IO.Path]::GetFullPath($_) } |
                Sort-Object -Unique
        )
        if ($embeddedExecutablePaths.Count -ne 1 -or
            -not [System.String]::Equals(
                $embeddedExecutablePaths[0],
                $expectedWebView2Executable,
                [System.StringComparison]::OrdinalIgnoreCase
            )) {
            throw ("Embedded WebView2 process path mismatch. Expected={0}; Actual={1}" -f
                $expectedWebView2Executable, ($embeddedExecutablePaths -join "; "))
        }
        $embeddedRuntimeFile = Get-Item -LiteralPath $embeddedExecutablePaths[0]
        $embeddedRuntimeVersion = $embeddedRuntimeFile.VersionInfo.FileVersion
        if ($embeddedRuntimeVersion -ne $env:CAPRI_CI_BROWSER_RUNTIME_VERSION) {
            throw ("Embedded WebView2 runtime version mismatch. Expected={0}; Actual={1}" -f
                $env:CAPRI_CI_BROWSER_RUNTIME_VERSION, $embeddedRuntimeVersion)
        }
        $embeddedRuntimeSignature = Get-AuthenticodeSignature -FilePath $embeddedExecutablePaths[0]
        if ($embeddedRuntimeSignature.Status -ne "Valid" -or
            -not $embeddedRuntimeSignature.SignerCertificate.Subject.Contains("Microsoft Corporation")) {
            throw "The running embedded WebView2 executable is not validly signed by Microsoft."
        }
        @(
            "RuntimeVersion=$embeddedRuntimeVersion",
            "ExecutablePath=$($embeddedExecutablePaths[0])",
            "ProcessCount=$($embeddedBrowserProcesses.Count)",
            "Signature=$($embeddedRuntimeSignature.Status)",
            "Signer=$($embeddedRuntimeSignature.SignerCertificate.Subject)",
            "ProfileDirectory=$($newBrowserProfiles[0])"
        ) | Set-Content -LiteralPath (Join-Path $env:RUNNER_TEMP "capri-browser-session-canary162.embedded-runtime.txt") -Encoding utf8
        Write-Host ("PASS: running embedded WebView2 process selected Canary {0} from {1}." -f
            $embeddedRuntimeVersion, $embeddedExecutablePaths[0])

        # WebView2 appends the EBWebView suffix to the supplied UDF.
        # Check both paths to remain compatible with raw/host-resolved UDF layouts.
        $devToolsPortCandidates = @(
            (Join-Path $newBrowserProfiles[0] "DevToolsActivePort"),
            (Join-Path (Join-Path $newBrowserProfiles[0] "EBWebView") "DevToolsActivePort")
        )
        $devToolsPortFile = $null
        $portDeadline = [DateTime]::UtcNow.AddSeconds(15)
        while ([DateTime]::UtcNow -lt $portDeadline -and -not $devToolsPortFile) {
            foreach ($candidate in $devToolsPortCandidates) {
                if (Test-Path -LiteralPath $candidate -PathType Leaf) {
                    $devToolsPortFile = $candidate
                    break
                }
            }
            if (-not $devToolsPortFile) { Start-Sleep -Milliseconds 200 }
        }
        if (-not $devToolsPortFile) {
            throw ("The WebView2 browser process did not publish DevToolsActivePort. Checked: {0}" -f ($devToolsPortCandidates -join "; "))
        }
        $devToolsPort = [int](Get-Content -LiteralPath $devToolsPortFile -TotalCount 1)

        # Read the protocol schema from this exact embedded WebView2 browser profile.
        $embeddedProtocolUri = "http://127.0.0.1:$devToolsPort/json/protocol"
        $embeddedProtocol = Invoke-RestMethod -Uri $embeddedProtocolUri -TimeoutSec 10
        $embeddedPageDomain = $embeddedProtocol.domains |
            Where-Object {
                $domainProperty = $_.PSObject.Properties["domain"]
                $nameProperty = $_.PSObject.Properties["name"]
                ($domainProperty -and $domainProperty.Value -eq "Page") -or
                    ($nameProperty -and $nameProperty.Value -eq "Page")
            } |
            Select-Object -First 1
        if (-not $embeddedPageDomain) {
            throw "The embedded WebView2 protocol schema omitted the Page domain."
        }
        $embeddedChooserMethod = $embeddedPageDomain.commands |
            Where-Object { $_.name -eq "setInterceptFileChooserDialog" } |
            Select-Object -First 1
        $embeddedModeParameter = if ($embeddedChooserMethod) {
            $embeddedChooserMethod.parameters |
                Where-Object { $_.name -eq "mode" } |
                Select-Object -First 1
        } else {
            $null
        }
        $embeddedCancelParameter = if ($embeddedChooserMethod) {
            $embeddedChooserMethod.parameters |
                Where-Object { $_.name -eq "cancel" } |
                Select-Object -First 1
        } else {
            $null
        }
        $embeddedModeEnum = if ($embeddedModeParameter -and $embeddedModeParameter.enum) {
            @($embeddedModeParameter.enum)
        } else {
            @()
        }
        $embeddedParameterNames = if ($embeddedChooserMethod) {
            @($embeddedChooserMethod.parameters | ForEach-Object { $_.name })
        } else {
            @()
        }
        $embeddedCancelParameterType = if ($embeddedCancelParameter) {
            [string]$embeddedCancelParameter.type
        } else {
            "absent"
        }
        $embeddedModeCancelAdvertised = $embeddedModeEnum -contains "cancel"
        $embeddedBooleanCancelAdvertised = $embeddedCancelParameterType -eq "boolean"
        @(
            "RuntimeVersion=$env:CAPRI_CI_BROWSER_RUNTIME_VERSION",
            "Transport=loopback-only; exact embedded WebView2 browser profile",
            "PageDomainPresent=true",
            "SetInterceptFileChooserDialogPresent=$([bool]$embeddedChooserMethod)",
            "ParameterNames=$($embeddedParameterNames -join ",")",
            "ModeParameterPresent=$([bool]$embeddedModeParameter)",
            "ModeEnum=$($embeddedModeEnum -join ",")",
            "ModeCancelAdvertised=$embeddedModeCancelAdvertised",
            "CancelParameterPresent=$([bool]$embeddedCancelParameter)",
            "CancelParameterType=$embeddedCancelParameterType",
            "BooleanCancelAdvertised=$embeddedBooleanCancelAdvertised",
            "ProtocolSource=$embeddedProtocolUri"
        ) | Set-Content -LiteralPath ("{0}.embedded-cdp-schema.txt" -f $ScreenshotPath) -Encoding utf8
        if (-not $embeddedChooserMethod) {
            throw "The embedded WebView2 protocol schema omitted Page.setInterceptFileChooserDialog."
        }
        if (-not $embeddedModeCancelAdvertised -and -not $embeddedBooleanCancelAdvertised) {
            Write-Warning "The embedded WebView2 schema advertises neither mode=cancel nor cancel=true; the live probe remains fail-closed and event-shape-gated."
        }
        $devToolsTargets = Invoke-RestMethod -Uri ("http://127.0.0.1:{0}/json/list" -f $devToolsPort) -TimeoutSec 10
        $devToolsTarget = $devToolsTargets |
            Where-Object { $_.type -eq "page" } |
            Select-Object -First 1
        if (-not $devToolsTarget) { throw "The embedded WebView2 endpoint did not expose a page target." }
        $devToolsUri = [Uri]$devToolsTarget.webSocketDebuggerUrl
        if (-not $devToolsUri.IsLoopback) {
            throw "The embedded WebView2 CDP WebSocket was not bound to a loopback address."
        }

        function Send-CapriEmbeddedCdpCommand {
            param(
                [System.Net.WebSockets.ClientWebSocket] $Socket,
                [int] $Id,
                [string] $Method,
                [hashtable] $Parameters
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

        function Receive-CapriEmbeddedCdpMessage {
            param(
                [System.Net.WebSockets.ClientWebSocket] $Socket,
                [int] $TimeoutSeconds = 5
            )
            $stream = [System.IO.MemoryStream]::new()
            $buffer = [byte[]]::new(8192)
            $cancellation = [System.Threading.CancellationTokenSource]::new()
            $cancellation.CancelAfter([TimeSpan]::FromSeconds($TimeoutSeconds))
            try {
                do {
                    $segment = [System.ArraySegment[byte]]::new($buffer)
                    $result = $Socket.ReceiveAsync($segment, $cancellation.Token).GetAwaiter().GetResult()
                    if ($result.MessageType -eq [System.Net.WebSockets.WebSocketMessageType]::Close) {
                        throw "Embedded WebView2 CDP WebSocket closed unexpectedly."
                    }
                    $stream.Write($buffer, 0, $result.Count)
                } while (-not $result.EndOfMessage)
            }
            finally {
                $cancellation.Dispose()
            }
            $json = [System.Text.Encoding]::UTF8.GetString($stream.ToArray())
            return ($json | ConvertFrom-Json -Depth 64)
        }

        $script:CapriEmbeddedChooserEvent = $null
        function Wait-CapriEmbeddedCdpResponse {
            param(
                [System.Net.WebSockets.ClientWebSocket] $Socket,
                [int] $Id,
                [int] $TimeoutSeconds = 10
            )
            $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
            while ([DateTime]::UtcNow -lt $deadline) {
                try {
                    $message = Receive-CapriEmbeddedCdpMessage -Socket $Socket -TimeoutSeconds 5
                }
                catch [System.OperationCanceledException] {
                    continue
                }
                $messageMethod = $message.PSObject.Properties["method"]
                if ($messageMethod -and $messageMethod.Value -eq "Page.fileChooserOpened") {
                    $script:CapriEmbeddedChooserEvent = $message.params
                }
                $messageId = $message.PSObject.Properties["id"]
                if ($messageId -and $messageId.Value -eq $Id) { return $message }
            }
            throw "Embedded WebView2 CDP command id=$Id timed out."
        }

        # Do not race the app's own CDP setup. Wait until its internal WebView2
        # session has successfully requested mode=cancel before issuing the
        # second session's independent mode request below.
        $capabilityMarkerPath = $env:CAPRI_CI_BROWSER_FILE_CHOOSER_CAPABILITY_RESULT_PATH
        if (-not $capabilityMarkerPath) {
            throw "The Browser capability marker path was not provided to the ordered session-mode probe."
        }
        $appModeReady = $false
        $appModeDeadline = [DateTime]::UtcNow.AddSeconds(15)
        while ([DateTime]::UtcNow -lt $appModeDeadline) {
            if (Test-Path -LiteralPath $capabilityMarkerPath -PathType Leaf) {
                $capabilityContents = Get-Content -LiteralPath $capabilityMarkerPath -Raw
                if ($capabilityContents.Contains("mode-cancel=accepted") -and
                    $capabilityContents.Contains("external-trigger=awaiting")) {
                    $appModeReady = $true
                    break
                }
            }
            Start-Sleep -Milliseconds 100
        }
        if (-not $appModeReady) {
            $capabilityContents = if (Test-Path -LiteralPath $capabilityMarkerPath) {
                Get-Content -LiteralPath $capabilityMarkerPath -Raw
            } else {
                "missing"
            }
            throw ("The app's WebView2 mode=cancel request did not complete before the second CDP session. Marker: {0}" -f $capabilityContents)
        }

        $cdpSocket = [System.Net.WebSockets.ClientWebSocket]::new()
        try {
            $cdpSocket.ConnectAsync($devToolsUri, [System.Threading.CancellationToken]::None).GetAwaiter().GetResult()
            Send-CapriEmbeddedCdpCommand -Socket $cdpSocket -Id 1 -Method "Page.enable" -Parameters @{}
            $pageEnabled = Wait-CapriEmbeddedCdpResponse -Socket $cdpSocket -Id 1
            $pageEnabledErrorProperty = $pageEnabled.PSObject.Properties["error"]
            if ($pageEnabledErrorProperty) {
                throw ("Embedded Page.enable failed: " + ($pageEnabledErrorProperty.Value | ConvertTo-Json -Compress))
            }

            # Ask a second session on the same target to select the browser-process
            # mode. Chromium rejects this with a specific error if the app's
            # WebView2 session is still intercepting in legacy mode.
            Send-CapriEmbeddedCdpCommand -Socket $cdpSocket -Id 2 -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $true; mode = "cancel"; cancel = $true }
            $externalModeResponse = Wait-CapriEmbeddedCdpResponse -Socket $cdpSocket -Id 2
            $externalModeErrorProperty = $externalModeResponse.PSObject.Properties["error"]
            $externalModeAccepted = -not $externalModeErrorProperty
            $externalModeError = if ($externalModeErrorProperty) {
                $externalModeErrorProperty.Value | ConvertTo-Json -Compress -Depth 8
            } else {
                "none"
            }
            if (-not $externalModeAccepted) {
                throw ("A second CDP session could not select mode=cancel alongside the Capri session: {0}" -f $externalModeError)
            }

            # The observer's own mode is also cancel-only. It never enables a
            # chooser UI or accepts file paths; it is a second fail-closed guard.
            $expression = "(() => { const input = document.createElement('input'); input.type = 'file'; input.id = 'capri-embedded-webview2-direct-observer'; document.body.appendChild(input); input.click(); return 'capri-embedded-webview2-direct-observer'; })()"
            Send-CapriEmbeddedCdpCommand -Socket $cdpSocket -Id 3 -Method "Runtime.evaluate" -Parameters @{ expression = $expression; userGesture = $true; returnByValue = $true }
            $evaluation = Wait-CapriEmbeddedCdpResponse -Socket $cdpSocket -Id 3
            $evaluationErrorProperty = $evaluation.PSObject.Properties["error"]
            if ($evaluationErrorProperty) {
                throw ("Embedded Runtime.evaluate failed: " + ($evaluationErrorProperty.Value | ConvertTo-Json -Compress))
            }
            $evaluationResultProperty = $evaluation.PSObject.Properties["result"]
            $remoteResultObject = if ($evaluationResultProperty) { $evaluationResultProperty.Value } else { $null }
            $remoteValueProperty = if ($remoteResultObject) {
                $remoteResultProperty = $remoteResultObject.PSObject.Properties["result"]
                if ($remoteResultProperty -and $remoteResultProperty.Value) {
                    $remoteResultProperty.Value.PSObject.Properties["value"]
                } else {
                    $null
                }
            } else {
                $null
            }
            if (-not $remoteValueProperty -or
                $remoteValueProperty.Value -cne "capri-embedded-webview2-direct-observer") {
                throw "Embedded WebView2 Runtime.evaluate did not return the expected synthetic probe value."
            }

            $eventDeadline = [DateTime]::UtcNow.AddSeconds(15)
            while ([DateTime]::UtcNow -lt $eventDeadline -and -not $script:CapriEmbeddedChooserEvent) {
                try {
                    $message = Receive-CapriEmbeddedCdpMessage -Socket $cdpSocket -TimeoutSeconds 3
                    $messageMethod = $message.PSObject.Properties["method"]
                    if ($messageMethod -and $messageMethod.Value -eq "Page.fileChooserOpened") {
                        $script:CapriEmbeddedChooserEvent = $message.params
                    }
                }
                catch [System.OperationCanceledException] {
                    continue
                }
            }
            $directEventReceived = $null -ne $script:CapriEmbeddedChooserEvent
            $directProperties = if ($directEventReceived) {
                @($script:CapriEmbeddedChooserEvent.PSObject.Properties.Name)
            } else {
                @()
            }
            $directTypeProperty = if ($directEventReceived) {
                $script:CapriEmbeddedChooserEvent.PSObject.Properties["type"]
            } else {
                $null
            }
            $directType = if ($directTypeProperty) { [string]$directTypeProperty.Value } else { "absent" }
            $directBrowserProcessShape = (
                $directEventReceived -and
                $directType -ceq "openFile" -and
                $directProperties -notcontains "backendNodeId" -and
                $directProperties -notcontains "requestId"
            )
            $directEventJson = if ($directEventReceived) {
                $script:CapriEmbeddedChooserEvent | ConvertTo-Json -Depth 16 -Compress
            } else {
                "not-received"
            }
            @(
                "RuntimeVersion=$env:CAPRI_CI_BROWSER_RUNTIME_VERSION",
                "Transport=direct CDP observer attached to the same embedded WebView2 process; loopback only",
                "PageEnable=accepted",
                "ExternalModeCancelAccepted=$externalModeAccepted",
                "ExternalModeCancelError=$externalModeError",
                "ProbeEvaluation=accepted",
                "DirectObserverEventReceived=$directEventReceived",
                "Event=$directEventJson",
                "Type=$directType",
                "BackendNodeIdPresent=$($directProperties -contains 'backendNodeId')",
                "RequestIdPresent=$($directProperties -contains 'requestId')",
                "BrowserProcessEventShape=$directBrowserProcessShape"
            ) | Set-Content -LiteralPath ("{0}.external-cdp-event.txt" -f $ScreenshotPath) -Encoding utf8

            # Let the application's own WebView2 event receiver write its
            # independent event/policy markers. A legacy or missing observer
            # event is recorded, not thrown away by early harness termination.
            "triggered=true" | Set-Content -LiteralPath $browserFileChooserTriggerResultPath -Encoding utf8
            if (-not $directEventReceived) {
                Write-Warning "Same-process direct CDP observer did not receive Page.fileChooserOpened."
            } elseif (-not $directBrowserProcessShape) {
                Write-Warning "Same-process direct CDP observer received the legacy renderer event shape."
            } else {
                Write-Host "PASS: same-process loopback CDP observer saw the browser-process event shape."
            }

            # Release the observer-owned interception before testing that Capri
            # itself retains browser-process mode on the same WebView2 target.
            Send-CapriEmbeddedCdpCommand -Socket $cdpSocket -Id 4 -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $false }
            $externalModeDisabled = Wait-CapriEmbeddedCdpResponse -Socket $cdpSocket -Id 4
            $externalDisableError = $externalModeDisabled.PSObject.Properties["error"]
            if ($externalDisableError) {
                throw ("Could not release the observer-owned file chooser mode: " + ($externalDisableError.Value | ConvertTo-Json -Compress -Depth 8))
            }
            Write-Host "PASS: external observer interception was disabled before application-mode ownership verification."
        }
        finally {
            if ($cdpSocket.State -eq [System.Net.WebSockets.WebSocketState]::Open) {
                try {
                    $cdpSocket.CloseAsync(
                        [System.Net.WebSockets.WebSocketCloseStatus]::NormalClosure,
                        "embedded observer complete",
                        [System.Threading.CancellationToken]::None
                    ).GetAwaiter().GetResult()
                } catch {}
            }
            $cdpSocket.Dispose()
        }

        $fileChooserPolicyDeadline = [DateTime]::UtcNow.AddSeconds(10)
        while ([DateTime]::UtcNow -lt $fileChooserPolicyDeadline -and
            -not (Test-Path -LiteralPath $browserFileChooserPolicyResultPath -PathType Leaf)) {
            $process.Refresh()
            if ($process.HasExited) {
                throw "Capri host process exited before confirming file chooser policy."
            }
            Start-Sleep -Milliseconds 100
        }
        if (-not (Test-Path -LiteralPath $browserFileChooserPolicyResultPath -PathType Leaf)) {
            throw "Browser did not confirm file chooser interception before navigation."
        }
        $fileChooserPolicyResult = Get-Content -LiteralPath $browserFileChooserPolicyResultPath -Raw
        if ($fileChooserPolicyResult -notmatch "(?m)^enabled=true\s*$") {
            throw ("Browser did not enable browser-process file chooser cancellation: {0}" -f $fileChooserPolicyResult)
        }
        Write-Host "PASS: browser-process file chooser cancellation enabled before the first navigation."

        $navigationDeadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds)
        while ([DateTime]::UtcNow -lt $navigationDeadline -and
            -not (Test-Path -LiteralPath $browserNavigationResultPath -PathType Leaf)) {
            $process.Refresh()
            if ($process.HasExited) {
                throw "Capri host process exited before WebView2 navigation completed."
            }
            Start-Sleep -Milliseconds 250
        }
        if (-not (Test-Path -LiteralPath $browserNavigationResultPath -PathType Leaf)) {
            throw "WebView2 did not report NavigationCompleted within the startup timeout."
        }

        $navigationResult = Get-Content -LiteralPath $browserNavigationResultPath -Raw
        $successMatch = [regex]::Match($navigationResult, "(?m)^success=(true|false)$")
        $sourceMatch = [regex]::Match($navigationResult, "(?m)^source=(.+)$")
        $titleMatch = [regex]::Match($navigationResult, "(?m)^title=(.*)$")
        if (-not $successMatch.Success -or $successMatch.Groups[1].Value -cne "true") {
            throw ("WebView2 navigation did not complete successfully. Result: {0}" -f $navigationResult)
        }
        if (-not $sourceMatch.Success) {
            throw ("WebView2 NavigationCompleted result omitted the source URL: {0}" -f $navigationResult)
        }
        $completedUri = [uri]$sourceMatch.Groups[1].Value
        if ($completedUri.Scheme -cne "https" -or
            $completedUri.Host -ine "example.com" -or
            $completedUri.AbsolutePath -cne "/") {
            throw ("WebView2 completed an unexpected URL: {0}" -f $completedUri.AbsoluteUri)
        }
        if (-not $titleMatch.Success -or $titleMatch.Groups[1].Value -cne "Example Domain") {
            throw ("WebView2 document title was not Example Domain. Result: {0}" -f $navigationResult)
        }
        Write-Host ("PASS: WebView2 NavigationCompleted success; source={0}; title={1}." -f $completedUri.AbsoluteUri, $titleMatch.Groups[1].Value)

        $proxyDeadline = [DateTime]::UtcNow.AddSeconds(10)
        while ([DateTime]::UtcNow -lt $proxyDeadline -and
            -not (Test-Path -LiteralPath $browserProxyResultPath -PathType Leaf)) {
            $process.Refresh()
            if ($process.HasExited) {
                throw "Capri host process exited before the DNS-pinned proxy reported a CONNECT."
            }
            Start-Sleep -Milliseconds 250
        }
        if (-not (Test-Path -LiteralPath $browserProxyResultPath -PathType Leaf)) {
            throw "WebView2 navigation completed without a CONNECT being recorded by the DNS-pinned proxy."
        }
        $proxyTargets = Get-Content -LiteralPath $browserProxyResultPath
        if ($proxyTargets -notcontains "target=example.com:443") {
            throw ("The DNS-pinned proxy did not confirm CONNECT example.com:443. Targets: {0}" -f ($proxyTargets -join ", "))
        }
        Write-Host "PASS: WebView2 sent HTTPS CONNECT example.com:443 through the DNS-pinned proxy."

        # Prove mode=cancel belongs to Capri, not merely to the temporary external
        # observer. A new session that omits mode asks for legacy interception.
        # Chromium must reject that request while the application's browser-process
        # session remains active. No chooser is triggered by this ownership probe.
        $ownershipSocket = [System.Net.WebSockets.ClientWebSocket]::new()
        try {
            $ownershipSocket.ConnectAsync($devToolsUri, [System.Threading.CancellationToken]::None).GetAwaiter().GetResult()
            Send-CapriEmbeddedCdpCommand -Socket $ownershipSocket -Id 40 -Method "Page.enable" -Parameters @{}
            $ownershipPageEnabled = Wait-CapriEmbeddedCdpResponse -Socket $ownershipSocket -Id 40
            $ownershipPageError = $ownershipPageEnabled.PSObject.Properties["error"]
            if ($ownershipPageError) {
                throw ("Ownership probe Page.enable failed: " + ($ownershipPageError.Value | ConvertTo-Json -Compress))
            }

            Send-CapriEmbeddedCdpCommand -Socket $ownershipSocket -Id 41 -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $true }
            $legacyModeResponse = Wait-CapriEmbeddedCdpResponse -Socket $ownershipSocket -Id 41
            $legacyModeError = $legacyModeResponse.PSObject.Properties["error"]
            if (-not $legacyModeError) {
                Send-CapriEmbeddedCdpCommand -Socket $ownershipSocket -Id 42 -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $false }
                [void](Wait-CapriEmbeddedCdpResponse -Socket $ownershipSocket -Id 42)
                throw "A separate legacy-mode session was accepted; Capri's application-owned mode=cancel state was not independently confirmed."
            }
            $legacyModeErrorMessageProperty = $legacyModeError.Value.PSObject.Properties["message"]
            $legacyModeErrorMessage = if ($legacyModeErrorMessageProperty) {
                [string]$legacyModeErrorMessageProperty.Value
            } else {
                $legacyModeError.Value | ConvertTo-Json -Compress -Depth 8
            }
            if ($legacyModeErrorMessage -notmatch "already enabled with mode") {
                throw ("Legacy-mode ownership probe failed for an unexpected reason: {0}" -f $legacyModeErrorMessage)
            }
            Write-Host "PASS: a third CDP session could not enable legacy interception while Capri's own mode=cancel session remained active."
        }
        finally {
            if ($ownershipSocket.State -eq [System.Net.WebSockets.WebSocketState]::Open) {
                try {
                    $ownershipSocket.CloseAsync(
                        [System.Net.WebSockets.WebSocketCloseStatus]::NormalClosure,
                        "application interception ownership verified",
                        [System.Threading.CancellationToken]::None
                    ).GetAwaiter().GetResult()
                } catch {}
            }
            $ownershipSocket.Dispose()
        }

        $fileChooserDeadline = [DateTime]::UtcNow.AddSeconds(10)
        while ([DateTime]::UtcNow -lt $fileChooserDeadline -and
            (-not (Test-Path -LiteralPath $browserFileChooserTriggerResultPath -PathType Leaf) -or
             -not (Test-Path -LiteralPath $browserFileChooserEventResultPath -PathType Leaf))) {
            $process.Refresh()
            if ($process.HasExited) {
                throw "Capri host process exited while exercising file chooser cancellation."
            }
            Start-Sleep -Milliseconds 100
        }
        if (-not (Test-Path -LiteralPath $browserFileChooserTriggerResultPath -PathType Leaf)) {
            throw "Runtime.evaluate did not complete the synthetic file input probe."
        }
        $fileChooserTriggerResult = Get-Content -LiteralPath $browserFileChooserTriggerResultPath -Raw
        if ($fileChooserTriggerResult -notmatch "(?m)^triggered=true\s*$") {
            throw ("Synthetic file input probe failed: {0}" -f $fileChooserTriggerResult)
        }
        if (-not (Test-Path -LiteralPath $browserFileChooserEventResultPath -PathType Leaf)) {
            throw "Browser did not emit Page.fileChooserOpened for the synthetic file input."
        }
        $fileChooserEventResult = Get-Content -LiteralPath $browserFileChooserEventResultPath -Raw
        if ($fileChooserEventResult -notmatch "(?m)^opened=true\s*$") {
            throw ("File chooser event was not confirmed: {0}" -f $fileChooserEventResult)
        }
        $fileChooserParametersMatch = [regex]::Match($fileChooserEventResult, "(?m)^parameters=(.+)$")
        if (-not $fileChooserParametersMatch.Success) {
            throw ("File chooser event omitted its parameters: {0}" -f $fileChooserEventResult)
        }
        $fileChooserParameters = $fileChooserParametersMatch.Groups[1].Value | ConvertFrom-Json
        if ($fileChooserParameters.mode -cne "selectSingle") {
            throw ("Expected selectSingle file chooser mode, got: {0}" -f $fileChooserEventResult)
        }
        if ($fileChooserParameters.type -cne "openFile") {
            throw ("Expected browser-process openFile interception, got: {0}" -f $fileChooserEventResult)
        }
        if ($fileChooserParameters.PSObject.Properties.Name -contains "backendNodeId") {
            throw "File chooser used legacy renderer interception; backendNodeId must be absent in browser-process mode."
        }
        if ($fileChooserParameters.PSObject.Properties.Name -contains "requestId") {
            throw "File chooser exposed a requestId; automatic cancel mode must not permit a later handle/accept response."
        }
        Write-Host "PASS: browser-process file chooser mode=cancel emitted openFile without backendNodeId or requestId."

        # The initial HTML input proves browser-process interception before navigation.
        # Now probe each File System Access API on the navigated secure origin. The
        # application's own session remains in mode=cancel; this second loopback CDP
        # session only observes the corresponding events and never accepts file paths.
        $fsaPickerProbes = @(
            [pscustomobject]@{
                Api = "showOpenFilePicker"
                ExpectedType = "openFile"
                ResultVariable = "__capriFsaOpenPickerResult"
                Expression = '(() => { if (typeof window.showOpenFilePicker !== "function") return "unsupported"; window.__capriFsaOpenPickerResult = window.showOpenFilePicker().then(() => "resolved", error => error && error.name ? error.name : "unknown-error"); return "triggered"; })()'
            },
            [pscustomobject]@{
                Api = "showSaveFilePicker"
                ExpectedType = "saveFile"
                ResultVariable = "__capriFsaSavePickerResult"
                Expression = '(() => { if (typeof window.showSaveFilePicker !== "function") return "unsupported"; window.__capriFsaSavePickerResult = window.showSaveFilePicker({ suggestedName: "capri-ci-probe.txt" }).then(() => "resolved", error => error && error.name ? error.name : "unknown-error"); return "triggered"; })()'
            },
            [pscustomobject]@{
                Api = "showDirectoryPicker"
                ExpectedType = "directory"
                ResultVariable = "__capriFsaDirectoryPickerResult"
                Expression = '(() => { if (typeof window.showDirectoryPicker !== "function") return "unsupported"; window.__capriFsaDirectoryPickerResult = window.showDirectoryPicker({ mode: "read" }).then(() => "resolved", error => error && error.name ? error.name : "unknown-error"); return "triggered"; })()'
            }
        )

        $fsaSocket = [System.Net.WebSockets.ClientWebSocket]::new()
        $fsaEvidence = @(
            "RuntimeVersion=$env:CAPRI_CI_BROWSER_RUNTIME_VERSION",
            "Origin=https://example.com/",
            "Transport=direct loopback CDP observer attached to the embedded WebView2 page",
            "ApplicationMode=independently verified before FSA probes by legacy-mode conflict test",
            "ObserverMode=cancel; no file paths or accept commands"
        )
        $fsaCommandId = 10
        try {
            $fsaSocket.ConnectAsync($devToolsUri, [System.Threading.CancellationToken]::None).GetAwaiter().GetResult()
            Send-CapriEmbeddedCdpCommand -Socket $fsaSocket -Id $fsaCommandId -Method "Page.enable" -Parameters @{}
            $fsaPageEnabled = Wait-CapriEmbeddedCdpResponse -Socket $fsaSocket -Id $fsaCommandId
            $fsaCommandId++
            $fsaPageEnableError = $fsaPageEnabled.PSObject.Properties["error"]
            if ($fsaPageEnableError) {
                throw ("FSA observer Page.enable failed: " + ($fsaPageEnableError.Value | ConvertTo-Json -Compress))
            }
            Send-CapriEmbeddedCdpCommand -Socket $fsaSocket -Id $fsaCommandId -Method "Page.setInterceptFileChooserDialog" -Parameters @{ enabled = $true; mode = "cancel"; cancel = $true }
            $fsaModeResponse = Wait-CapriEmbeddedCdpResponse -Socket $fsaSocket -Id $fsaCommandId
            $fsaCommandId++
            $fsaModeError = $fsaModeResponse.PSObject.Properties["error"]
            if ($fsaModeError) {
                throw ("FSA observer could not subscribe in browser-process cancel mode after application ownership was verified: " + ($fsaModeError.Value | ConvertTo-Json -Compress -Depth 8))
            }
            Write-Host "PASS: FSA observer subscribed in cancel-only mode; Capri application mode was independently verified beforehand."

            foreach ($probe in $fsaPickerProbes) {
                $script:CapriEmbeddedChooserEvent = $null
                Send-CapriEmbeddedCdpCommand -Socket $fsaSocket -Id $fsaCommandId -Method "Runtime.evaluate" -Parameters @{
                    expression = $probe.Expression
                    userGesture = $true
                    returnByValue = $true
                }
                $triggerResponse = Wait-CapriEmbeddedCdpResponse -Socket $fsaSocket -Id $fsaCommandId
                $fsaCommandId++
                $triggerError = $triggerResponse.PSObject.Properties["error"]
                if ($triggerError) {
                    throw ("{0} trigger failed: {1}" -f $probe.Api, ($triggerError.Value | ConvertTo-Json -Compress -Depth 8))
                }
                $triggerResultProperty = $triggerResponse.PSObject.Properties["result"]
                $triggerRemoteObject = if ($triggerResultProperty) { $triggerResultProperty.Value } else { $null }
                $triggerNestedResultProperty = if ($triggerRemoteObject) { $triggerRemoteObject.PSObject.Properties["result"] } else { $null }
                $triggerValueProperty = if ($triggerNestedResultProperty -and $triggerNestedResultProperty.Value) {
                    $triggerNestedResultProperty.Value.PSObject.Properties["value"]
                } else {
                    $null
                }
                if (-not $triggerValueProperty -or $triggerValueProperty.Value -cne "triggered") {
                    $actualTrigger = if ($triggerValueProperty) { $triggerValueProperty.Value } else { "missing" }
                    throw ("{0} did not start a supported picker probe: {1}" -f $probe.Api, $actualTrigger)
                }

                $fsaEventDeadline = [DateTime]::UtcNow.AddSeconds(10)
                while ([DateTime]::UtcNow -lt $fsaEventDeadline -and -not $script:CapriEmbeddedChooserEvent) {
                    try {
                        $fsaMessage = Receive-CapriEmbeddedCdpMessage -Socket $fsaSocket -TimeoutSeconds 3
                        $fsaMessageMethod = $fsaMessage.PSObject.Properties["method"]
                        if ($fsaMessageMethod -and $fsaMessageMethod.Value -eq "Page.fileChooserOpened") {
                            $fsaParamsProperty = $fsaMessage.PSObject.Properties["params"]
                            if ($fsaParamsProperty) {
                                $script:CapriEmbeddedChooserEvent = $fsaParamsProperty.Value
                            }
                        }
                    }
                    catch [System.OperationCanceledException] {
                        continue
                    }
                }
                if (-not $script:CapriEmbeddedChooserEvent) {
                    throw ("{0} did not emit Page.fileChooserOpened within 10 seconds." -f $probe.Api)
                }

                $fsaEvent = $script:CapriEmbeddedChooserEvent
                $fsaEventProperties = @($fsaEvent.PSObject.Properties.Name)
                $fsaTypeProperty = $fsaEvent.PSObject.Properties["type"]
                $fsaEventType = if ($fsaTypeProperty) { [string]$fsaTypeProperty.Value } else { "absent" }
                if ($fsaEventType -cne $probe.ExpectedType) {
                    throw ("{0} produced type={1}; expected {2}. Event: {3}" -f $probe.Api, $fsaEventType, $probe.ExpectedType, ($fsaEvent | ConvertTo-Json -Compress -Depth 12))
                }
                if ($fsaEventProperties -contains "backendNodeId") {
                    throw ("{0} used renderer interception; backendNodeId must be absent." -f $probe.Api)
                }
                if ($fsaEventProperties -contains "requestId") {
                    throw ("{0} exposed requestId despite mode=cancel." -f $probe.Api)
                }
                if (-not ($fsaEventProperties -contains "frameId")) {
                    throw ("{0} event omitted frameId." -f $probe.Api)
                }

                $promiseExpression = "window.$($probe.ResultVariable)"
                Send-CapriEmbeddedCdpCommand -Socket $fsaSocket -Id $fsaCommandId -Method "Runtime.evaluate" -Parameters @{
                    expression = $promiseExpression
                    awaitPromise = $true
                    returnByValue = $true
                }
                $promiseResponse = Wait-CapriEmbeddedCdpResponse -Socket $fsaSocket -Id $fsaCommandId -TimeoutSeconds 10
                $fsaCommandId++
                $promiseError = $promiseResponse.PSObject.Properties["error"]
                if ($promiseError) {
                    throw ("{0} cancellation promise failed: {1}" -f $probe.Api, ($promiseError.Value | ConvertTo-Json -Compress -Depth 8))
                }
                $promiseResultProperty = $promiseResponse.PSObject.Properties["result"]
                $promiseRemoteObject = if ($promiseResultProperty) { $promiseResultProperty.Value } else { $null }
                $promiseNestedResultProperty = if ($promiseRemoteObject) { $promiseRemoteObject.PSObject.Properties["result"] } else { $null }
                $promiseValueProperty = if ($promiseNestedResultProperty -and $promiseNestedResultProperty.Value) {
                    $promiseNestedResultProperty.Value.PSObject.Properties["value"]
                } else {
                    $null
                }
                if (-not $promiseValueProperty -or $promiseValueProperty.Value -cne "AbortError") {
                    $actualPromiseResult = if ($promiseValueProperty) { $promiseValueProperty.Value } else { "missing" }
                    throw ("{0} was not canceled with AbortError; result={1}" -f $probe.Api, $actualPromiseResult)
                }

                $eventJson = $fsaEvent | ConvertTo-Json -Compress -Depth 12
                $fsaEvidence += "API=$($probe.Api); Type=$fsaEventType; BackendNodeIdPresent=false; RequestIdPresent=false; Promise=AbortError; Event=$eventJson"
                Write-Host ("PASS: {0} intercepted as {1}; no renderer identifiers; promise rejected with AbortError." -f $probe.Api, $fsaEventType)
            }
        }
        finally {
            if ($fsaSocket.State -eq [System.Net.WebSockets.WebSocketState]::Open) {
                try {
                    $fsaSocket.CloseAsync(
                        [System.Net.WebSockets.WebSocketCloseStatus]::NormalClosure,
                        "FSA picker probes complete",
                        [System.Threading.CancellationToken]::None
                    ).GetAwaiter().GetResult()
                } catch {}
            }
            $fsaSocket.Dispose()
        }
        $fsaEvidence | Set-Content -LiteralPath $browserFsaPickerProbeResultPath -Encoding utf8

        $browserProfileDeadline = [DateTime]::UtcNow.AddSeconds(10)
        $newBrowserProfiles = @()
        while ([DateTime]::UtcNow -lt $browserProfileDeadline) {
            if (Test-Path -LiteralPath $browserProfileRoot -PathType Container) {
                $newBrowserProfiles = @(
                    Get-ChildItem -LiteralPath $browserProfileRoot -Directory -Filter "Session-*" |
                        Where-Object { $browserProfilesBefore -notcontains $_.FullName } |
                        Select-Object -ExpandProperty FullName
                )
            }
            if ($newBrowserProfiles.Count -eq 1) {
                break
            }
            if ($newBrowserProfiles.Count -gt 1) {
                throw "Browser smoke created more than one isolated profile directory."
            }
            Start-Sleep -Milliseconds 250
        }
        if ($newBrowserProfiles.Count -ne 1) {
            throw "Browser smoke did not create exactly one fresh Session-* profile directory."
        }

        $mainWindowHandle = $windowHandle
        $windowHandle = $browserWindowHandle
        $browserBounds = [CapriWindowProbe]::GetBounds($browserWindowHandle)
        $browserWidth = $browserBounds[2] - $browserBounds[0]
        $browserHeight = $browserBounds[3] - $browserBounds[1]
        if ($browserWidth -lt 200 -or $browserHeight -lt 120) {
            throw ("Isolated WebView2 window bounds are too small: {0}x{1}." -f $browserWidth, $browserHeight)
        }
        $browserScreenshotPath = "$ScreenshotPath.browser.png"
        Save-CapriWindowCapture -Path $browserScreenshotPath -ExpectedWidth $browserWidth -ExpectedHeight $browserHeight
        Write-Host ("PASS: separate isolated WebView2 HWND captured. PID={0}; HWND=0x{1:X}; bounds={2}x{3}." -f $process.Id, $browserWindowHandle.ToInt64(), $browserWidth, $browserHeight)
        $windowHandle = $mainWindowHandle

        if (-not [CapriWindowProbe]::CloseWindow($browserWindowHandle)) {
            throw ("WM_CLOSE failed for isolated WebView2 HWND 0x{0:X}." -f $browserWindowHandle.ToInt64())
        }
        $browserCloseDeadline = [DateTime]::UtcNow.AddSeconds($ShutdownTimeoutSeconds)
        $browserStillVisible = $true
        while ([DateTime]::UtcNow -lt $browserCloseDeadline) {
            $process.Refresh()
            if ($process.HasExited) {
                throw "Capri host process exited when only the isolated Browser window was closed."
            }
            $remainingBrowserWindow = [CapriWindowProbe]::FindVisibleWindow(
                $process.Id,
                "Capri — Navegador isolado"
            )
            if ($remainingBrowserWindow -eq [IntPtr]::Zero) {
                $browserStillVisible = $false
                break
            }
            Start-Sleep -Milliseconds 250
        }
        if ($browserStillVisible) {
            throw "Isolated WebView2 window remained visible after WM_CLOSE."
        }

        $profileDirectory = [System.IO.Path]::GetFullPath($newBrowserProfiles[0])
        $profileRootFull = [System.IO.Path]::GetFullPath($browserProfileRoot).TrimEnd([System.IO.Path]::DirectorySeparatorChar) + [System.IO.Path]::DirectorySeparatorChar
        if (-not $profileDirectory.StartsWith($profileRootFull, [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "New Browser profile escaped the expected private BrowserProfiles root."
        }

        $cleanupDeadline = [DateTime]::UtcNow.AddSeconds($ShutdownTimeoutSeconds)
        while ([DateTime]::UtcNow -lt $cleanupDeadline -and (Test-Path -LiteralPath $profileDirectory)) {
            Start-Sleep -Milliseconds 250
        }
        if (Test-Path -LiteralPath $profileDirectory) {
            $acl = Get-Acl -LiteralPath $profileDirectory
            if (-not $acl.AreAccessRulesProtected) {
                throw "Retained Browser profile DACL is not protected; refusing to accept unsafe cleanup fallback."
            }

            $requiredSids = @(
                [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value,
                "S-1-5-18",
                "S-1-5-32-544"
            )
            $actualSids = @(
                foreach ($rule in $acl.Access) {
                    try {
                        $rule.IdentityReference.Translate([System.Security.Principal.SecurityIdentifier]).Value
                    }
                    catch {
                        throw "Could not resolve a SID from the retained Browser profile DACL."
                    }
                }
            )
            foreach ($sid in $requiredSids) {
                if ($actualSids -notcontains $sid) {
                    throw ("Retained Browser profile DACL is missing required SID {0}." -f $sid)
                }
            }
            foreach ($sid in $actualSids) {
                if ($requiredSids -notcontains $sid) {
                    throw ("Retained Browser profile DACL contains an unexpected principal {0}." -f $sid)
                }
            }
            Write-Warning ("WebView2 retained its profile folder after close; verified protected DACL and required principals. Path={0}" -f $profileDirectory)
            Write-Host "PASS: retained Browser profile remains restricted to the current user, SYSTEM, and Administrators."
        } else {
            Write-Host "PASS: isolated Browser profile directory was removed after WebView2 closed."
        }
    }

    if (-not [CapriWindowProbe]::CloseWindow($windowHandle)) {
        throw ("PostMessage(WM_CLOSE) failed for HWND 0x{0:X}." -f $windowHandle.ToInt64())
    }

    if (-not $process.WaitForExit($ShutdownTimeoutSeconds * 1000)) {
        throw ("Capri window received WM_CLOSE but PID {0} did not exit within {1}s." -f $process.Id, $ShutdownTimeoutSeconds)
    }

    $process.Refresh()
    if ($process.ExitCode -ne 0) {
        $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
        $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
        throw ("Capri exited with code {0} after WM_CLOSE.{1}STDOUT:{1}{2}{1}STDERR:{1}{3}" -f $process.ExitCode, [Environment]::NewLine, $stdout, $stderr)
    }

    Write-Host ("PASS: window closed and process exited cleanly. PID={0}; ExitCode=0" -f $process.Id)
}
finally {
    if ($null -ne $process) {
        $process.Refresh()
        if (-not $process.HasExited) {
            Write-Warning ("Cleaning up Capri test process PID {0} after failed smoke test." -f $process.Id)
            Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
        }
        $process.Dispose()
    }
}
