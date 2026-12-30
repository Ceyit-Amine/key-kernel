"""Use QEMU's private monitor pipe to inject scan codes. No disk or network."""
from pathlib import Path
import subprocess
import sys
import time
import tempfile


def boot(letters):
    with tempfile.TemporaryDirectory() as folder:
        log = Path(folder) / "console"
        cmd = ["qemu-system-i386", "-accel", "tcg", "-m", "32M", "-nic", "none",
               "-kernel", "/kernel.elf", "-display", "none", "-serial", "none",
               "-no-reboot", "-monitor", "stdio", "-debugcon", "file:" + str(log)]
        process = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL)

        def wait_for(text):
            for _ in range(200):
                if log.exists() and text in log.read_bytes():
                    return
                if process.poll() is not None:
                    break
                time.sleep(.05)
            raise RuntimeError(f"missing console output {text!r}")

        try:
            expected = b"RUST READY > "
            wait_for(expected)
            for letter in letters:
                if letter not in "abcdefghijklmnopqrstuvwxyz":
                    raise ValueError("use lowercase ASCII letters")
                process.stdin.write(f"sendkey {letter} 50\n".encode())
                process.stdin.flush()
                expected += letter.encode()
                wait_for(expected)
                time.sleep(.08)
            print(log.read_text())
        finally:
            process.terminate()
            try:
                process.wait(timeout=3)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


if __name__ == "__main__":
    boot(sys.argv[1] if len(sys.argv) > 1 else "hello")
