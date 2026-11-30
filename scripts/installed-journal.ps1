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

function Get-FieldPattern($editor, $name) {
    $field = Find-FormControl $editor ([Windows.Automation.ControlType]::Edit) $name
    $field.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
}

function Test-InstalledJournal($executable, $day, [switch]$Create) {
    $title = 'SHIP journal'
    $body = 'Data retained across upgrade.'
    $process = Start-Process -FilePath $executable -PassThru -WindowStyle Hidden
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
        }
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
