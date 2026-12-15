"""Compare two local k7 release binaries on identical PNG frame exports."""
import argparse
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('before', type=Path)
parser.add_argument('after', type=Path)
args = parser.parse_args()
source = Path(__file__).with_name('holds.cast')
samples = {'before': [], 'after': []}
for i in range(4):  # Warm up once, then alternate which binary runs first.
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        for name in (reversed(samples) if i % 2 else samples):
            cmd = [getattr(args, name).resolve(), source, '--set', 'Framerate=50', '-o', root / name]
            start = time.perf_counter()
            subprocess.run(cmd, check=True, timeout=120)
            elapsed = time.perf_counter() - start
            if i:
                samples[name].append(elapsed)
        before, after = root / 'before', root / 'after'
        if len(list(before.iterdir())) != 500 or len(list(after.iterdir())) != 500:
            raise ValueError('expected 500 frames per export')
        for frame in before.iterdir():
            if frame.read_bytes() != (after / frame.name).read_bytes():
                raise ValueError(f'frame differs: {frame.name}')

old, new = (statistics.median(samples[key]) for key in ('before', 'after'))
print(f'Median: {old:.3f}s → {new:.3f}s ({old / new:.1f}×); 500 byte-identical PNGs')
