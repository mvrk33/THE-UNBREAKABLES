# Builds dist\Unbreakables.exe.   Run in PowerShell:  .\build.ps1
# If your company does not allow scripts, ask IT. Do not switch the rule off.
#
# Signing: set UNBREAKABLES_CERT to the thumbprint of your company's code-signing
# certificate (in your Windows certificate store) before running. Without it the
# app is built unsigned, and this script says so.
$ErrorActionPreference = 'Stop'
$app = $PSScriptRoot
$dist = Join-Path (Split-Path $app) 'dist'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) { $cargo = 'cargo' }

# Build files are large, so they stay out of the (synced) project folder.
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'unbreakables-build' }

# Without this the program would contain the folder names of whoever builds it, and with
# them a Windows account name.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$flagsBefore = $env:CARGO_ENCODED_RUSTFLAGS
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$rustup=rustup", "--remap-path-prefix=$app=app", "--remap-path-prefix=$env:CARGO_TARGET_DIR=build") -join [char]0x1f

Push-Location $app
try { & $cargo build --release --locked; if ($LASTEXITCODE) { throw 'The build failed.' } } finally { Pop-Location; $env:CARGO_ENCODED_RUSTFLAGS = $flagsBefore }
New-Item -ItemType Directory -Force $dist | Out-Null
$exe = Join-Path $dist 'Unbreakables.exe'
$built = Join-Path $env:CARGO_TARGET_DIR 'release\Unbreakables.exe'
try { Copy-Item $built $exe -Force }
catch [IO.IOException] {
    # Windows locks a program while it runs. We never stop it for you.
    $exe = Join-Path $dist 'Unbreakables-new.exe'
    Copy-Item $built $exe -Force
    Write-Warning 'The old Unbreakables.exe is running. The new one is saved next to it as Unbreakables-new.exe. Quit the old one, delete it, and rename the new one.'
}

$inside = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($exe))
if ($inside.IndexOf($env:USERPROFILE, [StringComparison]::OrdinalIgnoreCase) -ge 0) { Write-Warning 'The program still contains the name of your user folder.' }

# --- Icon and version details -------------------------------------------------
Add-Type -Namespace Unbreakables -Name Res -MemberDefinition @'
[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern IntPtr BeginUpdateResourceW(string file, bool clear);
[DllImport("kernel32.dll", SetLastError = true)] public static extern bool UpdateResourceW(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] data, int size);
[DllImport("kernel32.dll", SetLastError = true)] public static extern bool EndUpdateResourceW(IntPtr h, bool discard);
'@
$version = [regex]::Match((Get-Content (Join-Path $app 'Cargo.toml') -Raw), '(?m)^version = "(\d+)\.(\d+)\.(\d+)"')
$v = 1..3 | ForEach-Object { [int]$version.Groups[$_].Value }

# One block of a version resource: length, value length, type, name, value, children.
function New-Block([string]$name, [byte[]]$value, [int]$valueLength, [int]$text, [byte[][]]$children) {
    $m = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $m
    $pad = { while ($m.Length % 4) { $w.Write([byte]0) } }
    $w.Write([uint16]0); $w.Write([uint16]$valueLength); $w.Write([uint16]$text)
    $w.Write([Text.Encoding]::Unicode.GetBytes($name + "`0")); & $pad
    if ($value) { $w.Write($value) }
    foreach ($c in $children) { if ($c) { & $pad; $w.Write($c) } }
    $w.Flush(); $b = $m.ToArray()
    [BitConverter]::GetBytes([uint16]$b.Length).CopyTo($b, 0)
    , $b
}
function New-Text([string]$k, [string]$t) { New-Block $k ([Text.Encoding]::Unicode.GetBytes($t + "`0")) ($t.Length + 1) 1 @() }
$number = "$($v -join '.').0"
$fixed = New-Object IO.MemoryStream; $fw = New-Object IO.BinaryWriter $fixed
$hi = [uint32]($v[0] * 65536 + $v[1]); $lo = [uint32]($v[2] * 65536)
foreach ($n in @([uint32]4277077181, 0x10000, $hi, $lo, $hi, $lo, 0x3f, 0, 0x40004, 1, 0, 0, 0)) { $fw.Write([uint32]$n) }
$strings = @(
    (New-Text 'FileDescription' 'The Unbreakables'), (New-Text 'ProductName' 'The Unbreakables'),
    (New-Text 'Comments' "Take breaks. Don't break."), (New-Text 'FileVersion' $number),
    (New-Text 'ProductVersion' $number), (New-Text 'OriginalFilename' 'Unbreakables.exe'))
$table = New-Block '040904B0' $null 0 1 $strings
$info = New-Block 'StringFileInfo' $null 0 1 @(, $table)
$tr = New-Block 'Translation' ([byte[]](9, 4, 0xB0, 4)) 4 0 @()
$var = New-Block 'VarFileInfo' $null 0 1 @(, $tr)
$versionData = New-Block 'VS_VERSION_INFO' $fixed.ToArray() 52 0 @($info, $var)

$ico = [IO.File]::ReadAllBytes((Join-Path $app 'icon.ico'))
$h = [Unbreakables.Res]::BeginUpdateResourceW($exe, $false)
if ($h -eq [IntPtr]::Zero) { throw 'Could not open the program to add its icon.' }
$put = { param($type, $id, [byte[]]$data) if (-not [Unbreakables.Res]::UpdateResourceW($h, [IntPtr]$type, [IntPtr]$id, 1033, $data, $data.Length)) { throw 'Could not add the icon or version.' } }
$count = [BitConverter]::ToUInt16($ico, 4)
$group = New-Object Collections.Generic.List[byte]; $group.AddRange([byte[]]$ico[0..5])
for ($i = 0; $i -lt $count; $i++) {
    $e = 6 + 16 * $i
    $size = [BitConverter]::ToInt32($ico, $e + 8); $at = [BitConverter]::ToInt32($ico, $e + 12)
    & $put 3 ($i + 1) ([byte[]]$ico[$at..($at + $size - 1)])
    $group.AddRange([byte[]]$ico[$e..($e + 11)]); $group.AddRange([BitConverter]::GetBytes([uint16]($i + 1)))
}
& $put 14 1 $group.ToArray()
& $put 16 1 $versionData
if (-not [Unbreakables.Res]::EndUpdateResourceW($h, $false)) { throw 'Could not save the icon and version.' }

# --- Signing (always last: any later change would break the signature) ---------
if ($env:UNBREAKABLES_CERT) {
    $cert = Get-ChildItem Cert:\CurrentUser\My, Cert:\LocalMachine\My -CodeSigningCert | Where-Object Thumbprint -eq $env:UNBREAKABLES_CERT | Select-Object -First 1
    if (-not $cert) { throw 'The certificate in UNBREAKABLES_CERT was not found.' }
    $server = if ($env:UNBREAKABLES_TIMESTAMP) { $env:UNBREAKABLES_TIMESTAMP } else { 'http://timestamp.digicert.com' }
    $s = Set-AuthenticodeSignature $exe -Certificate $cert -HashAlgorithm SHA256 -TimestampServer $server
    if ($s.Status -ne 'Valid') { throw "Signing failed: $($s.StatusMessage)" }
    Write-Host "Signed by $($cert.Subject)"
} else {
    Write-Warning 'NOT SIGNED. Set UNBREAKABLES_CERT and run again before giving this to colleagues.'
}
$f = Get-Item $exe
Write-Host ("{0}  {1:N1} MB  SHA256 {2}" -f $exe, ($f.Length / 1MB), (Get-FileHash $exe).Hash)
