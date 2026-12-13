"""Compare end-to-end container wall time, including startup. Pull/build images first."""
import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser()
parser.add_argument('--runs', type=int, default=3)
parser.add_argument('--k7', default='k7:roadmap')
parser.add_argument('--vhs', default='ghcr.io/charmbracelet/vhs:latest')
args = parser.parse_args()
if args.runs < 1:
    parser.error('runs must be positive')

source = Path(__file__).with_name('demo.tape').read_bytes()
for name, image in [('k7', args.k7), ('vhs', args.vhs)]:
    digest = subprocess.check_output(['docker', 'image', 'inspect', '--format', '{{.Id}}', image], text=True).strip()
    samples = []
    with tempfile.TemporaryDirectory() as work:
        folder = Path(work)
        user = ['--user', f'{os.getuid()}:{os.getgid()}'] if name == 'k7' else []
        (folder / 'demo.tape').write_bytes(source)
        gif = folder / 'demo.gif'
        for i in range(args.runs + 1):
            gif.unlink(missing_ok=True)
            start = time.perf_counter()
            subprocess.run(['docker', 'run', '--rm', '--network=none', *user, '-v', f'{folder}:/work',
                            '-w', '/work', image, 'demo.tape'], check=True, timeout=120, stdout=subprocess.DEVNULL)
            elapsed = time.perf_counter() - start
            if gif.read_bytes()[:3] != b'GIF':
                raise ValueError('invalid output')
            if i:
                samples.append({'seconds': round(elapsed, 3), 'bytes': gif.stat().st_size})
    print(json.dumps({'renderer': name, 'image': digest, 'samples': samples,
                      'median_seconds': statistics.median(s['seconds'] for s in samples)}), flush=True)
