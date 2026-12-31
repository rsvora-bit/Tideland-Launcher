# Fails unless every file carries a valid Authenticode signature of the expected publisher:
# trusted by Windows, SHA-256, with a trusted timestamp.
#   pwsh scripts/verify-authenticode.ps1 -Publisher 'Name on the certificate' -Path a.exe,b.msi
param([Parameter(Mandatory)][string]$Publisher, [Parameter(Mandatory)][string[]]$Path)
$ErrorActionPreference = 'Stop'
$signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" -ErrorAction SilentlyContinue |
  Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $signtool) { throw 'signtool.exe was not found; install the Windows SDK' }
$failed = $false
foreach ($file in $Path) {
  $problems = @()
  if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { $problems += 'the file is missing' }
  else {
    $signature = Get-AuthenticodeSignature -LiteralPath $file
    if ($signature.Status -ne 'Valid') { $problems += "signature is $($signature.Status)" }
    if ($signature.SignerCertificate) {
      $name = $signature.SignerCertificate.GetNameInfo('SimpleName', $false)
      if ($name -cne $Publisher) { $problems += "signed by '$name', expected '$Publisher'" }
      if ($signature.SignerCertificate.SignatureAlgorithm.FriendlyName -match 'sha1|md5') { $problems += 'the certificate uses an old hash' }
    }
    if (-not $signature.TimeStamperCertificate) { $problems += 'there is no timestamp' }
    # /pa: the policy Windows uses for programs, /all: every signature, /tw: a missing timestamp is an error here.
    # Windows PowerShell would take every line on the error output for an exception.
    $ErrorActionPreference = 'Continue'
    $output = & $signtool.FullName verify /pa /all /tw /v $file 2>&1 | Out-String
    $ErrorActionPreference = 'Stop'
    if ($LASTEXITCODE -ne 0) { $problems += "signtool refused it (code $LASTEXITCODE)" }
    $hashes = [regex]::Matches($output, 'Hash of file \((\w+)\)') | ForEach-Object { $_.Groups[1].Value }
    if (-not $hashes -or ($hashes | Where-Object { $_ -ne 'sha256' })) { $problems += "file hash is '$($hashes -join ', ')', expected sha256" }
  }
  if ($problems) { $failed = $true; Write-Host "::error::$(Split-Path $file -Leaf): $($problems -join '; ')" }
  else { Write-Host "OK $(Split-Path $file -Leaf): $Publisher, timestamp by $($signature.TimeStamperCertificate.GetNameInfo('SimpleName', $false))" }
}
if ($failed) { exit 1 }
exit 0
