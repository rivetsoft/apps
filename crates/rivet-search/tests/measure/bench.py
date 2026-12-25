#!/usr/bin/env python3
"""Measure rivet-search on a generated corpus. usage: bench.py PROGRAM CORPUS INDEXDIR [idle_secs]"""
import json, os, subprocess, sys, time, shutil
prog, corpus, idx = sys.argv[1:4]
idle_secs = int(sys.argv[4]) if len(sys.argv) > 4 else 120
shutil.rmtree(idx, ignore_errors=True)
env = dict(os.environ)
p = subprocess.Popen([prog, "index", "--root", corpus, "--dir", idx, "--max-mb", "256"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
tck = os.sysconf("SC_CLK_TCK")
def cpu():
    f = open(f"/proc/{p.pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) / tck
def status():
    try: return json.load(open(os.path.join(idx, "status")))
    except Exception: return {}
def ask(n, q):
    t = time.time(); p.stdin.write(f"q {n} {q}\n"); p.stdin.flush()
    a = json.loads(p.stdout.readline()); return a, (time.time() - t) * 1000
t0 = time.time()
while True:
    s = status()
    if s.get("state") == "ready" and s.get("files", 0) > 0: break
    if time.time() - t0 > 3000: print("gave up", s); break
    time.sleep(0.5)
wall = time.time() - t0
rss = [l for l in open(f"/proc/{p.pid}/status") if l.startswith("VmRSS")][0].split()[1]
print(f"build: wall {wall:.1f}s, indexer says took {s.get('took')}s cpu {s.get('cpu')}s; process cpu {cpu():.1f}s")
print(f"files {s['files']} with text {s['with_text']}, index {s['bytes']/1e6:.1f} MB on disk, helper RSS {int(rss)/1024:.0f} MB")
n = 0
for q in ["zanzibarneedle", "ignoredneedle", "hiddenneedle", "secretneedle", "the", "rivet", "quane sho", "id_rsa"]:
    n += 1; a, ms = ask(n, q); print(f"query {q!r}: {len(a['hits'])} hits in {ms:.0f} ms", (a['hits'][0]['path'].split('/')[-1], a['hits'][0]['snippet'][:70]) if a['hits'] else "")
rss = [l for l in open(f"/proc/{p.pid}/status") if l.startswith("VmRSS")][0].split()[1]
print(f"helper RSS after queries {int(rss)/1024:.0f} MB")
c0, t1 = cpu(), time.time(); time.sleep(idle_secs); c1 = cpu()
print(f"idle: {c1 - c0:.3f}s cpu in {time.time() - t1:.0f}s = {100 * (c1 - c0) / (time.time() - t1):.4f}% of one core")
new = os.path.join(corpus, "Letters", "fresh note.md"); open(new, "w").write("the brandnewneedle arrives"); t2 = time.time()
while True:
    n += 1; a, _ = ask(n, "brandnewneedle")
    if a["hits"] or time.time() - t2 > 60: break
    time.sleep(0.1)
print(f"a new file is found {time.time() - t2:.1f}s after it is written: {len(a['hits'])} hit")
os.remove(new)
p.stdin.close(); p.wait(timeout=20); print("helper exit", p.returncode)
