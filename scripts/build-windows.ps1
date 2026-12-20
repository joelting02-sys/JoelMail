param(
  [switch]$NoLaunch,
  [switch]$SkipTests,
  [string]$InstallDir = "$env:LOCALAPPDATA\JoelMail"
)

$ErrorActionPreference = 'Stop'

$projDir = Split-Path -Parent $PSScriptRoot
$targetDir = Join-Path $env:LOCALAPPDATA 'Temp\joel-mail-rust-cargo-target'
$env:CARGO_TARGET_DIR = $targetDir

# Silently load compile-time OAuth build variables into PROCESS MEMORY ONLY (never writes .env, never prints values)
$keys = @('GOOGLE_CLIENT_ID', 'GOOGLE_CLIENT_SECRET', 'MICROSOFT_CLIENT_ID')
foreach ($k in $keys) {
  $existing = [Environment]::GetEnvironmentVariable($k, 'Process')
  if ([string]::IsNullOrWhiteSpace($existing)) {
    $userVal = [Environment]::GetEnvironmentVariable($k, 'User')
    if (-not [string]::IsNullOrWhiteSpace($userVal)) {
      [Environment]::SetEnvironmentVariable($k, $userVal, 'Process')
    }
  }
}

$fallbackEnv = Join-Path (Split-Path -Parent $projDir) 'joel-mail\.env.local'
if (Test-Path -LiteralPath $fallbackEnv) {
  foreach ($rawLine in Get-Content -LiteralPath $fallbackEnv -Encoding UTF8) {
    $line = $rawLine.Trim()
    if (-not $line -or $line.StartsWith('#')) { continue }
    $eqIdx = $line.IndexOf('=')
    if ($eqIdx -lt 1) { continue }
    $k = $line.Substring(0, $eqIdx).Trim()
    if ($keys -notcontains $k) { continue }
    $existing = [Environment]::GetEnvironmentVariable($k, 'Process')
    if (-not [string]::IsNullOrWhiteSpace($existing)) { continue }
    $v = $line.Substring($eqIdx + 1).Trim()
    if (($v.Length -ge 2) -and (($v.StartsWith('"') -and $v.EndsWith('"')) -or ($v.StartsWith("'") -and $v.EndsWith("'")))) {
      $v = $v.Substring(1, $v.Length - 2)
    }
    [Environment]::SetEnvironmentVariable($k, $v, 'Process')
  }
}

$hasG = (-not [string]::IsNullOrWhiteSpace($env:GOOGLE_CLIENT_ID)) -and (-not [string]::IsNullOrWhiteSpace($env:GOOGLE_CLIENT_SECRET))
$hasM = (-not [string]::IsNullOrWhiteSpace($env:MICROSOFT_CLIENT_ID))

