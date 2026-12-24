"""Self-play speed on Modal by thread count. Run from the repository root: modal run core/cloud/modal_bench.py

Cost guard: a single container, no retries, killed after TIMEOUT seconds. At the December 2026 list price
(0.0000131 USD per core-second, 0.00000222 USD per GiB-second) that is at most about 0.35 USD.
"""
import modal

CORES, MEMORY_GIB, TIMEOUT = 64, 16, 400

app = modal.App("rummikub-bench")
image = (
    modal.Image.debian_slim()
    .apt_install("curl", "build-essential")
    .run_commands("curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal")
    .add_local_dir("core", "/core", ignore=["target", "trained", "cloud"])
)


@app.function(image=image, cpu=(CORES, CORES), memory=MEMORY_GIB * 1024, timeout=TIMEOUT, max_containers=1)
def bench() -> str:
    import os
    import subprocess
    import time

    start = time.time()

    def sh(command: str) -> str:
        return subprocess.run(command, shell=True, check=True, cwd="/core", text=True, stdout=subprocess.PIPE).stdout.strip()

    lines = [sh("lscpu | grep -E '^(Model name|CPU\\(s\\)|Thread)'")]
    # Built here, not in the image, so that `native` means the machine that runs it.
    sh('RUSTFLAGS="-C target-cpu=native" CARGO_TARGET_DIR=/tmp/target /root/.cargo/bin/cargo build --release --bin prof')
    lines.append(f"build {time.time() - start:.0f}s")
    for threads in sorted({4, 16, 32, 64, min(128, os.cpu_count() or 64)}):
        # About 25 seconds each. The digest depends on the game count, so compare it with `prof` run on as many games elsewhere.
        lines.append(f"{threads:4} threads: " + sh(f"/tmp/target/release/prof weights/value.bin {threads * 30} {threads}"))
        print(lines[-1], flush=True)
    seconds = time.time() - start
    cost = seconds * (CORES * 0.0000131 + MEMORY_GIB * 0.00000222)
    lines.append(f"total {seconds:.0f}s, about {cost:.2f} USD at list price")
    return "\n".join(lines)


@app.local_entrypoint()
def main():
    print(bench.remote())
