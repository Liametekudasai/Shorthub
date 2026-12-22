@echo off
cd /d "%~dp0"
where cargo >nul 2>&1 || (echo Rust/Cargo manquant & pause & exit /b 1)
where npm >nul 2>&1 || (echo Node.js/npm manquant & pause & exit /b 1)
call npm install || (pause & exit /b 1)
call npm run tauri build -- --no-bundle
if errorlevel 1 (echo Echec de compilation & pause & exit /b 1)
echo EXE dans src-tauri\target\release
pause