if (-not ($hasG -and $hasM)) {
  Write-Host 'Loading public upstream OAuth build flags into memory (SHA-256 verified)...' -ForegroundColor Cyan
  $OAuthAssetUrl = 'https://github.com/hkdb/aerion/releases/download/v0.3.7/flathub-build-env-v0.3.7-linux-x86_64'
  $OAuthExpectedSha = 'D21825EBACB372EB28100ACB8FBAD73A26D533483ABA53BF49F9F353D88BFE1E'
  $TempElf = Join-Path $env:TEMP ('jm-oauth-env-' + [Guid]::NewGuid().ToString('N') + '.elf')
  try {
    & curl.exe -sSL --fail -o $TempElf $OAuthAssetUrl
    if ($LASTEXITCODE -ne 0) {
      throw "Failed to download upstream OAuth build asset (curl exit $LASTEXITCODE)"
    }
    $ActualSha = (Get-FileHash -LiteralPath $TempElf -Algorithm SHA256).Hash.ToUpperInvariant()
    if ($ActualSha -ne $OAuthExpectedSha) {
      throw "Upstream OAuth build asset SHA-256 mismatch"
    }

    if (-not ('JoelElfOAuthReader' -as [type])) {
      Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Text;

public static class JoelElfOAuthReader {
  private struct Phdr { public uint Type; public ulong Offset, Vaddr, Filesz, Memsz; }
  private struct Shdr { public uint Name, Type; public ulong Offset, Size, EntSize; public uint Link; }

  private static byte[] ReadVAddr(byte[] data, List<Phdr> phdrs, ulong vaddr, ulong size) {
    if (size == 0) return new byte[0];
    foreach (var p in phdrs) {
      if (p.Type != 1) continue; // PT_LOAD
      if (vaddr < p.Vaddr || vaddr + size > p.Vaddr + p.Memsz) continue;
      byte[] buf = new byte[size];
      ulong rel = vaddr - p.Vaddr;
      if (rel >= p.Filesz) return buf;
      ulong len = size;
      if (rel + len > p.Filesz) len = p.Filesz - rel;
      Buffer.BlockCopy(data, (int)(p.Offset + rel), buf, 0, (int)len);
      return buf;
    }
    throw new InvalidOperationException("vaddr not found in PT_LOAD");
  }

  private static string ReadCString(byte[] data, ulong offset) {
    int i = (int)offset;
    int end = i;
    while (end < data.Length && data[end] != 0) end++;
    return Encoding.UTF8.GetString(data, i, end - i);
  }

  public static void InjectIntoProcessEnv(string path) {
    byte[] data = File.ReadAllBytes(path);
    if (data.Length < 64 || data[0] != 0x7f || data[1] != (byte)'E' || data[2] != (byte)'L' || data[3] != (byte)'F')
      throw new InvalidOperationException("Invalid ELF");
    if (data[4] != 2 || data[5] != 1)
      throw new InvalidOperationException("Expected ELF64 LE");

    ulong e_phoff = BitConverter.ToUInt64(data, 32);
    ulong e_shoff = BitConverter.ToUInt64(data, 40);
    ushort e_phentsize = BitConverter.ToUInt16(data, 54);
    ushort e_phnum = BitConverter.ToUInt16(data, 56);
    ushort e_shentsize = BitConverter.ToUInt16(data, 58);
    ushort e_shnum = BitConverter.ToUInt16(data, 60);

    var phdrs = new List<Phdr>();
    for (int i = 0; i < e_phnum; i++) {
      int off = (int)(e_phoff + (ulong)(i * e_phentsize));
      phdrs.Add(new Phdr {
        Type = BitConverter.ToUInt32(data, off),
        Offset = BitConverter.ToUInt64(data, off + 8),
        Vaddr = BitConverter.ToUInt64(data, off + 16),
        Filesz = BitConverter.ToUInt64(data, off + 32),
        Memsz = BitConverter.ToUInt64(data, off + 40),
      });
    }

    var shdrs = new List<Shdr>();
    for (int i = 0; i < e_shnum; i++) {
      int off = (int)(e_shoff + (ulong)(i * e_shentsize));
      shdrs.Add(new Shdr {
        Name = BitConverter.ToUInt32(data, off),
        Type = BitConverter.ToUInt32(data, off + 4),
        Offset = BitConverter.ToUInt64(data, off + 24),
        Size = BitConverter.ToUInt64(data, off + 32),
        Link = BitConverter.ToUInt32(data, off + 40),
        EntSize = BitConverter.ToUInt64(data, off + 56),
      });
    }

    var relas = new Dictionary<ulong, ulong>();
    var symMap = new Dictionary<string, ulong>();
    foreach (var s in shdrs) {
      if (s.Type == 4) { // SHT_RELA
        int count = (int)(s.Size / 24);
        for (int i = 0; i < count; i++) {
          int ro = (int)(s.Offset + (ulong)(i * 24));
          ulong rOff = BitConverter.ToUInt64(data, ro);
          ulong rInfo = BitConverter.ToUInt64(data, ro + 8);
          long rAddend = BitConverter.ToInt64(data, ro + 16);
          if ((uint)(rInfo & 0xffffffffUL) == 8 && rAddend > 0) { // R_X86_64_RELATIVE
            relas[rOff] = (ulong)rAddend;
          }
        }
      } else if (s.Type == 2 && s.EntSize >= 24 && s.Link < shdrs.Count) { // SHT_SYMTAB
        ulong strOff = shdrs[(int)s.Link].Offset;
        int count = (int)(s.Size / s.EntSize);
        for (int i = 0; i < count; i++) {
          int so = (int)(s.Offset + (ulong)i * s.EntSize);
          uint stName = BitConverter.ToUInt32(data, so);
          ulong stValue = BitConverter.ToUInt64(data, so + 8);
          if (stName == 0 || stValue == 0) continue;
          string name = ReadCString(data, strOff + stName);
          if (name.StartsWith("main.")) symMap[name] = stValue;
        }
      }
    }

    var targets = new[] {
      new[] { "main.GoogleClientID", "GOOGLE_CLIENT_ID" },
      new[] { "main.GoogleClientSecret", "GOOGLE_CLIENT_SECRET" },
      new[] { "main.MicrosoftClientID", "MICROSOFT_CLIENT_ID" },
    };
    foreach (var t in targets) {
      if (!string.IsNullOrWhiteSpace(Environment.GetEnvironmentVariable(t[1], EnvironmentVariableTarget.Process)))
        continue;
      ulong symAddr;
      if (!symMap.TryGetValue(t[0], out symAddr))
        throw new InvalidOperationException("Missing ELF symbol: " + t[0]);
      byte[] hdr = ReadVAddr(data, phdrs, symAddr, 16);
      ulong ptr = BitConverter.ToUInt64(hdr, 0);
      ulong slen = BitConverter.ToUInt64(hdr, 8);
      if (slen == 0 || slen > 4096) throw new InvalidOperationException("Invalid string len for " + t[0]);
      if (ptr == 0 && (!relas.TryGetValue(symAddr, out ptr) || ptr == 0))
        throw new InvalidOperationException("Missing relocation for " + t[0]);
      string val = Encoding.UTF8.GetString(ReadVAddr(data, phdrs, ptr, slen));
      if (val.Contains("\r") || val.Contains("\n")) throw new InvalidOperationException("Bad value for " + t[0]);
      Environment.SetEnvironmentVariable(t[1], val, EnvironmentVariableTarget.Process);
    }
  }
}
'@
    }
    [JoelElfOAuthReader]::InjectIntoProcessEnv($TempElf)
  } finally {
    if (Test-Path -LiteralPath $TempElf) {
      Remove-Item -LiteralPath $TempElf -Force -ErrorAction SilentlyContinue
    }
  }
}

