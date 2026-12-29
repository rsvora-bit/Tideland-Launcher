$out = "audit-bundle.md"
$skip = @("node_modules","dist","build","out",".git",".vs",".idea","__pycache__","target")
$ext = @(".md",".json",".yml",".yaml",".toml",".iss",".nsi",".xml",".csproj",".ts",".tsx",".js",".jsx",".cs",".rs",".py",".ps1",".sh",".html",".css")
"# Audit bundle`n`n## Soubory" | Set-Content $out -Encoding UTF8
Get-ChildItem -Recurse -File | Where-Object {
    $p = $_.FullName
    $skipHit = $false
    foreach ($s in $skip) { if ($p -like "*\$s\*") { $skipHit = $true; break } }
    -not $skipHit -and $ext -contains $_.Extension -and $_.Length -lt 300KB -and $_.Name -ne $out
} | ForEach-Object {
    $rel = Resolve-Path $_.FullName -Relative
    "`n### $rel`n``````" | Add-Content $out -Encoding UTF8
    $txt = Get-Content $_.FullName -Raw -Encoding UTF8
    $txt -replace '(?i)(token|api[_-]?key|secret|password)\s*[:=]\s*\S+', '$1=[REDACTED]' | Add-Content $out -Encoding UTF8
    "``````" | Add-Content $out -Encoding UTF8
}
