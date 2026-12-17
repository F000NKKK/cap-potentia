"""Summarize raw comparison output without third-party dependencies."""

import argparse
import math
import re
import statistics
from pathlib import Path


def summarize(path: Path) -> None:
    samples = {}
    round_number = 0
    for line in path.read_text(encoding="utf-8").splitlines():
        if match := re.fullmatch(r"round (\d+)", line):
            round_number = int(match[1])
        elif match := re.fullmatch(r"(potentia|bitflags) (.+): ([\d.]+) ns/op", line):
            library, scenario, raw = match.groups()
            value = float(raw)
            if not 1 <= round_number <= 6 or not math.isfinite(value) or value <= 0:
                raise ValueError(f"invalid sample: {line}")
            key = (scenario, library, round_number)
            if key in samples:
                raise ValueError(f"duplicate sample: {key}")
            samples[key] = value

    scenarios = sorted({key[0] for key in samples})
    if len(scenarios) != 9 or len(samples) != 108:
        raise ValueError("expected nine scenarios and 108 samples")
    print("scenario | potentia ns | bitflags ns | paired median ratio")
    for scenario in scenarios:
        native = [samples[scenario, "potentia", r] for r in range(1, 7)]
        baseline = [samples[scenario, "bitflags", r] for r in range(1, 7)]
        ratio = statistics.median(a / b for a, b in zip(native, baseline))
        print(f"{scenario} | {statistics.median(native):.3f} | "
              f"{statistics.median(baseline):.3f} | {ratio:.3f}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path)
    summarize(parser.parse_args().results)
