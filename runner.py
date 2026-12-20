"""One supervisor per run, in a private mount namespace."""
import datetime
import json
import os
from pathlib import Path
import selectors
import socket
import subprocess as sp
import sys
import tempfile
import time

from metrics import sample, summarize, unavailable

ROOT = Path("/sys/fs/cgroup/algorithm-lab")
JDK = "/usr/lib/jvm/java-21-openjdk-amd64/bin/"


def event(report, name):
    report["events"].append([datetime.datetime.now(datetime.UTC).isoformat(), name])


def reset():
    ROOT.mkdir(exist_ok=True)
    (ROOT / "cgroup.kill").write_text("1")
    for _ in range(100):
        if "populated 0" in (ROOT / "cgroup.events").read_text():
            break
        time.sleep(.01)
    for child in ROOT.iterdir():
        if child.is_dir():
            child.rmdir()
    (ROOT / "cgroup.subtree_control").write_text("+memory +pids +cpu +io")


def sandbox_device():
    # Attribute one synced write to the sandbox writable layer. Ignore read-only layers.
    group = ROOT / "probe"
    group.mkdir()
    try:
        with tempfile.TemporaryDirectory(dir="/tmp") as tmp:
            sp.run(["sh", "-ec", 'echo $$ > "$1/cgroup.procs"; exec dd if=/dev/zero of="$2/probe" bs=1M count=1 conv=fsync status=none',
                    "probe", group, tmp], check=True)
        candidates = []
        for line in (group / "io.stat").read_text().splitlines():
            parts = line.split()
            fields = dict(item.split("=") for item in parts[1:])
            if int(fields.get("wbytes", 0)) >= 1024**2:
                candidates.append(parts[0])
        if len(candidates) == 1:
            return candidates[0]
    except (OSError, sp.SubprocessError):
        pass
    finally:
        group.rmdir()
    return ""


def commands(name):
    stem, ext = name.rsplit(".", 1)
    return {
        "c": (["gcc", "-O2", name, "-o", "program"], ["./program"]),
        "rs": (["/rust/bin/rustc", "--edition=2024", "-C", "linker=/usr/bin/gcc", "-O", name, "-o", "program"], ["./program"]),
        "java": ([JDK + "javac", "-proc:none", name], [JDK + "java", "-cp", ".", stem]),
        "py": (None, ["python3", "-I", name]),
    }[ext]


def confined(work, cfg, rust):
    args = ["bwrap", "--unshare-all", "--die-with-parent", "--new-session",
            "--unshare-user", "--disable-userns", "--uid", "65534", "--gid", "65534", "--cap-drop", "ALL",
            "--clearenv", "--setenv", "PATH", "/usr/bin", "--setenv", "HOME", "/work",
            "--setenv", "LANG", "C.UTF-8", "--ro-bind", "/usr", "/usr",
            "--ro-bind", "/etc/java-21-openjdk", "/etc/java-21-openjdk",
            "--ro-bind", rust, "/rust", "--symlink", "usr/lib", "/lib",
            "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/bin", "/bin",
            "--proc", "/proc", "--dev", "/dev", "--bind", str(work), "/work",
            "--symlink", "work", "/tmp", "--chdir", "/work", "--remount-ro", "/"]
    if cfg["internet"]:
        args += ["--share-net", "--ro-bind", "/etc/resolv.conf", "/etc/resolv.conf"]
    return args


# Bubblewrap's outer monitor does not inherit the namespace reaper's I/O.
# A private socket on fd 0 carries a single record from the direct parent.
ACCOUNT = """
import os, sys
def counters():
    with open('/proc/self/io') as f:
        return [int(line.split()[1]) for line in f]
before = counters()
pid = os.fork()
if not pid:
    os.dup2(os.open('/dev/null', os.O_RDONLY), 0)
    os.execvp(sys.argv[1], sys.argv[1:])
_, status = os.waitpid(pid, 0)
after = counters()
os.write(0, (' '.join(str(after[i]-before[i]) for i in (0,1,4,5))).encode())
code = os.waitstatus_to_exitcode(status)
os._exit(code if code >= 0 else 128-code)
"""


