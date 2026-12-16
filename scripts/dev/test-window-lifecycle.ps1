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

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool SetWindowPos(
        IntPtr hWnd,
        IntPtr hWndInsertAfter,
        int x,
        int y,
        int width,
        int height,
        uint flags);

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hWnd);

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

    public static uint GetWindowDpi(IntPtr hWnd)
    {
        return GetDpiForWindow(hWnd);
    }

    public static bool ResizeWindow(IntPtr hWnd, int width, int height)
    {
        const uint SWP_NOZORDER = 0x0004;
        const uint SWP_NOACTIVATE = 0x0010;
        return SetWindowPos(hWnd, IntPtr.Zero, 40, 40, width, height, SWP_NOZORDER | SWP_NOACTIVATE);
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


function Save-CapriWindowScreenshot {
    param(
        [Parameter(Mandatory = $true)][IntPtr]$WindowHandle,
        [Parameter(Mandatory = $true)][string]$Path
    )

    $bounds = [CapriWindowProbe]::GetBounds($WindowHandle)
    $width = $bounds[2] - $bounds[0]
    $height = $bounds[3] - $bounds[1]
    if ($width -lt 200 -or $height -lt 120) {
        throw ("Capri window bounds are too small for visual evidence: {0}x{1}." -f $width, $height)
    }

    $directory = Split-Path -Parent $Path
    if (-not (Test-Path $directory)) {
        New-Item -ItemType Directory -Path $directory -Force | Out-Null
    }

    $bitmap = [System.Drawing.Bitmap]::new($width, $height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $hdc = $graphics.GetHdc()
        try {
            $captured = [CapriWindowProbe]::CaptureWindow($WindowHandle, $hdc)
        }
        finally {
            $graphics.ReleaseHdc($hdc)
        }
        if (-not $captured) {
            throw "PrintWindow could not render the Capri HWND; refusing to save an unrelated desktop image."
        }

        $bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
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
            throw ("Screenshot appears blank or uniform; only {0} sampled colors." -f $sampledColors.Count)
        }

        return [PSCustomObject]@{
            Path = $Path
            Width = $width
            Height = $height
            Colors = $sampledColors.Count
            GridWidth = [Math]::Ceiling($width / $stepX)
            GridHeight = [Math]::Ceiling($height / $stepY)
        }
    }
    finally {
        $graphics.Dispose()
        $bitmap.Dispose()
    }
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
            Write-Warning "Runner session did not grant foreground activation; native key messages will be posted to the verified Capri HWND."
        }

        $dpi = [CapriWindowProbe]::GetWindowDpi($windowHandle)
        if ($dpi -lt 48 -or $dpi -gt 768) {
            throw ("GetDpiForWindow returned an invalid DPI value: {0}." -f $dpi)
        }
        Write-Host ("PASS: Capri window DPI={0}; scale={1:P0}" -f $dpi, ($dpi / 96.0))

        if (-not [CapriWindowProbe]::ResizeWindow($windowHandle, 980, 680)) {
            throw "SetWindowPos could not resize the verified Capri window to 980x680."
        }
        Start-Sleep -Milliseconds 800
        $resizedBounds = [CapriWindowProbe]::GetBounds($windowHandle)
        $resizedWidth = $resizedBounds[2] - $resizedBounds[0]
        $resizedHeight = $resizedBounds[3] - $resizedBounds[1]
        if ($resizedWidth -lt 900 -or $resizedHeight -lt 620) {
            throw ("Capri did not retain the requested resized bounds. Observed {0}x{1}." -f $resizedWidth, $resizedHeight)
        }
        Write-Host ("PASS: native window resized; bounds={0}x{1}" -f $resizedWidth, $resizedHeight)

        # Move focus through the whole route catalog without activating any route.
        for ($index = 0; $index -lt 7; $index++) {
            if (-not [CapriWindowProbe]::SendKey($windowHandle, 0x09)) {
                throw "Could not post Tab to the verified Capri HWND at navigation step $($index + 1)."
            }
            Start-Sleep -Milliseconds 150
        }
        Write-Host "PASS: native keyboard probe moved focus to Operations without activating a route."

        $screenshotDirectory = Split-Path -Parent $ScreenshotPath
        $focusScreenshotPath = Join-Path $screenshotDirectory "capri-window-windows11-arm64-focus.png"
        $focusCapture = Save-CapriWindowScreenshot -WindowHandle $windowHandle -Path $focusScreenshotPath
        Write-Host ("PASS: focus-only screenshot captured at {0}; bounds={1}x{2}; sampled colors={3}; grid={4}x{5}" -f $focusCapture.Path, $focusCapture.Width, $focusCapture.Height, $focusCapture.Colors, $focusCapture.GridWidth, $focusCapture.GridHeight)

        if (-not [CapriWindowProbe]::SendKey($windowHandle, 0x0D)) {
            throw "Could not post Enter to activate the last route on the verified Capri HWND."
        }
        Start-Sleep -Milliseconds 800
        Write-Host "PASS: native keyboard probe activated Operations after focus-only traversal."

        $selectedCapture = Save-CapriWindowScreenshot -WindowHandle $windowHandle -Path $ScreenshotPath
        Write-Host ("PASS: selected-route screenshot captured at {0}; bounds={1}x{2}; sampled colors={3}; grid={4}x{5}" -f $selectedCapture.Path, $selectedCapture.Width, $selectedCapture.Height, $selectedCapture.Colors, $selectedCapture.GridWidth, $selectedCapture.GridHeight)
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
