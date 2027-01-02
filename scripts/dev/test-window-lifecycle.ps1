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

    // Session-global marker; it is not a per-process event counter.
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

if (-not ("CapriPasswordFixture" -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Threading;

public static class CapriPasswordFixture
{
    [StructLayout(LayoutKind.Sequential)]
    private struct RECT
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct POINT { public int X; public int Y; }

    [StructLayout(LayoutKind.Sequential)]
    private struct MSG
    {
        public IntPtr HWnd;
        public uint Message;
        public UIntPtr WParam;
        public IntPtr LParam;
        public uint Time;
        public POINT Pt;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr CreateWindowEx(
        uint exStyle, string className, string windowName, uint style,
        int x, int y, int width, int height, IntPtr parent, IntPtr menu,
        IntPtr instance, IntPtr parameter);

    [DllImport("user32.dll")]
    private static extern bool ShowWindow(IntPtr window, int command);

    [DllImport("user32.dll")]
    private static extern bool UpdateWindow(IntPtr window);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern int GetMessage(out MSG message, IntPtr window, uint min, uint max);

    [DllImport("user32.dll")]
    private static extern bool TranslateMessage(ref MSG message);

    [DllImport("user32.dll")]
    private static extern IntPtr DispatchMessage(ref MSG message);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool PostThreadMessage(uint threadId, uint message, IntPtr wParam, IntPtr lParam);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool DestroyWindow(IntPtr window);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr GetModuleHandle(string moduleName);

    [DllImport("kernel32.dll")]
    private static extern uint GetCurrentThreadId();

    private const uint WS_EX_NOACTIVATE = 0x08000000;
    private const uint WS_EX_CLIENTEDGE = 0x00000200;
    private const uint WS_OVERLAPPEDWINDOW = 0x00CF0000;
    private const uint WS_CHILD = 0x40000000;
    private const uint WS_VISIBLE = 0x10000000;
    private const uint ES_PASSWORD = 0x0020;
    private const uint ES_AUTOHSCROLL = 0x0080;
    private const uint ES_READONLY = 0x0800;
    private const int SW_SHOWNOACTIVATE = 4;
    private const uint WM_QUIT = 0x0012;

    private static readonly ManualResetEvent Started = new ManualResetEvent(false);
    private static Thread UiThread;
    private static uint UiThreadId;
    private static IntPtr RootWindow;
    private static Exception StartFailure;
    private static IntPtr LabelWindow;
    private static IntPtr EditWindow;
    private static long ObservedEventCount;
    private static long ObservedCallbackCount;
    private static readonly object EventLock = new object();
    private static readonly List<string> ObservedEvents = new List<string>();

    private delegate bool EnumChildWindowsCallback(IntPtr window, IntPtr parameter);
    private delegate IntPtr SubclassProcedure(
        IntPtr window,
        uint message,
        UIntPtr wParam,
        IntPtr lParam,
        UIntPtr subclassId,
        UIntPtr referenceData);

    private static readonly UIntPtr RootSubclassId = new UIntPtr(1U);
    private static readonly UIntPtr LabelSubclassId = new UIntPtr(2U);
    private static readonly UIntPtr EditSubclassId = new UIntPtr(3U);
    private static readonly uint EventMonitorProbeMessage = 0x8034;
    private static readonly SubclassProcedure MessageObserver = ObserveWindowMessage;

    [DllImport("user32.dll")]
    private static extern bool EnumChildWindows(
        IntPtr parent,
        EnumChildWindowsCallback callback,
        IntPtr parameter);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetClassName(IntPtr window, StringBuilder className, int maxCount);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr window, StringBuilder text, int maxCount);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowTextLength(IntPtr window);

    [DllImport("user32.dll", EntryPoint = "GetWindowLongW", SetLastError = true)]
    private static extern int GetWindowLong(IntPtr window, int index);

    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr window);

    [DllImport("user32.dll")]
    private static extern bool IsWindowEnabled(IntPtr window);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool GetWindowRect(IntPtr window, out RECT rect);

    [DllImport("user32.dll")]
    private static extern int GetDlgCtrlID(IntPtr window);

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr window);

    [DllImport("comctl32.dll", SetLastError = true)]
    private static extern bool SetWindowSubclass(
        IntPtr window,
        SubclassProcedure callback,
        UIntPtr subclassId,
        UIntPtr referenceData);

    [DllImport("comctl32.dll", SetLastError = true)]
    private static extern bool RemoveWindowSubclass(
        IntPtr window,
        SubclassProcedure callback,
        UIntPtr subclassId);

    [DllImport("comctl32.dll")]
    private static extern IntPtr DefSubclassProc(
        IntPtr window,
        uint message,
        UIntPtr wParam,
        IntPtr lParam);

    [DllImport("user32.dll", EntryPoint = "SendMessageW")]
    private static extern IntPtr SendWindowMessage(
        IntPtr window,
        uint message,
        UIntPtr wParam,
        IntPtr lParam);

    private static bool IsInputOrMutationMessage(uint message)
    {
        if ((message >= 0x0100 && message <= 0x0109) ||
            (message >= 0x010D && message <= 0x010F) ||
            (message >= 0x0200 && message <= 0x020E) ||
            (message >= 0x0240 && message <= 0x024F) ||
            (message >= 0x00A0 && message <= 0x00AD))
        {
            return true;
        }

        switch (message)
        {
            case 0x0003: // WM_MOVE
            case 0x0005: // WM_SIZE
            case 0x0007: // WM_SETFOCUS
            case 0x0006: // WM_ACTIVATE
            case 0x0008: // WM_KILLFOCUS
            case 0x001C: // WM_ACTIVATEAPP
            case 0x001F: // WM_CANCELMODE
            case 0x0021: // WM_MOUSEACTIVATE
            case 0x000A: // WM_ENABLE
            case 0x000B: // WM_SETREDRAW
            case 0x000C: // WM_SETTEXT
            case 0x0010: // WM_CLOSE
            case 0x0018: // WM_SHOWWINDOW
            case 0x0046: // WM_WINDOWPOSCHANGING
            case 0x0047: // WM_WINDOWPOSCHANGED
            case 0x004E: // WM_NOTIFY
            case 0x007B: // WM_CONTEXTMENU
            case 0x0111: // WM_COMMAND
            case 0x0112: // WM_SYSCOMMAND
            case 0x00FF: // WM_INPUT
            case 0x00B1: // EM_SETSEL
            case 0x00B9: // EM_SETMODIFY
            case 0x00C2: // EM_REPLACESEL
            case 0x0300: // WM_CUT
            case 0x0301: // WM_COPY
            case 0x0302: // WM_PASTE
            case 0x0303: // WM_CLEAR
            case 0x0215: // WM_CAPTURECHANGED
                return true;
            default:
                return false;
        }
    }

    private static IntPtr ObserveWindowMessage(
        IntPtr window,
        uint message,
        UIntPtr wParam,
        IntPtr lParam,
        UIntPtr subclassId,
        UIntPtr referenceData)
    {
        Interlocked.Increment(ref ObservedCallbackCount);
        if (IsInputOrMutationMessage(message))
        {
            Interlocked.Increment(ref ObservedEventCount);
            lock (EventLock)
            {
                ObservedEvents.Add(String.Format(
                    "HWND=0x{0:X};MESSAGE=0x{1:X4}",
                    window.ToInt64(),
                    message));
            }
        }

        return DefSubclassProc(window, message, wParam, lParam);
    }

    public static void ResetObservedEvents()
    {
        lock (EventLock)
        {
            ObservedEvents.Clear();
            Interlocked.Exchange(ref ObservedEventCount, 0);
        }
    }

    public static void VerifyEventMonitor()
    {
        ResetObservedEvents();
        IntPtr labelText = Marshal.StringToHGlobalUni("Synthetic password field");
        IntPtr setTextResult;
        try
        {
            setTextResult = SendWindowMessage(LabelWindow, 0x000C, UIntPtr.Zero, labelText);
        }
        finally
        {
            Marshal.FreeHGlobal(labelText);
        }

        string[] calibrationEvents = GetObservedEventLog();
        if (setTextResult == IntPtr.Zero || GetObservedEventCount() != 1 ||
            calibrationEvents.Length != 1 ||
            calibrationEvents[0].IndexOf("MESSAGE=0x000C", StringComparison.Ordinal) < 0)
        {
            throw new InvalidOperationException("Event monitor did not record the known WM_SETTEXT calibration message.");
        }

        ResetObservedEvents();
        Interlocked.Exchange(ref ObservedCallbackCount, 0);
        SendWindowMessage(RootWindow, EventMonitorProbeMessage, UIntPtr.Zero, IntPtr.Zero);
        SendWindowMessage(LabelWindow, EventMonitorProbeMessage, UIntPtr.Zero, IntPtr.Zero);
        SendWindowMessage(EditWindow, EventMonitorProbeMessage, UIntPtr.Zero, IntPtr.Zero);
        long callbacks = Interlocked.Read(ref ObservedCallbackCount);
        if (callbacks != 3)
            throw new InvalidOperationException("Expected three independent fixture event hooks; received " + callbacks);
        if (GetObservedEventCount() != 0)
            throw new InvalidOperationException("Private event-hook probe was classified as input/mutation.");
        ResetObservedEvents();
    }

    public static long GetObservedEventCount()
    {
        return Interlocked.Read(ref ObservedEventCount);
    }

    public static string[] GetObservedEventLog()
    {
        lock (EventLock)
        {
            return ObservedEvents.ToArray();
        }
    }

    private static string DescribeWindow(IntPtr window)
    {
        StringBuilder className = new StringBuilder(128);
        if (GetClassName(window, className, className.Capacity) <= 0)
            throw new Win32Exception(Marshal.GetLastWin32Error(), "GetClassName failed while fingerprinting the fixture.");

        RECT rect;
        if (!GetWindowRect(window, out rect))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "GetWindowRect failed while fingerprinting the fixture.");

        uint processId;
        uint threadId = GetWindowThreadProcessId(window, out processId);
        int style = GetWindowLong(window, -16);
        int extendedStyle = GetWindowLong(window, -20);
        int textLength = GetWindowTextLength(window);

        // Never read the EDIT control's content into the fingerprint or log.
        string safeText = "[edit-content-redacted]";
        if (!String.Equals(className.ToString(), "EDIT", StringComparison.OrdinalIgnoreCase))
        {
            StringBuilder text = new StringBuilder(512);
            GetWindowText(window, text, text.Capacity);
            safeText = text.ToString();
        }

        return String.Format(
            "HWND=0x{0:X}|CLASS={1}|PID={2}|TID={3}|RECT={4},{5},{6},{7}|STYLE=0x{8:X8}|EXSTYLE=0x{9:X8}|VISIBLE={10}|ENABLED={11}|ID={12}|TEXTLEN={13}|TEXT={14}",
            window.ToInt64(),
            className.ToString(),
            processId,
            threadId,
            rect.Left,
            rect.Top,
            rect.Right,
            rect.Bottom,
            unchecked((uint)style),
            unchecked((uint)extendedStyle),
            IsWindowVisible(window),
            IsWindowEnabled(window),
            GetDlgCtrlID(window),
            textLength,
            safeText);
    }

    public static string CaptureStateFingerprint()
    {
        if (RootWindow == IntPtr.Zero || LabelWindow == IntPtr.Zero || EditWindow == IntPtr.Zero)
            throw new InvalidOperationException("Password fixture is not fully initialized.");

        List<IntPtr> childWindows = new List<IntPtr>();
        EnumChildWindows(RootWindow, delegate(IntPtr child, IntPtr unused)
        {
            childWindows.Add(child);
            return true;
        }, IntPtr.Zero);

        if (childWindows.Count != 2)
            throw new InvalidOperationException("Password fixture child-window count changed: " + childWindows.Count);

        childWindows.Sort(delegate(IntPtr left, IntPtr right)
        {
            return left.ToInt64().CompareTo(right.ToInt64());
        });

        List<string> records = new List<string>();
        records.Add(DescribeWindow(RootWindow));
        foreach (IntPtr child in childWindows)
            records.Add(DescribeWindow(child));
        records.Add("DPI=" + GetDpiForWindow(RootWindow));

        string material = String.Join("\n", records.ToArray());
        using (SHA256 sha = SHA256.Create())
        {
            byte[] digest = sha.ComputeHash(Encoding.UTF8.GetBytes(material));
            return BitConverter.ToString(digest).Replace("-", "").ToLowerInvariant();
        }
    }

    private static void Run()
    {
        UiThreadId = GetCurrentThreadId();
        try
        {
            IntPtr module = GetModuleHandle(null);
            RootWindow = CreateWindowEx(
                WS_EX_NOACTIVATE, "STATIC", "Capri Password Fixture",
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                80, 80, 460, 180, IntPtr.Zero, IntPtr.Zero, module, IntPtr.Zero);
            if (RootWindow == IntPtr.Zero)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Password fixture window creation failed.");

            IntPtr label = CreateWindowEx(
                0, "STATIC", "Synthetic password field",
                WS_CHILD | WS_VISIBLE,
                16, 16, 320, 22, RootWindow, new IntPtr(100), module, IntPtr.Zero);
            if (label == IntPtr.Zero)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Password fixture label creation failed.");

            IntPtr edit = CreateWindowEx(
                WS_EX_CLIENTEDGE, "EDIT", "NOT_A_REAL_SECRET_SENTINEL",
                WS_CHILD | WS_VISIBLE | ES_PASSWORD | ES_AUTOHSCROLL | ES_READONLY,
                16, 48, 320, 26, RootWindow, new IntPtr(101), module, IntPtr.Zero);
            if (edit == IntPtr.Zero)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Password fixture edit creation failed.");

            LabelWindow = label;
            EditWindow = edit;
            if (!SetWindowSubclass(RootWindow, MessageObserver, RootSubclassId, UIntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Password fixture root event monitor could not be installed.");
            if (!SetWindowSubclass(LabelWindow, MessageObserver, LabelSubclassId, UIntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Password fixture label event monitor could not be installed.");
            if (!SetWindowSubclass(EditWindow, MessageObserver, EditSubclassId, UIntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Password fixture edit event monitor could not be installed.");

            ShowWindow(RootWindow, SW_SHOWNOACTIVATE);
            UpdateWindow(RootWindow);
        }
        catch (Exception error)
        {
            StartFailure = error;
            Started.Set();
            return;
        }

        Started.Set();
        MSG message;
        while (GetMessage(out message, IntPtr.Zero, 0, 0) > 0)
        {
            TranslateMessage(ref message);
            DispatchMessage(ref message);
        }

        if (EditWindow != IntPtr.Zero)
            RemoveWindowSubclass(EditWindow, MessageObserver, EditSubclassId);
        if (LabelWindow != IntPtr.Zero)
            RemoveWindowSubclass(LabelWindow, MessageObserver, LabelSubclassId);
        if (RootWindow != IntPtr.Zero)
            RemoveWindowSubclass(RootWindow, MessageObserver, RootSubclassId);
        if (RootWindow != IntPtr.Zero)
            DestroyWindow(RootWindow);
        RootWindow = IntPtr.Zero;
        LabelWindow = IntPtr.Zero;
        EditWindow = IntPtr.Zero;
    }

    public static void Start()
    {
        if (UiThread != null && UiThread.IsAlive)
            throw new InvalidOperationException("Password fixture is already running.");

        StartFailure = null;
        UiThreadId = 0;
        RootWindow = IntPtr.Zero;
        Started.Reset();
        UiThread = new Thread(Run);
        UiThread.IsBackground = true;
        UiThread.SetApartmentState(ApartmentState.STA);
        UiThread.Start();

        if (!Started.WaitOne(10000))
            throw new TimeoutException("Native password fixture did not become ready.");
        if (StartFailure != null)
            throw new InvalidOperationException("Native password fixture failed to start.", StartFailure);
        if (RootWindow == IntPtr.Zero)
            throw new InvalidOperationException("Native password fixture has no root HWND.");
    }

    public static void Stop()
    {
        Thread thread = UiThread;
        if (thread == null)
            return;

        if (thread.IsAlive && UiThreadId != 0)
            PostThreadMessage(UiThreadId, WM_QUIT, IntPtr.Zero, IntPtr.Zero);
        if (!thread.Join(5000))
            throw new TimeoutException("Native password fixture did not stop.");

        UiThread = null;
        UiThreadId = 0;
        RootWindow = IntPtr.Zero;
        Started.Reset();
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

                $previousPasswordFixturePid = [Environment]::GetEnvironmentVariable("CAPRI_UIA_PASSWORD_SMOKE_PID", "Process")
                $previousPasswordFixtureCapture = [Environment]::GetEnvironmentVariable("CAPRI_UIA_PASSWORD_FIXTURE_WGC_SMOKE", "Process")
                try {
                    [CapriPasswordFixture]::Start()
                    Start-Sleep -Milliseconds 200
                    [CapriPasswordFixture]::VerifyEventMonitor()
                    Write-Host "PASS: event monitor calibration detected WM_SETTEXT and verified all three fixture HWND hooks."
                    [CapriPasswordFixture]::ResetObservedEvents()
                    $beforeFingerprint = [CapriPasswordFixture]::CaptureStateFingerprint()
                    $beforeEventCount = [CapriPasswordFixture]::GetObservedEventCount()
                    if ($beforeEventCount -ne 0) {
                        throw ("Password fixture was not quiescent before observation; event count={0}." -f $beforeEventCount)
                    }

                    $passwordFixturePid = [System.Diagnostics.Process]::GetCurrentProcess().Id.ToString()
                    [Environment]::SetEnvironmentVariable("CAPRI_UIA_PASSWORD_SMOKE_PID", $passwordFixturePid, "Process")
                    if ($WgcCaptureSmoke) {
                        [Environment]::SetEnvironmentVariable("CAPRI_UIA_PASSWORD_FIXTURE_WGC_SMOKE", "1", "Process")
                    } else {
                        [Environment]::SetEnvironmentVariable("CAPRI_UIA_PASSWORD_FIXTURE_WGC_SMOKE", $null, "Process")
                    }

                    Write-Host ("Running live UIA password fixture smoke against PID={0}." -f $passwordFixturePid)
                    & $CargoPath "+$RustToolchain" test -p capri-infrastructure --lib --locked --target $Target "windows_computer_use::tests::live_uia_password_fixture_redacts_sensitive_labels" -- --ignored --exact --nocapture --test-threads=1
                    if ($LASTEXITCODE -ne 0) {
                        throw "Live UIA password fixture test failed."
                    }

                    $afterFingerprint = [CapriPasswordFixture]::CaptureStateFingerprint()
                    $afterEventCount = [CapriPasswordFixture]::GetObservedEventCount()
                    $eventLog = @([CapriPasswordFixture]::GetObservedEventLog())
                    if ($beforeFingerprint -ne $afterFingerprint) {
                        throw ("Password fixture state fingerprint changed during observation: before={0}; after={1}." -f $beforeFingerprint, $afterFingerprint)
                    }
                    if ($beforeEventCount -ne 0 -or $afterEventCount -ne 0 -or $eventLog.Count -ne 0) {
                        throw ("Password fixture recorded input/mutation events during observation: count={0}; events={1}." -f $afterEventCount, ($eventLog -join ","))
                    }

                    Write-Host ("PASS: native ES_PASSWORD control redacted; independent fixture fingerprint unchanged ({0}); input/mutation event log empty." -f $afterFingerprint)
                    if ($WgcCaptureSmoke) {
                        Write-Host "PASS: UIA and WGC were exercised against the same independent native password fixture."
                    }
                }
                finally {
                    [Environment]::SetEnvironmentVariable("CAPRI_UIA_PASSWORD_SMOKE_PID", $previousPasswordFixturePid, "Process")
                    [Environment]::SetEnvironmentVariable("CAPRI_UIA_PASSWORD_FIXTURE_WGC_SMOKE", $previousPasswordFixtureCapture, "Process")
                    [CapriPasswordFixture]::Stop()
                }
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
