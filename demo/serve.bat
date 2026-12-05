@echo off
setlocal
cd /d "%~dp0"
echo Serving %CD% at http://localhost:8000/
start "" cmd /c "timeout /t 1 >nul & start http://localhost:8000/"
python -m http.server 8000
