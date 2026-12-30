# ![](resources/logos/app.png) `rtk_launcher`

<img src="resources/logos/screenshot.png" />

1. download `rtk` and `rtk-proxy` from https://github.com/rtk-ai/rtk/releases
2. unpack and copy the `rtk` and `rtk-proxy` binaries to a new folder somewhere.
3. under that folder, create a new folder named `rtk_launchers`.
4. download `rtk_launcher` from this repository.
5. you need to copy and rename `rtk_launcher` about 80 times supporting all the binaries `rtk` has support to, to make it easy for you just run this command: `for %I in (ast-grep aws bun bunx cargo cat cc-economics ctest curl deno diff docker dotnet ecs find gh git glab go golangci-lint gradlew grep gt head helm jest kubectl lint llm-proxy ls make mvn mvnd mypy next ng nix npm npx oc paratest pest php phpstan phpt phpunit pint pip playwright pnpm prisma psql pytest rake read rg rspec rubocop ruff sbt sqlfluff tail terraform tree tsc uv vitest wc wget) do ( copy /Y "rtk_launcher.exe" "%I.exe" )`

or add this to a batch file:

```cmd
for %%I in (ast-grep aws bun bunx cargo cat cc-economics ctest curl deno diff docker dotnet ecs find gh git glab go golangci-lint gradlew grep gt head helm jest kubectl lint llm-proxy ls make mvn mvnd mypy next ng nix npm npx oc paratest pest php phpstan phpt phpunit pint pip playwright pnpm prisma psql pytest rake read rg rspec rubocop ruff sbt sqlfluff tail terraform tree tsc uv vitest wc wget) do ( copy /Y "rtk_launcher.exe" "%%I.exe" )
```

<details><summary>full list</summary>

- `ast-grep` - Structural code search and rewriting tool
- `aws` - AWS command-line interface
- `bun` - JavaScript runtime and toolkit
- `bunx` - Bun package runner
- `cargo` - Rust package manager and build tool
- `cat` - Display file contents
- `cc-economics` - Claude Code spending and savings analysis
- `ctest` - CMake test runner
- `curl` - Data transfer tool for URLs
- `deno` - JavaScript and TypeScript runtime
- `diff` - Compare files
- `docker` - Container platform CLI
- `dotnet` - .NET CLI
- `ecs` - EasyCodingStandard PHP code fixer
- `find` - Search for files and directories
- `gh` - GitHub CLI
- `git` - Version control system
- `glab` - GitLab CLI
- `go` - Go programming language tool
- `golangci-lint` - Go linters runner
- `gradlew` - Gradle build tool wrapper
- `grep` - Search text using patterns
- `gt` - Graphite stacked pull request CLI
- `head` - Display the beginning of a file
- `helm` - Kubernetes package manager
- `jest` - JavaScript testing framework
- `kubectl` - Kubernetes CLI
- `lint` - ESLint code checker
- `llm-proxy` - Transparent LLM proxy
- `ls` - List directory contents
- `make` - Build automation tool
- `mvn` - Apache Maven build tool
- `mvnd` - Maven Daemon
- `mypy` - Python static type checker
- `next` - Next.js framework CLI
- `ng` - Angular CLI
- `nix` - Package manager and build system
- `npm` - Node.js package manager
- `npx` - npm package runner
- `oc` - OpenShift CLI
- `paratest` - Parallel test runner for PHPUnit
- `pest` - PHP testing framework
- `php` - PHP interpreter
- `phpstan` - PHP static analysis tool
- `phpt` - PHP test runner
- `phpunit` - PHP testing framework
- `pint` - Laravel code style fixer
- `pip` - Python package installer
- `playwright` - Browser automation and end-to-end testing
- `pnpm` - Fast, disk-efficient JavaScript package manager
- `prisma` - Database toolkit and ORM
- `psql` - PostgreSQL interactive terminal
- `pytest` - Python testing framework
- `rake` - Ruby build tool
- `read` - Read files with intelligent filtering
- `rg` - Ripgrep, a fast text search tool
- `rspec` - Ruby testing framework
- `rubocop` - Ruby linter and formatter
- `ruff` - Python linter and formatter
- `sbt` - Scala build tool
- `sqlfluff` - SQL linter and formatter
- `tail` - Display the end of a file
- `terraform` - Infrastructure-as-code tool
- `tree` - Directory tree with token-optimized output
- `tsc` - TypeScript compiler
- `uv` - Python package and project manager
- `vitest` - Vite-native testing framework
- `wc` - Count lines, words, and bytes
- `wget` - File download utility

list taken from https://www.rtk-ai.app/docs/resources/what-rtk-covers/  
and from `rtk --help` which includes a bit more.

</details>

6. add both folders to the system `PATH` in your batch file.

in Windows cmd, this can be done with something like that:  

```cmd
@echo off
setlocal
pushd "%~dp0"
set "PATH=%CD%;%CD%\rtk_launchers;%PATH%"

::here you launch anything that used to use rtk implicitly,  
::opencode for example. 
endlocal
```

<hr/>

#### what the launcher does:
removes from the `PATH` its own folder  
launches `rtk` with the same "environment" as it got,  
meaning same starting folder, the filtered `PATH` (rtk should be able to identify the system's real binaries in that name),  
and as the first argument it uses its own name (that's why you need to rename the launcher) then all of its original arguments,  
it stays waiting for rtk to finish, while consuming all the pipes and passing them along as is (live),  
when rtk finishes it pass-alone the exit-code as its own, and quits.
the result should be something that won't create any loops (hopefully),  
and fully portable (hopefully).

one important thing to remember is that,  
the initial trigger is tool calling,  
not something that dictates to an A.I. agent where the tools are placed,  
it lets the system `PATH` handle things naturally.

to "make sure things go OK"  

you'll have to type "where git",  
to get the `PATH` list of places `git` was found,  
first on the list should be the launcher (in that name),  
below it would the the effective true binary that - once the launcher sanitize the `PATH` (before launching `rtk` with it as its environment) would be the effective one.

there isn't really a simple way to hook a partial command,  
such as `git status`, so I assume `rtk` does the same thing,  
and just pass-through what it can't handle.

for simplicity I ignore `RTK_INSTALL_DIR` if you need `rtk`, add it to the `PATH`.  
but it work better if `rtk` is (in a same way, identical to the launcher) transparent.

<hr/>

when you view the `rtk gain` you'll see the pass-through, don't worry about it.  
it is expected, there are far more launchers than what rtk actually supports,  
and rtk handles it well, just launching it as is.  

<img src="resources/logos/screenshot_gain.jpg" />
