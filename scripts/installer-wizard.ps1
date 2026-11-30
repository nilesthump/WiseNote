# Exercise the bundled NSIS Modern UI pages in the Windows runner's desktop.
# Native dialog IDs work in both installer languages and on a hidden desktop.
if (-not ('WiseNote.SetupDialog' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

namespace WiseNote {
    public static class SetupDialog {
        private delegate bool EnumWindow(IntPtr handle, IntPtr parameter);
        [DllImport("user32")] private static extern bool EnumWindows(EnumWindow callback, IntPtr parameter);
        [DllImport("user32")] private static extern uint GetWindowThreadProcessId(IntPtr handle, out uint processId);
        [DllImport("user32", CharSet=CharSet.Unicode)] private static extern int GetClassName(IntPtr handle, StringBuilder text, int count);
        [DllImport("user32", CharSet=CharSet.Unicode)] private static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
        [DllImport("user32")] public static extern IntPtr GetDlgItem(IntPtr dialog, int id);
        [DllImport("user32")] public static extern bool IsWindowEnabled(IntPtr control);
        [DllImport("user32", CharSet=CharSet.Unicode)] private static extern IntPtr SendMessage(IntPtr control, int message, IntPtr param, string text);
        [DllImport("user32")] private static extern IntPtr SendMessage(IntPtr control, int message, IntPtr param, IntPtr data);
        [DllImport("user32")] private static extern bool PostMessage(IntPtr control, int message, IntPtr param, IntPtr data);
        [DllImport("user32")] private static extern int GetWindowLong(IntPtr control, int index);

        public static IntPtr FindWizard(int processId) {
            IntPtr wizard = IntPtr.Zero;
            EnumWindows(delegate(IntPtr handle, IntPtr unused) {
                uint owner;
                GetWindowThreadProcessId(handle, out owner);
                if (owner != processId) return true;
                var cls = new StringBuilder(32);
                GetClassName(handle, cls, cls.Capacity);
                if (cls.ToString() != "#32770" || GetDlgItem(handle, 3) == IntPtr.Zero) return true;
                wizard = handle;
                return false;
            }, IntPtr.Zero);
            return wizard;
        }

        public static IntPtr Page(IntPtr wizard) {
            return FindWindowEx(wizard, IntPtr.Zero, "#32770", null);
        }

        public static void Next(IntPtr wizard) {
            if (!PostMessage(wizard, 0x0111 /* WM_COMMAND */, (IntPtr)1, GetDlgItem(wizard, 1)))
                throw new InvalidOperationException("Could not advance installer wizard");
        }

        public static bool SetDirectory(IntPtr page, string directory) {
            IntPtr edit = GetDlgItem(page, 1019);
            return SendMessage(edit, 0x000C /* WM_SETTEXT */, IntPtr.Zero, directory) != IntPtr.Zero;
        }

        public static int UncheckFinishOptions(IntPtr page) {
            int count = 0;
            IntPtr button = IntPtr.Zero;
            while ((button = FindWindowEx(page, button, "Button", null)) != IntPtr.Zero) {
                int style = GetWindowLong(button, -16) & 15;
                if (style != 2 && style != 3) continue; // BS_CHECKBOX / BS_AUTOCHECKBOX
                SendMessage(button, 0x00F1 /* BM_SETCHECK */, IntPtr.Zero, IntPtr.Zero);
                count++;
            }
            return count;
        }
    }
}
'@
}

function Wait-InstallerControl($Process, [string]$Description, [scriptblock]$Find) {
    $deadline = [DateTime]::UtcNow.AddMinutes(3)
    do {
        if ($Process.HasExited) { throw "Setup exited with code $($Process.ExitCode) while waiting for $Description" }
        $control = & $Find
        if ($control -ne [IntPtr]::Zero) { return $control }
        Start-Sleep -Milliseconds 150
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Setup timed out waiting for $Description"
}

function Invoke-InstallerWizard([string]$InstallerPath, [string]$InstallDirectory) {
    $setup = Start-Process -FilePath $InstallerPath -ArgumentList '/NS' -WindowStyle Hidden -PassThru
    try {
        $wizard = Wait-InstallerControl $setup 'welcome page' { [WiseNote.SetupDialog]::FindWizard($setup.Id) }
        [WiseNote.SetupDialog]::Next($wizard)
        $edit = Wait-InstallerControl $setup 'destination folder field' {
            [WiseNote.SetupDialog]::GetDlgItem([WiseNote.SetupDialog]::Page($wizard), 1019)
        }
        $page = [WiseNote.SetupDialog]::Page($wizard)
        if (-not [WiseNote.SetupDialog]::IsWindowEnabled($edit) -or
            -not [WiseNote.SetupDialog]::IsWindowEnabled([WiseNote.SetupDialog]::GetDlgItem($page, 1001))) {
            throw 'The destination field or Browse button is unavailable'
        }
        if (-not [WiseNote.SetupDialog]::SetDirectory($page, $InstallDirectory)) {
            throw 'Could not enter the destination folder'
        }
        [WiseNote.SetupDialog]::Next($wizard)
        $null = Wait-InstallerControl $setup 'completed file installation' {
            $progress = [WiseNote.SetupDialog]::GetDlgItem([WiseNote.SetupDialog]::Page($wizard), 1004)
            if ([WiseNote.SetupDialog]::IsWindowEnabled([WiseNote.SetupDialog]::GetDlgItem($wizard, 1))) { return $progress }
            return [IntPtr]::Zero
        }
        [WiseNote.SetupDialog]::Next($wizard)
        $null = Wait-InstallerControl $setup 'finish page options' {
            $page = [WiseNote.SetupDialog]::Page($wizard)
            if ([WiseNote.SetupDialog]::UncheckFinishOptions($page) -eq 2) { return $page }
            return [IntPtr]::Zero
        }
        [WiseNote.SetupDialog]::Next($wizard)
        if (-not $setup.WaitForExit(30000) -or $setup.ExitCode -ne 0) { throw 'Setup did not finish successfully' }
        if (-not (Test-Path -LiteralPath (Join-Path $InstallDirectory 'uninstall.exe') -PathType Leaf)) {
            throw "Setup did not install into the selected folder: $InstallDirectory"
        }
    } finally {
        if (-not $setup.HasExited) { $setup.Kill(); $setup.WaitForExit() }
        $setup.Dispose()
    }
}
