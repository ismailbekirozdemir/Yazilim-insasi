@echo off
chcp 65001 >nul
cd /d "%~dp0"

set "PHP_BIN=php"
where php >nul 2>nul
if %ERRORLEVEL% neq 0 (
    if exist "C:\xampp\php\php.exe" (
        set "PHP_BIN=C:\xampp\php\php.exe"
    ) else (
        echo Hata: PHP bulunamadi. PATH'e ekleyin veya C:\xampp\php\php.exe yolunu kontrol edin.
        pause
        exit /b 1
    )
)

echo Admin hesabi olusturuluyor (kullanici: admin, sifre: 123)...
"%PHP_BIN%" "%~dp0backend\scripts\create_admin.php" --username=admin --password=123 --name="Admin" --update

echo.
pause
