# Exercise the installed WebView2 UI through Windows accessibility controls.
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

function Wait-ForControl($description, [scriptblock]$find) {
    $timeout = [Diagnostics.Stopwatch]::StartNew()
    do {
        $element = & $find
        if ($element) { return $element }
        Start-Sleep -Milliseconds 200
    } while ($timeout.Elapsed.TotalSeconds -lt 45)
    throw "Timed out waiting for $description"
}

function Find-AppWindow($process, $title) {
    $condition = [Windows.Automation.PropertyCondition]::new(
        [Windows.Automation.AutomationElement]::ProcessIdProperty, $process.Id)
    Wait-ForControl "window '$title'" {
        if ($process.HasExited) { throw "WiseNote exited before showing $title" }
        $windows = [Windows.Automation.AutomationElement]::RootElement.FindAll(
            [Windows.Automation.TreeScope]::Children, $condition)
        $windows | Where-Object { $_.Current.Name -eq $title } | Select-Object -First 1
    }
}

function Find-FormControl($window, $type, $name) {
    $condition = [Windows.Automation.AndCondition]::new(
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $name),
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, $type))
    Wait-ForControl "control '$name'" { $window.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition) }
}

function Invoke-AppButton($window, $name) {
    $button = Find-FormControl $window ([Windows.Automation.ControlType]::Button) $name
    $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Select-SettingsTab($settings, $name) {
    $button = Find-FormControl $settings ([Windows.Automation.ControlType]::Button) $name
    $button.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern).Toggle()
}

function Get-FieldPattern($editor, $name) {
    $field = Find-FormControl $editor ([Windows.Automation.ControlType]::Edit) $name
    $field.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
}

function Test-InstalledReport($process, $detail, $day) {
    Invoke-AppButton $detail '查看日报'
    $report = Find-AppWindow $process "日报 · $day"
    $text = [Windows.Automation.ControlType]::Text
    $null = Find-FormControl $report $text "取数截止 $day · 第 3 版"
    $null = Find-FormControl $report $text '26.12.0 report'
    Write-Host "Opened saved daily report for $day and read revision 3 and its offline body."
}

function Test-InstalledJournal($executable, $day, [switch]$Create, [string]$Title = 'SHIP journal', [switch]$CheckBubble, [switch]$CheckReport) {
    $body = 'Data retained across upgrade.'
    $process = Start-Process -FilePath $executable -WorkingDirectory $PSScriptRoot -PassThru -WindowStyle Hidden
    try {
        $main = Find-AppWindow $process '智记 · WiseNote'
        Invoke-AppButton $main $day
        $detail = Find-AppWindow $process "日期详情 · $day"
        if ($Create) {
            Invoke-AppButton $detail '新增日志'
            $editor = Find-AppWindow $process "新增日志 · $day"
            (Get-FieldPattern $editor '日志标题').SetValue($title)
            (Get-FieldPattern $editor '正文（可选）').SetValue($body)
            Invoke-AppButton $editor '提交日志'
            if ($CheckBubble) {
                $bubble = Find-AppWindow $process '智记提示'
                $notice = Find-FormControl $bubble ([Windows.Automation.ControlType]::Button) "$day · 成功新增日志"
                Write-Host "Visible journal notification at $($notice.Current.BoundingRectangle)"
                $handle = [Windows.Automation.PropertyCondition]::new(
                    [Windows.Automation.AutomationElement]::NativeWindowHandleProperty, $bubble.Current.NativeWindowHandle)
                $notice.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
                $null = Wait-ForControl 'journal notification to close' {
                    -not [Windows.Automation.AutomationElement]::RootElement.FindFirst(
                        [Windows.Automation.TreeScope]::Children, $handle)
                }
            }
        }
        if ($CheckReport) { Test-InstalledReport $process $detail $day }
        Invoke-AppButton $detail $title
        $reader = Find-AppWindow $process "日志详情 · $day"
        if ((Get-FieldPattern $reader '正文（可选）').Current.Value -cne $body) {
            throw 'Installed WiseNote did not read back the saved journal body'
        }
        Invoke-AppButton $main '关闭'
        if (-not $process.WaitForExit(15000) -or $process.ExitCode -ne 0) {
            throw 'WiseNote did not exit cleanly after closing its main window'
        }
    } finally {
        if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
        $process.Dispose()
    }
}

function Select-InstalledFolder($settings, $process, $directory) {
    Invoke-AppButton $settings '选择文件夹'
    $dialogCondition = [Windows.Automation.AndCondition]::new(
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ProcessIdProperty, $process.Id),
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ClassNameProperty, '#32770'))
    $dialog = Wait-ForControl 'native folder picker' {
        $owned = $settings.FindFirst([Windows.Automation.TreeScope]::Children, $dialogCondition)
        if ($owned) { return $owned }
        [Windows.Automation.AutomationElement]::RootElement.FindFirst([Windows.Automation.TreeScope]::Children, $dialogCondition)
    }
    # The native picker opens at the active directory. IDOK selects the displayed folder in any OS language.
    $confirmCondition = [Windows.Automation.AndCondition]::new(
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Button),
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty, '1'))
    $button = Wait-ForControl 'native select-folder button' {
        $dialog.FindFirst([Windows.Automation.TreeScope]::Descendants, $confirmCondition)
    }
    $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    $apply = Find-FormControl $settings ([Windows.Automation.ControlType]::Button) '应用目录'
    $null = Wait-ForControl 'selected folder ready to apply' { $apply.Current.IsEnabled }
    if ((Get-FieldPattern $settings '数据目录').Current.Value -ne $directory) { throw 'Picker returned a different folder' }
    $apply.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    $null = Wait-ForControl 'same-folder migration to finish' {
        -not $apply.Current.IsEnabled -and (Find-FormControl $settings ([Windows.Automation.ControlType]::Button) '选择文件夹').Current.IsEnabled
    }
}

function Set-InstalledDataDirectory($executable, $directory) {
    $process = Start-Process -FilePath $executable -WorkingDirectory $PSScriptRoot -PassThru -WindowStyle Hidden
    try {
        $main = Find-AppWindow $process '智记 · WiseNote'
        Invoke-AppButton $main '设置'
        $settings = Find-AppWindow $process '设置'
        $null = Get-FieldPattern $settings '数据目录'
        Select-SettingsTab $settings 'API-KEY'
        $null = Find-FormControl $settings ([Windows.Automation.ControlType]::Button) '新增配置'
        $null = Find-FormControl $settings ([Windows.Automation.ControlType]::Button) '最小化'
        Select-SettingsTab $settings '常规'
        (Get-FieldPattern $settings '数据目录').SetValue($directory)
        Invoke-AppButton $settings '应用目录'
        $null = Wait-ForControl 'the migrated database' { Test-Path -LiteralPath "$directory/wisenote.sqlite3" -PathType Leaf }
        $null = Wait-ForControl 'the saved directory' {
            (Get-Content -Raw -LiteralPath (Join-Path (Split-Path $executable) 'settings.toml')).Contains('迁移 数据')
        }
        $null = Wait-ForControl 'folder chooser after migration' {
            (Find-FormControl $settings ([Windows.Automation.ControlType]::Button) '选择文件夹').Current.IsEnabled
        }
        Select-InstalledFolder $settings $process $directory
        Invoke-AppButton $main '关闭'
        if (-not $process.WaitForExit(15000) -or $process.ExitCode -ne 0) {
            throw 'WiseNote did not exit cleanly after directory migration'
        }
    } finally {
        if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit() }
        $process.Dispose()
    }
}
