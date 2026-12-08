@echo off
setlocal

net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Administrator privileges are required to unregister the Windows TSF Input Method.
    echo Please right-click this file and select "Run as administrator".
    pause
    exit /b 1
)

set "SCRIPT_DIR=%~dp0"
set "DLL64="
set "DLL32="

if exist "%SCRIPT_DIR%..\ar_odia_tsf.dll" set "DLL64=%SCRIPT_DIR%..\ar_odia_tsf.dll"
if not defined DLL64 if exist "%SCRIPT_DIR%..\bin\ar_odia_tsf.dll" set "DLL64=%SCRIPT_DIR%..\bin\ar_odia_tsf.dll"
if not defined DLL64 if exist "%SCRIPT_DIR%ar_odia_tsf.dll" set "DLL64=%SCRIPT_DIR%ar_odia_tsf.dll"

if exist "%SCRIPT_DIR%..\ar_odia_tsf32.dll" set "DLL32=%SCRIPT_DIR%..\ar_odia_tsf32.dll"
if not defined DLL32 if exist "%SCRIPT_DIR%..\bin\ar_odia_tsf32.dll" set "DLL32=%SCRIPT_DIR%..\bin\ar_odia_tsf32.dll"
if not defined DLL32 if exist "%SCRIPT_DIR%ar_odia_tsf32.dll" set "DLL32=%SCRIPT_DIR%ar_odia_tsf32.dll"

if defined DLL64 (
    echo Unregistering 64-bit AR Odia Input Tool TSF COM Server...
    "%SystemRoot%\System32\regsvr32.exe" /u /s "%DLL64%"
)

if defined DLL32 (
    if exist "%SystemRoot%\SysWOW64\regsvr32.exe" (
        echo Unregistering 32-bit AR Odia Input Tool TSF COM Server...
        "%SystemRoot%\SysWOW64\regsvr32.exe" /u /s "%DLL32%"
    )
)

echo [OK] AR Odia Input Tool TSF Input Method unregistered.
pause
endlocal
