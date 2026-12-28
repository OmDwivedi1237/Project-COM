# Runs a command on a desktop of its own that nobody sees. Its windows, and those of all programs it starts, never appear
# on the screen of the person at this PC and never take the keyboard away.
# When this script ends, also if it is killed, everything it started ends too.
param([Parameter(Mandatory)][string]$CommandLine)
$ErrorActionPreference = 'Stop' # or a command that never ran would look like one that worked
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class HiddenDesktop {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Startup {
    public int size; public string reserved, desktop, title;
    public int x, y, width, height, columns, rows, fill, flags; public short show, reservedSize;
    public IntPtr reservedData, input, output, error;
  }
  [StructLayout(LayoutKind.Sequential)] struct Started { public IntPtr process, thread; public int processId, threadId; }
  [StructLayout(LayoutKind.Sequential)] struct Limits {
    public long processTime, jobTime; public uint flags; public UIntPtr smallestSet, largestSet; public uint processes;
    public UIntPtr affinity; public uint priority, scheduling; public ulong io1, io2, io3, io4, io5, io6;
    public UIntPtr processMemory, jobMemory, peakProcessMemory, peakJobMemory;
  }
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  static extern IntPtr CreateDesktop(string name, IntPtr device, IntPtr mode, int flags, uint access, IntPtr security);
  [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr desktop);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  static extern bool CreateProcess(string program, string command, IntPtr a, IntPtr b, bool inherit, uint flags, IntPtr env,
    string folder, ref Startup startup, out Started started);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateJobObject(IntPtr security, string name);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool SetInformationJobObject(IntPtr job, int kind, ref Limits limits, int size);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
  [DllImport("kernel32.dll", SetLastError = true)] static extern uint ResumeThread(IntPtr thread);
  [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr process, int code);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
  [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);
  [DllImport("kernel32.dll")] static extern bool GetExitCodeProcess(IntPtr process, out int code);
  const uint ALL_ACCESS = 0x10000000, FOREVER = 0xFFFFFFFF, SUSPENDED = 0x4, KILL_ON_JOB_CLOSE = 0x2000;
  const int EXTENDED_LIMITS = 9;
  // Windows closes the handle of the job when this process ends in any way, and that ends all that is in the job.
  static IntPtr MakeJob() {
    var job = CreateJobObject(IntPtr.Zero, null);
    var limits = new Limits { flags = KILL_ON_JOB_CLOSE };
    if (job == IntPtr.Zero || !SetInformationJobObject(job, EXTENDED_LIMITS, ref limits, Marshal.SizeOf(typeof(Limits)))) throw new Win32Exception();
    return job;
  }
  public static int Run(string command) {
    var name = "project-com-tests-" + Guid.NewGuid().ToString("N");
    var desktop = CreateDesktop(name, IntPtr.Zero, IntPtr.Zero, 0, ALL_ACCESS, IntPtr.Zero);
    if (desktop == IntPtr.Zero) throw new Win32Exception();
    var job = IntPtr.Zero;
    try {
      job = MakeJob();
      var startup = new Startup { size = Marshal.SizeOf(typeof(Startup)), desktop = name };
      Started started; int code;
      if (!CreateProcess(null, command, IntPtr.Zero, IntPtr.Zero, true, SUSPENDED, IntPtr.Zero, null, ref startup, out started)) throw new Win32Exception();
      try {
        // Before its first step, so that it can start nothing outside of the job.
        if (!AssignProcessToJobObject(job, started.process) || ResumeThread(started.thread) == FOREVER) {
          var error = new Win32Exception();
          TerminateProcess(started.process, 1);
          throw error;
        }
        WaitForSingleObject(started.process, FOREVER);
        GetExitCodeProcess(started.process, out code);
        return code;
      } finally { CloseHandle(started.thread); CloseHandle(started.process); }
    } finally { if (job != IntPtr.Zero) CloseHandle(job); CloseDesktop(desktop); }
  }
}
'@
# start-app.ts refuses to open a window without this.
$env:ON_HIDDEN_DESKTOP = '1'
exit [HiddenDesktop]::Run($CommandLine)
