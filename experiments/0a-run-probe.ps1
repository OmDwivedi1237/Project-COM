# Test 0A, step 2. Opens the saved token for this one run only. You run this, not an AI assistant.
$ErrorActionPreference = 'Stop'
$dir = & node "$PSScriptRoot\lib.mjs"
if ($LASTEXITCODE -ne 0) { exit 1 }
$file = Join-Path $dir 'canvas-token.dpapi'
if (-not (Test-Path $file)) { Write-Host 'Stopped: no saved token. Run 0a-save-token.ps1 first.'; exit 1 }

$secure = Get-Content $file | ConvertTo-SecureString
$code = 1
try {
    $env:CANVAS_TOKEN = [Net.NetworkCredential]::new('', $secure).Password
    & node "$PSScriptRoot\0a-canvas-probe.mjs"
    $code = $LASTEXITCODE
} finally {
    Remove-Item Env:CANVAS_TOKEN -ErrorAction SilentlyContinue
}
exit $code
