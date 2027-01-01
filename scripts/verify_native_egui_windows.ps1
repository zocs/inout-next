param(
    [Parameter(Mandatory=$true)][string]$BinaryPath,
    [Parameter(Mandatory=$true)][string]$ReportPath,
    [string]$ExpectedTitle = 'inout',
    [ValidateRange(1,60)][int]$TimeoutSeconds = 15
)

# Run on Windows in an interactive desktop. Keep evidence and isolate preferences.
# This checks startup and idle close, not installation, sharing or signing.
$ErrorActionPreference = 'Stop'
$Binary = (Resolve-Path -LiteralPath $BinaryPath).Path
$Report = [IO.Path]::GetFullPath($ReportPath)
New-Item -ItemType Directory -Force (Split-Path $Report -Parent) | Out-Null
foreach ($Path in @($Report, ($Report + '.stdout.log'), ($Report + '.stderr.log'))) {
    if (Test-Path -LiteralPath $Path) { throw 'Use a fresh report path to preserve existing evidence' }
}
$Working = Join-Path ([IO.Path]::GetTempPath()) ('inout-egui-check-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $Working | Out-Null
$OldPreferences = $env:INOUT_NATIVE_PREFERENCES
$Native = $null
$Failure = $null
$Result = [ordered]@{result='failed'; scope='interactive Windows startup and normal idle close'; startedAt=[DateTime]::UtcNow.ToString('o')}
function Read-SharedLog([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return '' }
    $Stream = New-Object IO.FileStream($Path,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    $Reader = New-Object IO.StreamReader($Stream,[Text.Encoding]::UTF8)
    try { return $Reader.ReadToEnd() } finally { $Reader.Dispose(); $Stream.Dispose() }
}
try {
    $OS = Get-CimInstance Win32_OperatingSystem
    $Result.os = $OS.Caption
    $Result.version = $OS.Version
    $Result.osArchitecture = $OS.OSArchitecture
    $Result.binarySha256 = (Get-FileHash -LiteralPath $Binary).Hash.ToLowerInvariant()
    $Result.graphics = @(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion)
    $env:INOUT_NATIVE_PREFERENCES = Join-Path $Working 'preferences.conf'
    $Native = Start-Process -FilePath $Binary -WorkingDirectory $Working -PassThru -RedirectStandardOutput ($Report + '.stdout.log') -RedirectStandardError ($Report + '.stderr.log')
    # Retain the handle so PowerShell 5 can report a fast loader failure's exit code.
    [void]$Native.Handle
    $Result.pid = $Native.Id
    $Deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    $Ready = $false
    do {
        $Native.Refresh()
        if ($Native.HasExited) {
            $Native.WaitForExit()
            $Result.exitCode = $Native.ExitCode
            $Result.exitCodeHex = '0x' + ([BitConverter]::ToUInt32([BitConverter]::GetBytes([int]$Native.ExitCode),0)).ToString('X8')
            throw ('Native process exited before its application window: ' + (Read-SharedLog ($Report + '.stderr.log')))
        }
        if ($Native.MainWindowHandle -ne [IntPtr]::Zero -and $Native.MainWindowTitle -eq $ExpectedTitle -and $Native.Responding) { $Ready=$true; break }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $Deadline)
    if (-not $Ready) { throw 'No responsive application window appeared within the startup deadline' }
    $Result.windowTitle = $Native.MainWindowTitle
    $Result.windowHandle = $Native.MainWindowHandle.ToInt64()
    if (-not $Native.CloseMainWindow()) { throw 'Normal idle close was not delivered' }
    if (-not $Native.WaitForExit(10000)) { throw 'Idle application did not exit normally; process retained for inspection' }
    $Result.exitCode = $Native.ExitCode
    if ($Native.ExitCode -ne 0) { throw 'Idle application returned a nonzero exit code' }
    $Result.result = 'pass'
} catch {
    $Failure = $_.Exception.Message
    $Result.failure = $Failure
 } finally {
    $Finalization = [ordered]@{}
    try { $Result.stdout = [string](Read-SharedLog ($Report + '.stdout.log')) } catch { $Finalization.stdout=$_.Exception.Message }
    try { $Result.stderr = [string](Read-SharedLog ($Report + '.stderr.log')) } catch { $Finalization.stderr=$_.Exception.Message }
    try { $env:INOUT_NATIVE_PREFERENCES = $OldPreferences } catch { $Finalization.preferences=$_.Exception.Message }
    if ($null -ne $Native) {
        try { $Native.Dispose() } catch { $Finalization.process=$_.Exception.Message }
    }
    $Result.completedAt = [DateTime]::UtcNow.ToString('o')
    if ($Finalization.Count -gt 0) {
        $Result.result='failed'
        $Result.finalizationFailures=$Finalization
        if ($null -eq $Failure) { $Failure='Startup verification finalization failed' }
    }
    $Json = $Result | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText($Report,$Json,(New-Object Text.UTF8Encoding($false)))
    Write-Output $Json
}
if ($null -ne $Failure) { throw $Failure }
