@echo off
rem Baut bei Bedarf und startet das Spiel.
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cargo build --release || (pause & exit /b 1)
start "" "target\release\runner-cats.exe"