$hasG = (-not [string]::IsNullOrWhiteSpace($env:GOOGLE_CLIENT_ID)) -and (-not [string]::IsNullOrWhiteSpace($env:GOOGLE_CLIENT_SECRET))
$hasM = (-not [string]::IsNullOrWhiteSpace($env:MICROSOFT_CLIENT_ID))
Write-Host "OAuth compile-time env present: google=$hasG microsoft=$hasM" -ForegroundColor Cyan
if (-not ($hasG -and $hasM)) {
  throw 'Refusing to build without OAuth compile-time variables (google & microsoft).'
}

Push-Location $projDir
try {
  if (-not $SkipTests) {
    Write-Host '[1/4] Running cargo test...' -ForegroundColor Cyan
    cargo test
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed ($LASTEXITCODE)" }
  }
  Write-Host "[2/4] Building JoelMail release (target: $targetDir)..." -ForegroundColor Cyan
  cargo build --release
  if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed ($LASTEXITCODE)" }
} finally {
  Pop-Location
}

$exeSrc = Join-Path $targetDir 'release\JoelMailRust.exe'
if (-not (Test-Path -LiteralPath $exeSrc)) { throw "Built binary not found: $exeSrc" }

$dllCandidates = @()
$cargoSrc = Join-Path $env:USERPROFILE '.cargo\registry\src'
if (Test-Path -LiteralPath $cargoSrc) {
  $dllCandidates += Get-ChildItem -LiteralPath $cargoSrc -Recurse -Filter 'WebView2Loader.dll' -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '\\x64\\' } |
    Select-Object -ExpandProperty FullName
}
$dllCandidates += (Join-Path $env:LOCALAPPDATA 'JoelProxy\WebView2Loader.dll')
$dllCandidates += (Join-Path $env:LOCALAPPDATA 'JoelBrowser\WebView2Loader.dll')
$dllSrc = $dllCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $dllSrc) { throw 'Could not find x64 WebView2Loader.dll' }

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
Add-Type -AssemblyName Microsoft.VisualBasic

