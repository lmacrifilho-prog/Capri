[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$ExecutablePath,
    [ValidateRange(5, 180)]
    [int]$StartupTimeoutSeconds = 45,
    [ValidateRange(5, 60)]
    [int]$ShutdownTimeoutSeconds = 20,
    [string]$ScreenshotPath = ""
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
        if ($width -lt 200 -or $height -lt 120) {
            throw ("Capri window bounds are too small for visual evidence: {0}x{1}." -f $width, $height)
        }

        $screenshotDirectory = Split-Path -Parent $ScreenshotPath
        if (-not (Test-Path $screenshotDirectory)) {
            New-Item -ItemType Directory -Path $screenshotDirectory -Force | Out-Null
        }

        $bitmap = [System.Drawing.Bitmap]::new($width, $height)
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

            $bitmap.Save($ScreenshotPath, [System.Drawing.Imaging.ImageFormat]::Png)

            # Sample densely enough to detect small text in Capri's deliberately minimal UI.
            # The previous 24x18 grid skipped the centered "Capri" label and misclassified
            # a valid white window as uniform. Keep the diversity check, but sample at ~8px.
            $sampledColors = [System.Collections.Generic.HashSet[string]]::new()
            $stepX = [Math]::Max(1, [int]($width / 128))
            $stepY = [Math]::Max(1, [int]($height / 96))
            for ($y = 0; $y -lt $height; $y += $stepY) {
                for ($x = 0; $x -lt $width; $x += $stepX) {
                    $pixel = $bitmap.GetPixel($x, $y)
                    [void]$sampledColors.Add(("{0:X2}{1:X2}{2:X2}" -f $pixel.R, $pixel.G, $pixel.B))
                }
            }

            if ($sampledColors.Count -lt 8) {
                throw ("Screenshot appears blank or uniform; only {0} sampled colors on an {1}x{2} sampling grid." -f $sampledColors.Count, [Math]::Ceiling($width / $stepX), [Math]::Ceiling($height / $stepY))
            }
            Write-Host ("PASS: desktop screenshot captured at {0}; bounds={1}x{2}; sampled colors={3}; grid={4}x{5}" -f $ScreenshotPath, $width, $height, $sampledColors.Count, [Math]::Ceiling($width / $stepX), [Math]::Ceiling($height / $stepY))
        }
        finally {
            $graphics.Dispose()
            $bitmap.Dispose()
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
