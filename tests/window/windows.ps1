# Asks Windows for the windows of one process that a person can see, and can close them like their X does.
param([int]$ProcessId, [switch]$Close)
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
$windows.Values
