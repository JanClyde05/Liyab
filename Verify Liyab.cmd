@echo off
setlocal
pushd "%~dp0" || exit /b 1
set "PYTHONUTF8=1"
where python >nul 2>&1
if errorlevel 1 goto :missing
python -c "import sys; sys.exit(sys.version_info[:2] < (3, 11))"
if errorlevel 1 goto :missing
if not "%~1"=="" goto :options
echo Liyab IDE - full offline verification
echo Includes the desktop and all firmware targets. This can take several hours.
echo No physical devices will be programmed. Open the printed report to follow progress.
python -u tools\verify.py --profile full
set "result=%errorlevel%"
pause
goto :done
:options
python -u tools\verify.py %*
set "result=%errorlevel%"
goto :done
:missing
echo Python 3.11 or later is required. No verification has run.
set "result=1"
if "%~1"=="" pause
:done
popd
exit /b %result%
