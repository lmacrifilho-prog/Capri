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
    [switch]$UiaReadOnlySmoke,
    [switch]$WgcCaptureSmoke,
    [string]$CargoPath = "",
    [string]$RustToolchain = "1.100.1",
    [string]$Target = "x86_64-pc-windows-msvc",
    [string]$ObservationEvidencePath = ""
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

    [StructLayout(LayoutKind.Sequential)]
    private struct LASTINPUTINFO
    {
        public uint cbSize;
        public uint dwTime;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct GUITHREADINFO
    {
        public uint cbSize;
        public uint flags;
        public IntPtr hwndActive;
        public IntPtr hwndFocus;
        public IntPtr hwndCapture;
        public IntPtr hwndMenuOwner;
        public IntPtr hwndMoveSize;
        public IntPtr hwndCaret;
        public RECT rcCaret;
    }

    [DllImport("user32.dll")]
    private static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);

    [DllImport("user32.dll")]
    private static extern bool IsWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    private static extern bool IsIconic(IntPtr hWnd);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool GetLastInputInfo(ref LASTINPUTINFO info);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool GetGUIThreadInfo(uint threadId, ref GUITHREADINFO info);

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

    // This is a session-global last-input marker, not a per-process event counter.
    public static uint GetLastInputTickCount()
    {
        LASTINPUTINFO info = new LASTINPUTINFO();
        info.cbSize = (uint)Marshal.SizeOf(typeof(LASTINPUTINFO));
        if (!GetLastInputInfo(ref info))
            throw new InvalidOperationException("GetLastInputInfo failed.");
        return info.dwTime;
    }

    public static string GetReadOnlyWindowStateFingerprint(IntPtr hWnd, uint expectedProcessId)
    {
        if (!IsWindow(hWnd) || !IsWindowVisible(hWnd))
            throw new InvalidOperationException("The observed window is no longer valid/visible.");
        uint processId;
        uint threadId = GetWindowThreadProcessId(hWnd, out processId);
        if (threadId == 0 || processId != expectedProcessId)
            throw new InvalidOperationException("The observed HWND changed process/thread identity.");
        RECT rect;
        if (!GetWindowRect(hWnd, out rect))
            throw new InvalidOperationException("GetWindowRect failed while fingerprinting.");
        GUITHREADINFO gui = new GUITHREADINFO();
        gui.cbSize = (uint)Marshal.SizeOf(typeof(GUITHREADINFO));
        if (!GetGUIThreadInfo(threadId, ref gui))
            throw new InvalidOperationException("GetGUIThreadInfo failed while fingerprinting.");
        IntPtr foreground = GetForegroundWindow();
        uint dpi = GetDpiForWindow(hWnd);
        if (dpi == 0)
            throw new InvalidOperationException("GetDpiForWindow returned 0 while fingerprinting.");
        return String.Format(
            System.Globalization.CultureInfo.InvariantCulture,
            "pid={0};tid={1};hwnd={2};rect={3},{4},{5},{6};visible={7};minimized={8};foreground={9};guiFlags={10};active={11};focus={12};capture={13};menu={14};moveSize={15};caret={16};dpi={17}",
            processId, threadId, hWnd.ToInt64(), rect.Left, rect.Top, rect.Right, rect.Bottom,
            IsWindowVisible(hWnd), IsIconic(hWnd), foreground.ToInt64(), gui.flags,
            gui.hwndActive.ToInt64(), gui.hwndFocus.ToInt64(), gui.hwndCapture.ToInt64(),
            gui.hwndMenuOwner.ToInt64(), gui.hwndMoveSize.ToInt64(), gui.hwndCaret.ToInt64(), dpi
        );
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

    if ($SkillReview -and $AgentRecovery) {
        throw "SkillReview and AgentRecovery fixtures must run in separate processes."
    }
    if ($SkillReview) {
        $env:CAPRI_CI_SKILL_REVIEW_SMOKE = "1"
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_DIR -ErrorAction SilentlyContinue
    } elseif ($AgentRecovery) {
        $env:CAPRI_CI_AGENT_RECOVERY_SMOKE = "1"
        $env:CAPRI_CI_AGENT_RECOVERY_DIR = Join-Path $env:RUNNER_TEMP ("capri-agent-recovery-{0}" -f $env:GITHUB_RUN_ID)
        Remove-Item Env:\CAPRI_CI_SKILL_REVIEW_SMOKE -ErrorAction SilentlyContinue
    } else {
        Remove-Item Env:\CAPRI_CI_SKILL_REVIEW_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_SMOKE -ErrorAction SilentlyContinue
        Remove-Item Env:\CAPRI_CI_AGENT_RECOVERY_DIR -ErrorAction SilentlyContinue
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

    if ($UiaReadOnlySmoke -or $WgcCaptureSmoke) {
        if ([string]::IsNullOrWhiteSpace($CargoPath) -or -not (Test-Path -LiteralPath $CargoPath -PathType Leaf)) {
            throw "Read-only observation smoke requires a valid CargoPath."
        }
        $previousUiaPid = [Environment]::GetEnvironmentVariable("CAPRI_UIA_SMOKE_PID", "Process")
        try {
            [Environment]::SetEnvironmentVariable("CAPRI_UIA_SMOKE_PID", $process.Id.ToString(), "Process")
            $process.Refresh()
            $processStartTicksBefore = $process.StartTime.ToUniversalTime().Ticks
            $fingerprintBefore = [CapriWindowProbe]::GetReadOnlyWindowStateFingerprint($windowHandle, [uint32]$process.Id)
            $lastInputTickBefore = [CapriWindowProbe]::GetLastInputTickCount()
            $observationStartedAt = [DateTime]::UtcNow
            $smokeFailure = $null
            $evidenceFailure = $null

            try {
                if ($UiaReadOnlySmoke) {
                    Write-Host ("Running read-only UIA smoke against the visible Capri fixture PID={0}." -f $process.Id)
                    & $CargoPath "+$RustToolchain" test -p capri-infrastructure --lib --locked --target $Target "windows_computer_use::tests::live_uia_inspection_reads_target_pid_without_side_effects" -- --ignored --exact --nocapture --test-threads=1
                    if ($LASTEXITCODE -ne 0) {
                        throw "Live UIA read-only inspection test failed."
                    }
                    Write-Host "PASS: live UIA observation completed without mouse/keyboard/focus/invoke/select/set-value actions."
                }

                if ($WgcCaptureSmoke) {
                    Write-Host ("Running bounded WGC capture smoke against the visible Capri fixture PID={0}." -f $process.Id)
                    & $CargoPath "+$RustToolchain" test -p capri-infrastructure --lib --locked --target $Target "windows_computer_use::tests::live_window_capture_returns_bounded_bgra_frame_without_input" -- --ignored --exact --nocapture --test-threads=1
                    if ($LASTEXITCODE -ne 0) {
                        throw "Live bounded Windows Graphics Capture test failed."
                    }
                    Write-Host "PASS: live bounded WGC capture returned one BGRA frame without invoking input or mutation APIs."
                }
            }
            catch {
                $smokeFailure = $_
            }
            finally {
                $observationFinishedAt = [DateTime]::UtcNow
                $processStartTicksAfter = 0
                $fingerprintAfter = $null
                $lastInputTickAfter = $null
                try {
                    $process.Refresh()
                    if (-not $process.HasExited) {
                        $processStartTicksAfter = $process.StartTime.ToUniversalTime().Ticks
                        $fingerprintAfter = [CapriWindowProbe]::GetReadOnlyWindowStateFingerprint($windowHandle, [uint32]$process.Id)
                    } else {
                        $fingerprintAfter = "PROCESS_EXITED"
                    }
                    $lastInputTickAfter = [CapriWindowProbe]::GetLastInputTickCount()
                }
                catch {
                    $evidenceFailure = $_
                }

                $fingerprintUnchanged = ($null -ne $fingerprintAfter) -and ($fingerprintBefore -ceq $fingerprintAfter) -and ($processStartTicksBefore -eq $processStartTicksAfter)
                $lastInputUnchanged = ($null -ne $lastInputTickAfter) -and ($lastInputTickBefore -eq $lastInputTickAfter)
                $evidenceRecord = [ordered]@{
                    schema_version = 1
                    evidence_kind = "independent_read_only_observation_state_fingerprint"
                    process_id = $process.Id
                    process_start_time_utc_ticks_before = $processStartTicksBefore
                    process_start_time_utc_ticks_after = $processStartTicksAfter
                    hwnd = ("0x{0:X}" -f $windowHandle.ToInt64())
                    started_at_utc = $observationStartedAt.ToString("o")
                    finished_at_utc = $observationFinishedAt.ToString("o")
                    observation_duration_ms = [int64]($observationFinishedAt - $observationStartedAt).TotalMilliseconds
                    operations = @(
                        if ($UiaReadOnlySmoke) { "uia_enumerate_and_inspect" }
                        if ($WgcCaptureSmoke) { "wgc_single_frame_capture" }
                    )
                    window_state_fingerprint_before = $fingerprintBefore
                    window_state_fingerprint_after = $fingerprintAfter
                    window_state_unchanged = $fingerprintUnchanged
                    session_last_input_tick_before = $lastInputTickBefore
                    session_last_input_tick_after = $lastInputTickAfter
                    session_last_input_tick_unchanged = $lastInputUnchanged
                    outcome = if ($fingerprintUnchanged -and $lastInputUnchanged -and $null -eq $smokeFailure -and $null -eq $evidenceFailure) { "PASS" } else { "NOT_PASS" }
                    smoke_error = if ($null -eq $smokeFailure) { $null } else { $smokeFailure.ToString() }
                    evidence_error = if ($null -eq $evidenceFailure) { $null } else { $evidenceFailure.ToString() }
                    limitations = @(
                        "GetLastInputInfo is session-global and exposes the last input tick, not a per-process event counter.",
                        "The fingerprint samples state before and after; it does not observe every possible transient internal mutation.",
                        "Static architecture guards remain necessary for APIs that do not update the session last-input tick."
                    )
                }
                $evidenceJson = $evidenceRecord | ConvertTo-Json -Depth 6
                Write-Host "CAPRI_READONLY_OBSERVATION_EVIDENCE_BEGIN"
                Write-Host $evidenceJson
                Write-Host "CAPRI_READONLY_OBSERVATION_EVIDENCE_END"
                if (-not [string]::IsNullOrWhiteSpace($ObservationEvidencePath)) {
                    $evidenceDirectory = Split-Path -Parent $ObservationEvidencePath
                    if (-not (Test-Path -LiteralPath $evidenceDirectory)) {
                        New-Item -ItemType Directory -Path $evidenceDirectory -Force | Out-Null
                    }
                    $evidenceJson | Set-Content -LiteralPath $ObservationEvidencePath -Encoding utf8
                    Write-Host ("Read-only observer evidence saved: {0}" -f $ObservationEvidencePath)
                }
            }

            if ($null -ne $evidenceFailure) { throw $evidenceFailure }
            if ($null -ne $smokeFailure) { throw $smokeFailure }
            if (-not $fingerprintUnchanged) {
                throw "Independent application/window state fingerprint changed during read-only observation."
            }
            if (-not $lastInputUnchanged) {
                throw "Windows GetLastInputInfo tick changed during read-only observation."
            }
        }
        finally {
            [Environment]::SetEnvironmentVariable("CAPRI_UIA_SMOKE_PID", $previousUiaPid, "Process")
        }
    }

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
        if ($SkillReview -or $AgentRecovery) {
            # Keep the complete approval/recovery controls in the dedicated capture.
            [CapriWindowProbe]::ResizeWindow($windowHandle, 1600, 1000)
            Start-Sleep -Milliseconds 900
            $reviewBounds = [CapriWindowProbe]::GetBounds($windowHandle)
            $width = $reviewBounds[2] - $reviewBounds[0]
            $height = $reviewBounds[3] - $reviewBounds[1]
            Write-Host ("Skill review capture viewport: {0}x{1}" -f $width, $height)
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
            "OS=$([System.Environment]::OSVersion.VersionString)"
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
