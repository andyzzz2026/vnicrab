$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$cargoToml = Join-Path $repoRoot 'Cargo.toml'
$issFile = Join-Path $repoRoot 'installer\vnicrab.iss'
$distDir = Join-Path $repoRoot 'dist'
$releaseExe = Join-Path $repoRoot 'target\release\vnicrab.exe'
$portableExe = Join-Path $distDir 'vnicrab-portable.exe'
$setupExe = Join-Path $distDir 'vnicrab-setup.exe'

# 1. Đọc phiên bản từ Cargo.toml
$cargoContent = Get-Content -Path $cargoToml -Raw
$versionMatch = [regex]::Match($cargoContent, '(?m)^version\s*=\s*"([^"]+)"')
if (-not $versionMatch.Success) {
    throw "Không tìm thấy trường version trong $cargoToml"
}
$version = $versionMatch.Groups[1].Value
Write-Host "==> Đang build VniCrab v$version" -ForegroundColor Cyan

# 2. Tìm trình biên dịch Inno Setup 6 (ISCC.exe)
$iscc = $null
$isccCmd = Get-Command 'iscc' -ErrorAction SilentlyContinue
if ($isccCmd) {
    $iscc = $isccCmd.Source
} else {
    $candidates = @(
        'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
        'C:\Program Files\Inno Setup 6\ISCC.exe',
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')
    )
    foreach ($candidate in $candidates) {
        if (Test-Path $candidate) {
            $iscc = $candidate
            break
        }
    }
}

if (-not $iscc) {
    throw "Không tìm thấy Inno Setup 6 (ISCC.exe). Hãy cài bằng lệnh: winget install --id JRSoftware.InnoSetup --exact"
}
Write-Host "==> Sử dụng Inno Setup: $iscc" -ForegroundColor DarkGray

# 3. Biên dịch bản Release
Push-Location $repoRoot
try {
    Write-Host "==> Đang chạy: cargo build --release" -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release thất bại (exit code $LASTEXITCODE)"
    }

    if (-not (Test-Path $releaseExe)) {
        throw "Không tìm thấy file thành phẩm: $releaseExe"
    }

    # 4. Tạo thư mục dist và sao chép bản Portable
    if (-not (Test-Path $distDir)) {
        New-Item -ItemType Directory -Path $distDir | Out-Null
    }
    Copy-Item -Path $releaseExe -Destination $portableExe -Force

    # 5. Đóng gói bản Cài đặt (Setup Wizard) bằng Inno Setup 6
    Write-Host "==> Đang đóng gói bộ cài đặt Windows..." -ForegroundColor Cyan
    & $iscc "/DMyAppVersion=$version" $issFile
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe thất bại (exit code $LASTEXITCODE)"
    }
} finally {
    Pop-Location
}

# 6. In tóm tắt dung lượng và SHA-256
Write-Host ""
Write-Host "==> Hoàn tất đóng gói VniCrab v$version!" -ForegroundColor Green

$summary = @($portableExe, $setupExe) | ForEach-Object {
    $item = Get-Item $_
    $hash = (Get-FileHash -Path $_ -Algorithm SHA256).Hash
    $sizeDisplay = if ($item.Length -ge 1MB) {
        "{0:N2} MB ({1:N0} B)" -f ($item.Length / 1MB), $item.Length
    } else {
        "{0:N1} KB ({1:N0} B)" -f ($item.Length / 1KB), $item.Length
    }
    [PSCustomObject]@{
        File   = $item.Name
        Size   = $sizeDisplay
        SHA256 = $hash
    }
}

$summary | Format-Table -AutoSize
