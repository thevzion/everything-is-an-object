# The held-out trials, revealed

Two lists were drawn and kept outside the history until the held-out pass had run (batch 5, on
2026-11-20). Only their SHA-256 was published before, in [the tests' README](../README.md#the-ladder-from-batch-4).
They are revealed here, unchanged, with the draws that made them.

| File | What it is | SHA-256 |
|---|---|---|
| [holdout.md](holdout.md) | the 21 trials held out of 63, drawn before anything was derived | `a84bf245e69a58a6138c500f03edb0068b4a8c79c17ac2dd4180f4779645ba0f` |
| [personas.md](personas.md) | the 4 personas held out of 11, drawn before any persona scenario was written | `96f99cd9ba0801436ea3ea700c6bc398836edfa46b823e5ca61cc7bfa4001f5e` |
| [dev.md](dev.md) | the 42 development trials, the only ones the deriving agent read | `3b70da7136742eaf6b9a93c366f7233e026f077169b830646d273ec74d62eeca` |
| [draw.py](draw.py) | the seeded, stratified draw of the trials | |
| [draw_personas.py](draw_personas.py) | the seeded draw of the personas: it ran as an inline command, kept here word for word, with only its output folder taken as an argument | |

## Check it yourself

Each draw writes its list into a folder you name and prints the SHA-256. Both must match the
hashes above, published before the reveal.

```sh
mkdir -p /tmp/redraw
python3 tests/holdout/draw.py /tmp/redraw            # sha256 a84bf245...
python3 tests/holdout/draw_personas.py /tmp/redraw   # 96f99cd9...
sha256sum tests/holdout/*.md
```

Replayed on 2026-11-20 before this commit: both lists came out byte for byte the same, and
`dev.md` too.

## What ran

Held-out trials the runner could run on the night ran once, as batch 5: 2, 3, 5, 10, 15, 19 and 36,
which were runnable at the draw; 16 bis, 49 and 51, made runnable afterwards; 62, a check over the
batch's commits; and the four held-out personas, each with its slice, its setup and its resume.
The others (1, 4, 7, 8, 21, 22, 25, 32, 48, 54) need what the runner cannot do yet: they wait, and
none was run degraded and counted. What batch 5 showed is in [the loop's record](../loop/heldout.md).
