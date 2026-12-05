"""Compare the complete counter blocks with the stock RustCrypto Ctr32BE flavor."""
from pathlib import Path
import argparse
import subprocess

HERE = Path(__file__).resolve().parent


def run(command):
    return subprocess.check_output(command, cwd=HERE).splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kamotsu", default="kamotsu")
    args = parser.parse_args()
    reference = run(["cargo", "run", "--locked", "--offline", "--quiet"])
    if len(reference) != 195 or any(len(row.split()) != 16 for row in reference):
        raise ValueError("unexpected Rust counter block dimensions")
    if run([args.kamotsu, "run"]) != reference:
        raise ValueError("interpreted counters differ from RustCrypto")
    subprocess.run([args.kamotsu, "build"], cwd=HERE, check=True)
    if run([HERE / "target/debug/ctr_vectors"]) != reference:
        raise ValueError("native counters differ from RustCrypto")
    print("Both Makoto backends matched RustCrypto ctr 0.10.1 on 195 full blocks.")


if __name__ == "__main__":
    main()
