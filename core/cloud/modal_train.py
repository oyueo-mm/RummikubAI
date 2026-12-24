"""Self-play training on Modal: the same `train` program as train.yml, with more cores.
Run from the repository root: modal run core/cloud/modal_train.py --config core/experiments/modal.json --out OUT

Trained weights land in OUT/<variant name>/value.bin. Variants run at the same time, one container each.
Nothing starts when the worst case (every container running until its timeout) costs more than `max_usd`.
"""
import json
import pathlib

import modal

CORE_SECOND, GIB_SECOND = 0.0000131, 0.00000222  # USD, list price of December 2026
MEMORY_GIB = 8
SPARE_MINUTES = 6  # building, and the iteration that is running when the time is up

app = modal.App("rummikub-train")
saved = modal.Volume.from_name("rummikub-train", create_if_missing=True)
image = (
    modal.Image.debian_slim()
    .apt_install("curl", "build-essential")
    .run_commands("curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal")
    .add_local_dir("core", "/repo/core", ignore=["target", "cloud"])
)


@app.function(image=image, memory=MEMORY_GIB * 1024, volumes={"/saved": saved})
def train(run: str, v: dict, minutes: float, threads: int) -> bytes:
    import os
    import shutil
    import subprocess
    import time

    env = os.environ | {
        "T": str(threads), "LAMBDA": str(v["lambda"]), "LR": str(v["lr"]), "OPP": v.get("opp") or "-",
        "MIX": str(v.get("mix", 0)), "TEACH": str(v.get("teach", 0)), "REPLAY": str(v.get("replay", 6)),
        "SAFE": str(v.get("safe", 0)),
        "RUSTFLAGS": "-C target-cpu=native", "CARGO_TARGET_DIR": "/tmp/target",
    }
    subprocess.run("/root/.cargo/bin/cargo build --release --bin train", shell=True, check=True, cwd="/repo/core", env=env)

    # Modal may move a container to another machine and start the call again: go on from the saved weights.
    folder = pathlib.Path("/saved", run, v["name"])
    folder.mkdir(parents=True, exist_ok=True)
    kept, clock = folder / "value.bin", folder / "minutes"
    done = float(clock.read_text()) if clock.exists() and kept.exists() else 0.0
    init = str(kept) if done else v.get("init") or "-"
    # A restart must not replay the same games.
    seed = v["seed"] + int(done * 1_000_000)
    if done:
        print(f"{v['name']}: restarted after {done:.1f} minutes", flush=True)
    if minutes - done < 0.5:
        return kept.read_bytes()

    out = pathlib.Path("/tmp/value.bin")
    start = time.time()
    p = subprocess.Popen(["/tmp/target/release/train", str(out), str(minutes - done), str(v["games"]), init, str(seed)], cwd="/repo", env=env)
    while True:
        try:
            code = p.wait(timeout=120)
        except subprocess.TimeoutExpired:
            code = None
        if out.exists() and code in (None, 0):
            shutil.copy(out, kept)
            clock.write_text(str(done + (time.time() - start) / 60))
            saved.commit()
        if code is not None:
            if code:
                raise RuntimeError(f"train ended with {code}")
            return out.read_bytes()


@app.local_entrypoint()
def main(config: str, out: str):
    import uuid

    c = json.loads(pathlib.Path(config).read_text())
    cores, minutes, variants = c["cores"], c["minutes"], c["variants"]
    timeout = int((minutes + SPARE_MINUTES) * 60)
    worst = len(variants) * timeout * (cores * CORE_SECOND + MEMORY_GIB * GIB_SECOND)
    print(f"{len(variants)} variants, {cores} cores, {minutes} minutes: at most {worst:.2f} USD, limit {c['max_usd']:.2f}")
    if worst > c["max_usd"]:
        raise SystemExit("too expensive, nothing was started")
    f = train.with_options(cpu=(cores, cores), timeout=timeout)
    run = uuid.uuid4().hex[:12]
    print(f"run {run}")
    calls = [(v["name"], f.spawn(run, {"games": c["games"]} | v, minutes, cores)) for v in variants]
    failed = []
    for name, call in calls:
        try:
            weights = call.get()
        except Exception as e:  # keep the weights of the other variants
            failed.append(name)
            print(f"{name}: {e!r}")
            continue
        folder = pathlib.Path(out, f"value-{name}")
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "value.bin").write_bytes(weights)
        print(f"{name}: {len(weights)} bytes")
    if failed:
        raise SystemExit(f"failed: {failed}")  # what was saved stays in the volume under `run`
    if calls:
        saved.remove_file(run, recursive=True)  # storage is billed even after a spend limit is reached
