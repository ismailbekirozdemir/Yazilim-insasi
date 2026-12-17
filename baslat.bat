@echo off
chcp 65001 >nul
cd /d "%~dp0backend"

echo ============================================
echo   Otel Yonetim Paneli Baslatiliyor...
echo   Adres: http://127.0.0.1:3000
echo ============================================
echo.

start "" /min powershell -NoProfile -WindowStyle Hidden -Command "for ($i=0; $i -lt 180; $i++) { try { $r = Invoke-WebRequest -Uri 'http://127.0.0.1:3000' -UseBasicParsing -TimeoutSec 2; Start-Process 'http://127.0.0.1:3000'; Start-Process 'http://127.0.0.1:3000/oda-tut.html'; break } catch { Start-Sleep -Seconds 1 } }"

if exist "target\release\yazilim-insasi.exe" (
    "target\release\yazilim-insasi.exe"
) else (
    cargo run
)

if %ERRORLEVEL% neq 0 (
    echo.
    echo Sunucu hata ile kapandi. XAMPP MySQL'in calistigindan emin olun.
    pause
)