def stage(report, phase, argv, cfg, deadline, device):
    group = ROOT / (report["report_id"] + "-" + phase)
    group.mkdir()
    result = report[phase] = dict(exit_status=None, stdout="", stderr="")
    streams = {"stdout": bytearray(), "stderr": bytearray()}
    proc = None
    accounted = None
    reader, writer = socket.socketpair()
    try:
        for key, value in [("memory.max", cfg["memory"]), ("memory.swap.max", 0),
                           ("pids.max", cfg["max_processes"]), ("memory.oom.group", 1)]:
            (group / key).write_text(str(value))
        if time.monotonic() >= deadline:
            raise TimeoutError
        points = [sample(device, group)]
        event(report, phase + " start")
        start = time.monotonic()
        # Join before exec so even short-lived children are charged to this stage.
        proc = sp.Popen(["sh", "-ec", 'echo $$ > "$1/cgroup.procs"; shift; exec "$@"',
                         "launch", str(group), *argv], stdin=writer,
                        stdout=sp.PIPE, stderr=sp.PIPE, env={"PATH": "/usr/bin:/bin"})
        writer.close()
        with selectors.DefaultSelector() as selector:
            for key in streams:
                selector.register(getattr(proc, key), selectors.EVENT_READ, key)
            while selector.get_map() or proc.poll() is None:
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise TimeoutError
                for key, _ in selector.select(min(0.025, remaining)):
                    data = os.read(key.fd, 65536)
                    if not data:
                        selector.unregister(key.fileobj)
                        continue
                    buf = streams[key.data]
                    room = cfg[key.data + "_limit"] - len(buf)
                    buf.extend(data[:room])
                    if len(data) > room:
                        report["status"] = "output_limit"
                        event(report, key.data + " limit")
                        return False
                if time.monotonic() - points[-1]["t"] >= .025:
                    points.append(sample(device, group))
        try:
            reader.setblocking(False)
            values = list(map(int, reader.recv(256).split()))
            accounted = dict(zip(("rchar", "wchar", "read_bytes", "write_bytes"), values, strict=True))
        except (OSError, ValueError):
            pass
        result["exit_status"] = proc.wait()
        return proc.returncode == 0
    finally:
        reader.close()
        writer.close()
        try:
            if proc:
                result["elapsed_seconds"] = time.monotonic() - start
                (group / "cgroup.kill").write_text("1")
                proc.wait(timeout=1)
                event(report, phase + " stop")
                for key, buf in streams.items():
                    result[key] = buf.decode(errors="replace")
                    getattr(proc, key).close()
                points.append(sample(device, group))
                result["metrics"] = summarize(points, device, group)
                result["metrics"]["disk"]["waited_tree_io"] = (
                    dict(logical_read_bytes=accounted["rchar"], logical_write_bytes=accounted["wchar"],
                         storage_read_bytes=accounted["read_bytes"], storage_write_bytes=accounted["write_bytes"])
                    if accounted else unavailable("incomplete process accounting"))
        finally:
            group.rmdir()


def run(job, work):
    cfg = job["settings"]
    deadline = job["deadline"]
    report = dict(report_id=job["report_id"], status="failed", events=[],
                  execution=unavailable("execution did not start"))
    event(report, "preparation")
    try:
        sp.run(["mount", "-t", "tmpfs", "-o", f'size={cfg["disk"]},nosuid,nodev,mode=1777',
                "tmpfs", work], check=True)
        name = job["filename"]
        (work / name).write_text(job["source"])
        (work / "input").mkdir()
        (work / "input" / job["input_filename"]).write_text(job["input_data"])
        base = confined(work, cfg, job["rust"]) + ["python3", "-I", "-S", "-c", ACCOUNT]
        build, execute = commands(name)
        device_id = Path("/run/algorithm-lab/device").read_text().strip()
        device = Path("/sys/dev/block") / device_id
        if not device_id or not (device / "stat").exists():
            device = None
        if build and not stage(report, "build", base + build, cfg, deadline, device):
            if report["status"] == "failed":
                report["status"] = "build_failed"
            return report
        before = sample(device)
        time.sleep(.05)
        report["baseline"] = summarize([before, sample(device)], device)
        if stage(report, "execution", base + execute + ["/work/input/" + job["input_filename"]],
                 cfg, deadline, device):
            report["status"] = "completed"
        report["after_mib"] = sample(device)["ram"]
    except TimeoutError:
        report["status"] = "timeout"
        event(report, "timeout")
    except Exception as error:
        report["error"] = str(error)
    finally:
        event(report, "cleanup")
    return report


if __name__ == "__main__":
    if sys.argv[1:] == ["reset"]:
        reset()
        import shutil
        tmp = Path("/run/algorithm-work")
        if tmp.exists():
            shutil.rmtree(tmp)
        tmp.mkdir()
        tmp.chmod(0o711)
        (ROOT / "supervisors").mkdir()
        Path("/run/algorithm-lab/device").write_text(sandbox_device())
    else:
        (ROOT / "supervisors/cgroup.procs").write_text(str(os.getpid()))
        with tempfile.TemporaryDirectory(dir="/run/algorithm-work") as temp:
            work = Path(temp)
            report = run(json.load(sys.stdin), work)
            if work.is_mount():
                sp.run(["umount", work], check=True)
            print(json.dumps(report))
