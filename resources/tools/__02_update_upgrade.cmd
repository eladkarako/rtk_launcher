::@echo off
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

pushd "%~sdp0..\.."

title Windows [rust]
rustup update
rustup target add   x86_64-pc-windows-msvc   i686-pc-windows-msvc  aarch64-pc-windows-msvc

title Windows [cargo]
cargo update
cargo install cargo-edit
cargo upgrade --incompatible allow
cargo update



::------------------------------------------- on Linux (WSL). set +o pipefail not fail on pipe. set +o errexit no exit on error.
set "ARGS="
::------------------ continue (do not exit) even if pipeline command fails.
set "ARGS=%ARGS% set +o pipefail ;"
::------------------ continue (do not exit) even if there is an error (exit code != 0).
set "ARGS=%ARGS% set +o errexit ;"
::------------------ print each command before executing (debug mode).
set "ARGS=%ARGS% set -o xtrace ;"
::------------------ allow WSL to load.
set "ARGS=%ARGS% sleep 10 ;"
::------------------ apply profile/user custom stuff and path (`bash -lc` does that already. if missing rustup won't be found in PATH)
set "ARGS=%ARGS% source ~/.profile ;"
set "ARGS=%ARGS% source ~/.bashrc ;"
::------------------ update toolchains and components (WSL - Linux)
set "ARGS=%ARGS% rustup update ;"
::------------------ Android NDK 30.0.16248370 SDK v21
set "ARGS=%ARGS% rustup target add   aarch64-linux-android   i686-linux-android  x86_64-linux-android  armv7-linux-androideabi ;"
::------------------ Linux (gnu)
set "ARGS=%ARGS% rustup target add  aarch64-unknown-linux-gnu  i686-unknown-linux-gnu  x86_64-unknown-linux-gnu  armv7-unknown-linux-gnueabi  armv7-unknown-linux-gnueabihf ;"
::------------------ Linux (musl)
set "ARGS=%ARGS% rustup target add  aarch64-unknown-linux-musl  i686-unknown-linux-musl  x86_64-unknown-linux-musl  armv7-unknown-linux-musleabi  armv7-unknown-linux-musleabihf ;"

title Linux WSL [rust - no cargo - already updated previous]
call wsl bash -lc "%ARGS%"

