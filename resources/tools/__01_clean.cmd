::@echo off
pushd "%~sdp0..\.."
cargo clean

timeout /t 10
exit /b 0
