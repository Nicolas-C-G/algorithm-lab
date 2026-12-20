"""Sample the VM and one isolated workload cgroup using monotonic windows."""
import os
from pathlib import Path
from time import monotonic

MIB = 1024**2


def counters(path):
    return {key: int(value) for key, value in
            (line.split() for line in path.read_text().splitlines())}


def sample(device, group=None):
    cpu = list(map(int, Path("/proc/stat").read_text().splitlines()[0].split()[1:9]))
    mem = {line.split()[0]: int(line.split()[1])
           for line in Path("/proc/meminfo").read_text().splitlines()}
    return dict(t=monotonic(), ticks=sum(cpu), idle=cpu[3] + cpu[4],
                ram=(mem["MemTotal:"] - mem["MemAvailable:"]) / 1024,
                busy=int((device / "stat").read_text().split()[9]) if device else None,
                tree=counters(group / "cpu.stat") if group else None,
                charged=int((group / "memory.current").read_text()) / MIB if group else None)


def unavailable(reason):
    return {"unavailable": reason}


def summarize(points, device, group=None):
    first, last = points[0], points[-1]
    elapsed = last["t"] - first["t"]
    intervals = list(zip(points, points[1:]))
    short = unavailable("no measurable counter interval")

    def utilization(a, b):
        ticks = b["ticks"] - a["ticks"]
        if ticks:
            return 100 * (1 - (b["idle"] - a["idle"]) / ticks)

    def rates(fn):
        values = [v for a, b in intervals if (v := fn(a, b)) is not None]
        avg = fn(first, last)
        return dict(mean_percent=short if avg is None else avg,
                    peak_percent=max(values, default=short))

    def memory(field):
        area = sum((b["t"] - a["t"]) * (a[field] + b[field]) / 2 for a, b in intervals)
        return dict(mean_mib=area / elapsed if elapsed else short,
                    peak_mib=max(p[field] for p in points))

    cpu = {"logical_cores": os.cpu_count(), "sandbox": rates(utilization)}
    ram = {"sandbox": memory("ram")}
    disk = {"sandbox": unavailable("sandbox writable layer has no uniquely identified block device")}
    if device:
        disk["device"] = device.resolve().name
        disk["sandbox"] = rates(lambda a, b: (b["busy"] - a["busy"]) /
                                (10 * (b["t"] - a["t"])) if b["t"] > a["t"] else None)
    if group:
        tree = rates(lambda a, b: (b["tree"]["usage_usec"] - a["tree"]["usage_usec"]) /
                     (10000 * (b["t"] - a["t"])) if b["t"] > a["t"] else None)
        for label, key in [("user", "user"), ("system", "system"), ("total", "usage")]:
            tree[label + "_seconds"] = last["tree"][key + "_usec"] / 1e6
        cpu["tree"] = tree
        ram["tree"] = memory("charged")
        ram["tree"]["peak_mib"] = int((group / "memory.peak").read_text()) / MIB
        # io.stat includes reaped children. Never add /proc/PID/io to these totals.
        rows = [dict(item.split("=") for item in line.split()[1:])
                for line in (group / "io.stat").read_text().splitlines()]
        disk["tree"] = {}
        for label, key in [("read", "rbytes"), ("write", "wbytes")]:
            counts = [int(row[key]) for row in rows if key in row]
            missing = unavailable("no attributed block counter, cached or memory-backed I/O possible")
            disk["tree"][label + "_bytes"] = sum(counts) if counts else missing
            disk["tree"][label + "_bytes_per_second"] = (
                sum(counts) / elapsed if counts and elapsed else missing)
    return dict(window_seconds=elapsed, samples=len(points), cpu=cpu, ram=ram, disk=disk)
