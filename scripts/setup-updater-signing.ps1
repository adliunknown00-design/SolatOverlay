$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$keyPath = Join-Path $HOME '.tauri\solat-overlay-updater.key'
$publicKeyPath = "$keyPath.pub"
$gh = Get-Command gh.exe -ErrorAction SilentlyContinue
if (-not $gh) {
    throw 'GitHub CLI (gh) tidak dijumpai dalam PATH. Buka PowerShell baharu selepas pemasangan dan jalankan semula.'
}

& $gh.Source auth status | Out-Null
if ($LASTEXITCODE -ne 0) {
    throw 'Log masuk dahulu dengan: gh auth login'
}

Push-Location $repoRoot
try {
    if (-not (Test-Path $keyPath)) {
        Write-Host 'Menjana private key updater. Jika CLI meminta password, tekan Enter untuk password kosong (workflow ini menggunakan key tanpa password).'
        & node (Join-Path $repoRoot 'node_modules\@tauri-apps\cli\tauri.js') signer generate -w $keyPath
        if ($LASTEXITCODE -ne 0) { throw 'Gagal menjana signing key.' }
    } else {
        Write-Host "Signing key sedia ada akan digunakan: $keyPath"
    }

    if (-not (Test-Path $publicKeyPath)) {
        throw "Public key tidak ditemui: $publicKeyPath"
    }

    $publicKey = (Get-Content -Raw -LiteralPath $publicKeyPath).Trim()
    $configPath = Join-Path $repoRoot 'src-tauri\tauri.conf.json'
    $config = Get-Content -Raw -LiteralPath $configPath
    if (-not $config.Contains('__TAURI_UPDATER_PUBLIC_KEY__')) {
        throw 'Placeholder public key tidak ditemui dalam tauri.conf.json; tiada fail diubah.'
    }
    $escapedPublicKey = $publicKey.Replace('\', '\\').Replace('"', '\"')
    $config = $config.Replace('__TAURI_UPDATER_PUBLIC_KEY__', $escapedPublicKey)
    [System.IO.File]::WriteAllText($configPath, $config, [System.Text.UTF8Encoding]::new($false))

    Write-Host 'Private key akan dihantar terus kepada GitHub CLI; nilainya tidak dicetak.'
    $privateKey = Get-Content -Raw -LiteralPath $keyPath
    $privateKey | & $gh.Source secret set TAURI_SIGNING_PRIVATE_KEY --repo adliunknown00-design/SolatOverlay
    if ($LASTEXITCODE -ne 0) { throw 'Gagal menetapkan GitHub secret private key.' }

    Write-Host 'Public key sudah ditulis ke src-tauri/tauri.conf.json.'
    Write-Host 'Jangan commit, muat naik atau hantar fail private key.'
    Write-Host "Private key kekal setempat di: $keyPath"
} finally {
    Pop-Location
}
