# The check must pass real signatures and refuse everything else. Uses only files that are already on Windows.
$ErrorActionPreference = 'Stop'
$check = "$PSScriptRoot/verify-authenticode.ps1"
$shell = (Get-Process -Id $PID).Path
$work = Join-Path ([IO.Path]::GetTempPath()) "authenticode-$([guid]::NewGuid())"
New-Item -ItemType Directory $work | Out-Null
function Test-Case([string]$name, [bool]$pass, [string]$publisher, [string]$file, [string]$says) {
  $output = & $shell -NoProfile -ExecutionPolicy Bypass -File $check -Publisher $publisher -Path $file | Out-String
  if (($LASTEXITCODE -eq 0) -ne $pass -or $output -notmatch $says) { throw "${name}: exit $LASTEXITCODE, $output" }
  Write-Host "ok $name"
}
try {
  # A program with the signature inside, not in a catalogue of Windows.
  $signed = Get-ChildItem "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" -ErrorAction SilentlyContinue |
    Where-Object { (Get-AuthenticodeSignature $_.FullName).SignatureType -eq 'Authenticode' } | Select-Object -First 1
  if (-not $signed) { throw 'No signed program to test with' }
  $publisher = (Get-AuthenticodeSignature $signed.FullName).SignerCertificate.GetNameInfo('SimpleName', $false)
  Test-Case 'a valid signature with a timestamp passes' $true $publisher $signed.FullName 'OK '
  Test-Case 'another publisher is refused' $false 'Somebody Else' $signed.FullName "expected 'Somebody Else'"
  $changed = "$work\changed.exe"; $bytes = [IO.File]::ReadAllBytes($signed.FullName); $bytes[4096] = $bytes[4096] -bxor 1
  [IO.File]::WriteAllBytes($changed, $bytes)
  Test-Case 'a changed file is refused' $false $publisher $changed 'HashMismatch'
  $plain = "$work\plain.exe"; Copy-Item (Get-Command node).Source $plain
  $data = [IO.File]::ReadAllBytes($plain); $pe = [BitConverter]::ToInt32($data, 60)
  # The entry that points to the signature is emptied, which leaves an unsigned program.
  for ($i = 0; $i -lt 8; $i++) { $data[$pe + 24 + 112 + 32 + $i] = 0 }
  [IO.File]::WriteAllBytes($plain, $data)
  Test-Case 'an unsigned file is refused' $false $publisher $plain 'NotSigned'
  Test-Case 'a missing file is refused' $false $publisher "$work\none.exe" 'missing'
} finally { Remove-Item -Recurse -Force $work }
exit 0
