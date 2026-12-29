# Run only in a test account without Deathrace. Never update an existing install.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$setup = Join-Path $root "dist\Deathrace-0.1.0-windows-x86_64.exe"
$key = "HKCU:\Software\Deathrace\Installer"
$arp = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Deathrace"
$link = Join-Path ([Environment]::GetFolderPath("Programs")) "Deathrace.lnk"
$folder = Join-Path $env:TEMP ("Deathrace-QA-" + [Guid]::NewGuid())
$game = Join-Path $folder "deathrace.exe"
$remove = Join-Path $folder "Uninstall-Deathrace.exe"
foreach ($path in @($key, $arp, $link, $folder)) {
    if (Test-Path $path) { throw "Existing installation or conflict: $path" }
}
$release = Join-Path $root "target\release\deathrace.exe"
$expected = (Get-FileHash $release).Hash
# Count embedded icon groups, without falling back to the generic shell icon.
Add-Type -Namespace DeathraceQA -Name Shell -MemberDefinition @'
    [System.Runtime.InteropServices.DllImport("shell32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
    public static extern uint ExtractIconEx(string path, int index, IntPtr large, IntPtr small, uint count);
'@
foreach ($binary in @($release, $setup)) {
    $groups = [DeathraceQA.Shell]::ExtractIconEx($binary, -1, [IntPtr]::Zero, [IntPtr]::Zero, 0)
    if ($groups -eq 0 -or $groups -eq [uint32]::MaxValue) { throw "Missing icon: $binary" }
}
try {
    foreach ($step in @("install","update")) {
        $proc = Start-Process $setup -ArgumentList "/S /D=$folder" -Wait -PassThru
        if ($proc.ExitCode -ne 0 -or (Get-ItemProperty $key).Location -ne $folder) {
            throw "$step failed"
        }
        if ((Get-FileHash $game).Hash -ne $expected) { throw "Payload mismatch" }
        $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
        if ($shortcut.TargetPath -ne $game) { throw "Invalid shortcut" }
        Write-Output "$step OK"
        if ($step -eq "install") {
            $run = Start-Process $link -ArgumentList "--smoke" -PassThru
            if (-not $run.WaitForExit(20000) -or $run.ExitCode -ne 0) { throw "Launch failed" }
            Write-Output "Start menu launch OK"
        }
    }
} finally {
    if ((Test-Path $remove) -and (Test-Path $key) -and (Get-ItemProperty $key).Location -eq $folder) {
        $un = Start-Process $remove -ArgumentList "/S" -Wait -PassThru
        if ($un.ExitCode -ne 0) { throw "Uninstall failed" }
    }
}
foreach ($path in @($key, $arp, $link, $game, $remove)) {
    if (Test-Path $path) { throw "Residual item: $path" }
}
Write-Output "Uninstall OK"