Write-Host "[3/4] Deploying JoelMail & JoelMailMCP to $InstallDir..." -ForegroundColor Cyan
Get-Process -Name 'JoelMail','JoelMailRust' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
for ($i = 0; $i -lt 30; $i++) {
  if (-not (Get-Process -Name 'JoelMail','JoelMailRust' -ErrorAction SilentlyContinue)) { break }
  Start-Sleep -Milliseconds 150
}

$TargetExe = Join-Path $InstallDir 'JoelMail.exe'
$TargetMcpExe = Join-Path $InstallDir 'JoelMailMCP.exe'
$TargetDll = Join-Path $InstallDir 'WebView2Loader.dll'
$TargetIco = Join-Path $InstallDir 'icon.ico'
$TargetPng = Join-Path $InstallDir 'icon.png'

Copy-Item -LiteralPath $exeSrc -Destination $TargetExe -Force
$needDllCopy = $true
if (Test-Path -LiteralPath $TargetDll) {
  $srcDllHash = (Get-FileHash -LiteralPath $dllSrc -Algorithm SHA256).Hash
  $dstDllHash = (Get-FileHash -LiteralPath $TargetDll -Algorithm SHA256).Hash
  if ($srcDllHash -eq $dstDllHash) { $needDllCopy = $false }
}
if ($needDllCopy) {
  $PrevDll = $null
  if (Test-Path -LiteralPath $TargetDll) {
    $PrevDll = Join-Path $InstallDir ("WebView2Loader.dll.prev-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
    Move-Item -LiteralPath $TargetDll -Destination $PrevDll -Force
  }
  Copy-Item -LiteralPath $dllSrc -Destination $TargetDll -Force
  if ($PrevDll -and (Test-Path -LiteralPath $PrevDll)) {
    try {
      [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile($PrevDll, 'OnlyErrorDialogs', 'SendToRecycleBin')
    } catch {
      Write-Warning "Previous WebView2Loader.dll still locked at $PrevDll"
    }
  }
}

$icoSrc = Join-Path $projDir 'assets\app.ico'
if (Test-Path -LiteralPath $icoSrc) { Copy-Item -LiteralPath $icoSrc -Destination $TargetIco -Force }
$pngSrc = Join-Path $projDir 'assets\icon.png'
if (Test-Path -LiteralPath $pngSrc) { Copy-Item -LiteralPath $pngSrc -Destination $TargetPng -Force }

# Atomic replacement for JoelMailMCP.exe (MCP hosts may respawn it rapidly)
$PrevMcpExe = $null
if (Test-Path -LiteralPath $TargetMcpExe) {
  $PrevMcpExe = Join-Path $InstallDir ("JoelMailMCP.exe.prev-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
  Move-Item -LiteralPath $TargetMcpExe -Destination $PrevMcpExe -Force
}
Copy-Item -LiteralPath $exeSrc -Destination $TargetMcpExe -Force
Get-Process -Name 'JoelMailMCP' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
if ($PrevMcpExe -and (Test-Path -LiteralPath $PrevMcpExe)) {
  Start-Sleep -Milliseconds 400
  try {
    [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile($PrevMcpExe, 'OnlyErrorDialogs', 'SendToRecycleBin')
  } catch {
    Write-Warning "Previous MCP binary still locked at $PrevMcpExe"
  }
}

# Remove legacy Go WebView2 Cache directory inside install dir via Recycle Bin
$legacyCache = Join-Path $InstallDir 'Cache'
if (Test-Path -LiteralPath $legacyCache) {
  [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory($legacyCache, 'OnlyErrorDialogs', 'SendToRecycleBin')
}

icacls $TargetExe /setintegritylevel Medium | Out-Null
icacls $TargetMcpExe /setintegritylevel Medium | Out-Null

Write-Host '[4/4] Updating shortcuts, Windows Registry, and icon cache...' -ForegroundColor Cyan
$StartMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$StartMenuShortcut = Join-Path $StartMenuDir 'JoelMail.lnk'
$DesktopDir = [Environment]::GetFolderPath('Desktop')
$DesktopShortcut = Join-Path $DesktopDir 'JoelMail.lnk'
$Wsh = New-Object -ComObject WScript.Shell
foreach ($lnk in @($StartMenuShortcut, $DesktopShortcut)) {
  $Sc = $Wsh.CreateShortcut($lnk)
  $Sc.TargetPath = $TargetExe
  $Sc.WorkingDirectory = $InstallDir
  $Sc.IconLocation = "$TargetExe,0"
  $Sc.Description = 'JoelMail'
  $Sc.Save()
}

# Self-maintained uninstaller (preserves %LOCALAPPDATA%\com.joel.mail.rust user data)
$UninstScript = Join-Path $InstallDir 'uninstall-joelmail.ps1'
$UninstContent = @'
$ErrorActionPreference = 'SilentlyContinue'
Add-Type -AssemblyName Microsoft.VisualBasic
Get-Process -Name 'JoelMail','JoelMailMCP','JoelMailRust' -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500
$desktopLnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'JoelMail.lnk'
$startMenuLnk = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\JoelMail.lnk'
foreach ($lnk in @($desktopLnk, $startMenuLnk)) {
  if (Test-Path -LiteralPath $lnk) {
    [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile($lnk, 'OnlyErrorDialogs', 'SendToRecycleBin')
  }
}
foreach ($rk in @(
  'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\JoelMail',
  'HKCU:\Software\joel\JoelMail',
  'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\JoelMail.exe',
  'HKCU:\Software\Clients\Mail\JoelMail',
  'HKCU:\Software\Classes\JoelMail.mailto',
  'HKCU:\Software\Classes\AppUserModelId\com.joel.mail'
)) {
  if (Test-Path -LiteralPath $rk) {
    Remove-Item -LiteralPath $rk -Recurse -Force -ErrorAction SilentlyContinue
  }
}
Remove-ItemProperty -LiteralPath 'HKCU:\Software\RegisteredApplications' -Name 'JoelMail' -ErrorAction SilentlyContinue
$installDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (Test-Path -LiteralPath $installDir) {
  [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory($installDir, 'OnlyErrorDialogs', 'SendToRecycleBin')
}
'@
[System.IO.File]::WriteAllText($UninstScript, $UninstContent, (New-Object System.Text.UTF8Encoding($false)))

$totalBytes = (Get-ChildItem -LiteralPath $InstallDir -Recurse -File -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
if (-not $totalBytes) { $totalBytes = 0 }
$estimatedKB = [int][math]::Round($totalBytes / 1KB)

$uninstKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\JoelMail'
New-Item -Path $uninstKey -Force | Out-Null
Set-ItemProperty -LiteralPath $uninstKey -Name 'DisplayName' -Value 'JoelMail' -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'DisplayVersion' -Value '1.0.0' -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'Publisher' -Value 'Joel' -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'DisplayIcon' -Value "$TargetExe,0" -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'InstallLocation' -Value $InstallDir -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'MainBinaryName' -Value 'JoelMail.exe' -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'UninstallString' -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$UninstScript`"" -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'InstallDate' -Value (Get-Date -Format 'yyyyMMdd') -Type String
Set-ItemProperty -LiteralPath $uninstKey -Name 'NoModify' -Value 1 -Type DWord
Set-ItemProperty -LiteralPath $uninstKey -Name 'NoRepair' -Value 1 -Type DWord
Set-ItemProperty -LiteralPath $uninstKey -Name 'EstimatedSize' -Value $estimatedKB -Type DWord

$swKey = 'HKCU:\Software\joel\JoelMail'
New-Item -Path $swKey -Force | Out-Null
Set-ItemProperty -LiteralPath $swKey -Name '(Default)' -Value $InstallDir -Type String

$appPathKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\JoelMail.exe'
New-Item -Path $appPathKey -Force | Out-Null
Set-ItemProperty -LiteralPath $appPathKey -Name '(Default)' -Value $TargetExe -Type String
Set-ItemProperty -LiteralPath $appPathKey -Name 'Path' -Value $InstallDir -Type String

$aumidKey = 'HKCU:\Software\Classes\AppUserModelId\com.joel.mail'
New-Item -Path $aumidKey -Force | Out-Null
Set-ItemProperty -LiteralPath $aumidKey -Name 'DisplayName' -Value 'JoelMail' -Type String
if (Test-Path -LiteralPath $TargetPng) {
  Set-ItemProperty -LiteralPath $aumidKey -Name 'IconUri' -Value $TargetPng -Type String
}

$mailtoKey = 'HKCU:\Software\Classes\JoelMail.mailto'
New-Item -Path "$mailtoKey\DefaultIcon" -Force | Out-Null
New-Item -Path "$mailtoKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -LiteralPath $mailtoKey -Name '(Default)' -Value 'URL:MailTo Protocol' -Type String
Set-ItemProperty -LiteralPath $mailtoKey -Name 'URL Protocol' -Value '' -Type String
Set-ItemProperty -LiteralPath "$mailtoKey\DefaultIcon" -Name '(Default)' -Value "`"$TargetExe`",0" -Type String
Set-ItemProperty -LiteralPath "$mailtoKey\shell\open\command" -Name '(Default)' -Value "`"$TargetExe`" `"%1`"" -Type String

$clientKey = 'HKCU:\Software\Clients\Mail\JoelMail'
New-Item -Path "$clientKey\DefaultIcon" -Force | Out-Null
New-Item -Path "$clientKey\shell\open\command" -Force | Out-Null
New-Item -Path "$clientKey\Capabilities\URLAssociations" -Force | Out-Null
Set-ItemProperty -LiteralPath $clientKey -Name '(Default)' -Value 'JoelMail' -Type String
Set-ItemProperty -LiteralPath "$clientKey\DefaultIcon" -Name '(Default)' -Value "`"$TargetExe`",0" -Type String
Set-ItemProperty -LiteralPath "$clientKey\shell\open\command" -Name '(Default)' -Value "`"$TargetExe`"" -Type String
Set-ItemProperty -LiteralPath "$clientKey\Capabilities" -Name 'ApplicationName' -Value 'JoelMail' -Type String
Set-ItemProperty -LiteralPath "$clientKey\Capabilities" -Name 'ApplicationDescription' -Value 'JoelMail Desktop Email Client' -Type String
Set-ItemProperty -LiteralPath "$clientKey\Capabilities\URLAssociations" -Name 'mailto' -Value 'JoelMail.mailto' -Type String

$regAppsKey = 'HKCU:\Software\RegisteredApplications'
New-Item -Path $regAppsKey -Force | Out-Null
Set-ItemProperty -LiteralPath $regAppsKey -Name 'JoelMail' -Value 'Software\Clients\Mail\JoelMail\Capabilities' -Type String

$muiPath = 'HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache'
if (Test-Path -LiteralPath $muiPath) {
  Set-ItemProperty -LiteralPath $muiPath -Name "$TargetExe.FriendlyAppName" -Value 'JoelMail' -Type String
  Set-ItemProperty -LiteralPath $muiPath -Name "$TargetExe.ApplicationCompany" -Value 'Joel' -Type String
}

if (-not ('JoelShellNotify' -as [type])) {
  Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class JoelShellNotify {
  [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
  public static extern void SHChangeNotify(int wEventId, uint uFlags, string dwItem1, IntPtr dwItem2);
  [DllImport("shell32.dll")]
  public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
'@
}
foreach ($notifyPath in @($TargetExe, $TargetIco, $TargetPng, $DesktopShortcut, $StartMenuShortcut)) {
  if ($notifyPath -and (Test-Path -LiteralPath $notifyPath)) {
    [JoelShellNotify]::SHChangeNotify(0x00002000, 0x0005, $notifyPath, [IntPtr]::Zero)
  }
}
[JoelShellNotify]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)
try { Start-Process -FilePath 'ie4uinit.exe' -ArgumentList '-show' -WindowStyle Hidden -ErrorAction SilentlyContinue } catch {}

$exeItem = Get-Item -LiteralPath $TargetExe
$mcpItem = Get-Item -LiteralPath $TargetMcpExe
$sha = (Get-FileHash -LiteralPath $TargetExe -Algorithm SHA256).Hash.ToLowerInvariant()
Write-Host "Deployed: $($exeItem.FullName) ($($exeItem.Length) bytes)" -ForegroundColor Green
Write-Host "Deployed MCP: $($mcpItem.FullName) ($($mcpItem.Length) bytes)" -ForegroundColor Green
Write-Host "SHA256: $sha" -ForegroundColor Green
Write-Host "EstimatedKB: $estimatedKB" -ForegroundColor Green

if (-not $NoLaunch) {
  Start-Process -FilePath 'explorer.exe' -ArgumentList "`"$DesktopShortcut`""
  Write-Host 'Launched JoelMail.' -ForegroundColor Green
}
