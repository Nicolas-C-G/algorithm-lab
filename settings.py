"""Validate startup options once, before resetting the lab."""
import argparse
import json
import re


def positive(s):
    n = int(s)
    if n <= 0:
        raise argparse.ArgumentTypeError("expected a positive value")
    return n


def size(s):
    match = re.fullmatch(r"([1-9][0-9]*)(B|KiB|MiB|GiB)", s)
    if not match:
        raise argparse.ArgumentTypeError("use B, KiB, MiB or GiB")
    return int(match[1]) * 1024 ** ["B", "KiB", "MiB", "GiB"].index(match[2])


def settings(args=None):
    p = argparse.ArgumentParser(allow_abbrev=False)
    for key, default in [("memory", "1GiB"), ("disk", "256MiB"),
                         ("stdout-limit", "1MiB"), ("stderr-limit", "1MiB")]:
        p.add_argument("--" + key, type=size, default=default, help="bytes with unit")
    p.add_argument("--max-processes", type=positive, default=64)
    p.add_argument("--max-concurrent-runs", type=positive, default=1)
    p.add_argument("--timeout", type=positive, default=180, help="seconds, maximum 180")
    p.add_argument("--internet", action="store_true", help="allow sandbox network access")
    result = p.parse_args(args)
    if result.timeout > 180:
        p.error("timeout exceeds 180 seconds")
    return vars(result)


if __name__ == "__main__":
    print(json.dumps(settings()))
