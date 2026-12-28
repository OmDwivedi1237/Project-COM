# Asks Windows for the windows of one process that a person can see. It can close them like their X does, say what
# Windows lets a person do with them, and give them a size. It never moves the mouse.
param([int]$ProcessId, [switch]$Close, [switch]$Describe, [int]$Width, [int]$Height)
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
  delegate bool Found(IntPtr window, IntPtr extra);
  [DllImport("user32.dll")] static extern bool EnumWindows(Found found, IntPtr extra);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr window, int index);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int size);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr window);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
  [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr w, ref MinMax limits);
  [StructLayout(LayoutKind.Sequential)] public struct MinMax {
    public int reservedX, reservedY, maxWidth, maxHeight, maxX, maxY, minWidth, minHeight, maxTrackX, maxTrackY;
  }
  // What Windows asks a window before a person drags its edge.
  public static MinMax Limits(IntPtr window) {
    var limits = new MinMax(); SendMessage(window, 0x24, IntPtr.Zero, ref limits); return limits;
  }
  public static int Style(IntPtr window) { return GetWindowLong(window, -16); }
  const int EXTENDED_STYLE = -20, TOOL_WINDOW = 0x80;
  public static Dictionary<IntPtr, string> List(uint wanted) {
    var windows = new Dictionary<IntPtr, string>();
    EnumWindows((window, extra) => {
      uint owner; GetWindowThreadProcessId(window, out owner);
      // A tool window is in no task bar. The single-instance plugin has an invisible one that counts as "visible".
      if (owner == wanted && IsWindowVisible(window) && (GetWindowLong(window, EXTENDED_STYLE) & TOOL_WINDOW) == 0) {
        var text = new StringBuilder(256); GetWindowText(window, text, 256); windows[window] = text.ToString();
      }
      return true;
    }, IntPtr.Zero);
    return windows;
  }
}
'@
$WM_CLOSE = 0x10
$windows = [Win]::List($ProcessId)
if ($Close) { foreach ($window in $windows.Keys) { [void][Win]::PostMessage($window, $WM_CLOSE, 0, 0) } }
if ($Width) {
  $NOMOVE_NOZORDER_NOACTIVATE = 0x16
  foreach ($window in $windows.Keys) { [void][Win]::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $Width, $Height, $NOMOVE_NOZORDER_NOACTIVATE) }
}
if ($Describe) {
  foreach ($window in $windows.Keys) {
    $style = [Win]::Style($window)
    $limits = [Win]::Limits($window)
    [pscustomobject]@{
      hasSizingEdge = ($style -band 0x40000) -ne 0
      hasMaximizeBox = ($style -band 0x10000) -ne 0
      hasMinimizeBox = ($style -band 0x20000) -ne 0
      isMinimized = [Win]::IsIconic($window)
      isMaximized = [Win]::IsZoomed($window)
      minWidth = $limits.minWidth
      minHeight = $limits.minHeight
    } | ConvertTo-Json -Compress
  }
  exit
}
$windows.Values
