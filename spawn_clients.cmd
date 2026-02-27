@echo off
setlocal

:: --- Configuration ---
set "EXECUTABLE_PATH=D:\GodotGames\stdbbenchmark\target\debug\stdbbenchmark.exe"
set "NUMBER_OF_RUNS=50"
:: --- End Configuration ---

echo Running "%EXECUTABLE_PATH%" %NUMBER_OF_RUNS% times in separate windows...
echo.

for /l %%i in (1,1,%NUMBER_OF_RUNS%) do (
    start "Instance %%i" "%EXECUTABLE_PATH%"
)

echo.
echo All instances launched.
echo You may close this window or press any key to exit.
pause >nul
endlocal