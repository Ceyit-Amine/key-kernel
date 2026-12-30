# Lab 25 execution

UTC 2026-12-30T16:37:45.304228+00:00

## Build

~~~text
$ docker build --progress=plain -t ep25-check-25:local .
Build finished. See image ID below.
Exit 0
~~~

## Image

~~~text
$ docker image inspect ep25-check-25:local --format {{.Id}}
sha256:b82b674da1776d5e892398cf5e7d00bd07a872f14902bbdfa1ad3d19a13f87a6
Exit 0
~~~

## Demo

~~~text
$ docker run --rm --network none --memory 1g --cpus 2 ep25-check-25:local
qemu-system-i386: terminating on signal 15 from pid 1 (python3)
RUST READY > hello
Exit 0
~~~

## Acceptance

~~~text
$ docker run --rm --network none --memory 1g --cpus 2 ep25-check-25:local rust
qemu-system-i386: terminating on signal 15 from pid 1 (python3)
RUST READY > rust
Exit 0
~~~
