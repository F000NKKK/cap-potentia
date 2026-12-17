"""Check the portable workspace dependency graph."""
import json
import subprocess

def main():
    data = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"], text=True
    ))
    expected = {"cap-potentia-core": set(), "cap-potentia": {"cap-potentia-core"}}
    actual = {p["name"]: {d["name"] for d in p["dependencies"]} for p in data["packages"]}
    if actual != expected:
        raise SystemExit(f"Unexpected crate graph: {actual}")
    print("Architecture OK")

if __name__ == "__main__":
    main()
