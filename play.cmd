@echo off
cd /d "%~dp0"
python "web\serve.py"
if errorlevel 1 pause
