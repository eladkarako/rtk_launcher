::@echo off
setlocal
chcp 65001 1>nul 2>nul
set "LANG=en_US.UTF-8"
set "LANGUAGE=en_US"
set "LC_CTYPE=en_US.UTF-8"
set "LC_NUMERIC=en_US.UTF-8"
set "LC_TIME=en_US.UTF-8"
set "LC_COLLATE=en_US.UTF-8"
set "LC_MONETARY=en_US.UTF-8"
set "LC_MESSAGES=en_US.UTF-8"
set "LC_PAPER=en_US.UTF-8"
set "LC_NAME=en_US.UTF-8"
set "LC_ADDRESS=en_US.UTF-8"
set "LC_TELEPHONE=en_US.UTF-8"
set "LC_MEASUREMENT=en_US.UTF-8"
set "LC_IDENTIFICATION=en_US.UTF-8"
set "LC_ALL=en_US.UTF-8"
set "TZ=UTC"

set "NO_COLOR=1"

pushd "%~sdp0"
set "LOG_FILE=%CD%\_03_test.log"
pushd "%CD%\..\.."

::-----------------------------------------------------
:RUN_AND_LOG
  setlocal
  1>>"%LOG_FILE%" 2>&1  echo.
  1>>"%LOG_FILE%" 2>&1  echo.
  1>>"%LOG_FILE%" 2>&1  echo.%1
  1>>"%LOG_FILE%" 2>&1  echo.
  call %1  2>&1  |  "tee.exe" --append "%LOG_FILE%"
  endlocal
  goto :eof
::-----------------------------------------------------

::-----------------------------------------------------------------------------------------
set "TIMESTAMP="
for /F "usebackq delims=" %%E IN (`call "powershell.exe" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Restricted -Mta -InputFormat Text -OutputFormat Text -WorkingDirectory "%CD%" -Command "Get-Date -Format 'yyyyMMddHHmmss'" 2^>nul`) do ( 
  set "TIMESTAMP=%%E"
  goto EXIT_LOOP_TIMESTAMP
) 
:EXIT_LOOP_TIMESTAMP
::-----------------------------------------------------------------------------------------

call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvarsall.bat" amd64

 1>"%LOG_FILE%" 2>nul (
echo.%TIMESTAMP%
echo.
echo.
echo.
)

title pre-build - clippy
1>>"%LOG_FILE%" 2>nul   echo.cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets -- -D warnings  2>&1  |  "tee.exe" --append "%LOG_FILE%"
set "EXIT_CODE=%ErrorLevel%"
echo.[INFO] EXIT_CODE: %EXIT_CODE%  2>&1  |  "tee.exe" --append "%LOG_FILE%"

1>>"%LOG_FILE%" 2>nul (
echo.
echo.
echo.
)

title pre-build check
1>>"%LOG_FILE%" 2>nul   echo.cargo check --workspace --all-targets
cargo check --workspace --all-targets  2>&1  |  "tee.exe" --append "%LOG_FILE%"
set "EXIT_CODE=%ErrorLevel%"
echo.[INFO] EXIT_CODE: %EXIT_CODE%  2>&1  |  "tee.exe" --append "%LOG_FILE%"

1>>"%LOG_FILE%" 2>nul (
echo.
echo.
echo.
)

title tests [Windows]
1>>"%LOG_FILE%" 2>nul   echo.cargo test --jobs 16 --future-incompat-report --message-format human --verbose --color never --timings --target x86_64-pc-windows-msvc
cargo test --jobs 16 --future-incompat-report --message-format human --verbose --color never --timings --target x86_64-pc-windows-msvc  2>&1  |  "tee.exe" --append "%LOG_FILE%"
set "EXIT_CODE=%ErrorLevel%"
echo.[INFO] EXIT_CODE: %EXIT_CODE%  2>&1  |  "tee.exe" --append "%LOG_FILE%"

if ["%EXIT_CODE%"] neq ["0"] ( goto ERROR_TEST )

title linux tests [WSL]
set "ARGS="
set "ARGS=%ARGS% set +o pipefail ;"
set "ARGS=%ARGS% set +o errexit ;"
set "ARGS=%ARGS% set -o xtrace ;"
set "ARGS=%ARGS% sleep 10 ;"
set "ARGS=%ARGS% export NO_COLOR=1 ;"
set "ARGS=%ARGS% source ~/.profile ;"
set "ARGS=%ARGS% source ~/.bashrc ;"
set "ARGS=%ARGS% cargo test --jobs 16 --future-incompat-report --message-format human --verbose --color never --timings --target x86_64-unknown-linux-gnu ;"
call wsl bash -lc "%ARGS%"  2>&1  |  "tee.exe" --append "%LOG_FILE%"
set "EXIT_CODE=%ErrorLevel%"
if ["%EXIT_CODE%"] neq ["0"] ( goto ERROR_TEST )





::  ███████████    ██████████     █████████     ███████████     █████████ 
:: ░█░░░███░░░█   ░░███░░░░░█    ███░░░░░███   ░█░░░███░░░█    ███░░░░░███
:: ░   ░███  ░     ░███  █ ░    ░███    ░░░    ░   ░███  ░    ░███    ░░░ 
::     ░███        ░██████      ░░█████████        ░███       ░░█████████ 
::     ░███        ░███░░█       ░░░░░░░░███       ░███        ░░░░░░░░███
::     ░███        ░███ ░   █    ███    ░███       ░███        ███    ░███
::     █████       ██████████   ░░█████████        █████      ░░█████████ 
::    ░░░░░       ░░░░░░░░░░     ░░░░░░░░░        ░░░░░        ░░░░░░░░░  





echo [INFO] success.


goto END


:ERROR_TEST
  echo [INFO] test failed.            1>&2
  goto END


:END
  echo [INFO] EXIT_CODE: %EXIT_CODE%  1>&2
  pause
  endlocal
  exit /b %EXIT_CODE%
