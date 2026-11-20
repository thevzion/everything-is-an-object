"""The held-out draw of the personas, made once on 2026-11-19, before any persona scenario was written.

The draw ran as an inline command; this file keeps that command word for word, with only the output
folder taken as an argument. Run it to get the same list and the same SHA-256.
"""
import random, hashlib, io, sys
out_dir = sys.argv[1]
SEED = 20261119_2116
personas = ["Noé","Inès","Hugo","Priya","Camille","Malik","Lea Moreau","Odile","Les Trois Rives","Théo","Yanis"]
rng = random.Random(SEED)
n = len(personas); k = n//3
if rng.random() < n/3 - k: k += 1
held = sorted(rng.sample(personas, k))
text = "# The held-out personas of the 0.4 template\n\nDrawn once, on 2026-11-19, before any persona scenario was written, seed %d: a third of the eleven personas, each held out whole (its vertical slice, its setup and its resume), from one seeded generator: floor(11/3), plus one with probability 11/3 - floor(11/3).\n\n" % SEED + "\n".join("- " + p for p in held) + "\n"
io.open(out_dir + '/personas.md','w',encoding='utf-8',newline='\n').write(text)
print(hashlib.sha256(text.encode('utf-8')).hexdigest(), k)
