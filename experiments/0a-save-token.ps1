# Test 0A, step 1. Asks for your Canvas address and token, and saves the token encrypted for your Windows account.
# You run this, not an AI assistant. Never paste the token into a chat, a file or a command.
$ErrorActionPreference = 'Stop'
$dir = & node "$PSScriptRoot\lib.mjs"
if ($LASTEXITCODE -ne 0) { exit 1 }

$typed = (Read-Host 'Your Canvas address, for example school.instructure.com').Trim()
if ($typed -notmatch '^[a-z]+://') { $typed = "https://$typed" }
$address = $null
if (-not [Uri]::TryCreate($typed, [UriKind]::Absolute, [ref]$address) -or $address.Scheme -ne 'https' -or $address.UserInfo -or $address.Host -notlike '*.*') {
    Write-Host 'Stopped: that is not an https address. Nothing was saved.'
    exit 1
}

Write-Host "In Canvas: Account, Settings, Approved Integrations, New Access Token. Let it expire in 7 days."
$secure = Read-Host 'Paste the token here (it stays hidden), then press Enter' -AsSecureString
$plain = [Net.NetworkCredential]::new('', $secure).Password.Trim()
# Some windows type a hidden control character for Ctrl+V instead of pasting.
if ($plain.Length -lt 20 -or $plain -match '[\s\x00-\x1f]') {
    Write-Host 'Stopped: that does not look like a whole token. Run this again and paste with a right click. Nothing was saved.'
    exit 1
}
ConvertTo-SecureString $plain -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -Path (Join-Path $dir 'canvas-token.dpapi') -Encoding ascii
$plain = $null
Set-Content -Path (Join-Path $dir 'canvas-address.txt') -Value $address.GetLeftPart([UriPartial]::Authority) -Encoding ascii
Write-Host "Saved, encrypted, in $dir"
Write-Host 'Now copy some other text, so the token leaves the clipboard. With clipboard history on: Win+V, delete the entry.'
