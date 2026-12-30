# 25 · Key kernel

Boot a freestanding Rust kernel in an emulator. **Passed.** [Demo and acceptance output](EVIDENCE.md)

[Implementation](kernel.rs) · [Acceptance source](console.py) · [Portfolio](https://ceyit-amine.github.io/Portfolio/#portfolio)

## Architecture

~~~mermaid
flowchart LR
    N0["Multiboot"] --> N1["Rust entry"] --> N2["VGA"] --> N3["PS2 polling"]
~~~

## Installation and usage

Use Docker Desktop in Linux container mode or a local Linux Docker engine. Review the Dockerfile and dependency sources before building. Containers are disposable. No host mounts or published ports are required. Run commands from this folder. 

### Windows PowerShell and Linux / WSL

~~~powershell
# Prepare once
docker build -t ep25-25 .

# Demo
docker run --rm --network none --memory 1g --cpus 2 ep25-25

# Acceptance
docker run --rm --network none --memory 1g --cpus 2 ep25-25 rust
~~~

The demo has embedded checks and exits with an error on a mismatch. The second command sends a different word.

## Lab exercise

Follow the Multiboot entry through stack setup, VGA output and keyboard polling. Supply lowercase letters after the Docker image name and watch the debug console.

**Acceptance goal** — observe boot marker and injected keyboard input. The execution record contains the commands, terminal output and exit codes.

## What I learned

A kernel must supply its own stack and I/O. The harness waits for the boot marker and checks each emulated key through a debug port.

## Security and limitations

QEMU uses software emulation, no disk arguments and no network. No raw devices, host boot sectors or privileges. The kernel polls a subset of PS/2 scan codes and has no interrupt handlers.

## Attribution

[phil-opp/blog_os](https://github.com/phil-opp/blog_os#readme) is the learning reference. This is an independent exercise with original source and fixtures. Upstream content remains under its own terms.

## Verified Docker commands

Run in this directory using Linux containers. Runtime networking is disabled. The image tag is specific to this test run. Build it before using the homepage command.

~~~sh
docker build -t ep25-check-25:local .
docker run --rm --network none --memory 1g --cpus 2 ep25-check-25:local
docker run --rm --network none --memory 1g --cpus 2 ep25-check-25:local rust
~~~
