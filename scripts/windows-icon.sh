#!/bin/sh
# Draw windows/doorman.ico from the icon Linux uses, in the sizes Windows
# shows. Only for when that one changes. Needs rsvg-convert and python3.
set -eu
cd "$(dirname "$0")/.."
drawn=target/icon
mkdir -p "$drawn"
for size in 16 24 32 48 64 256; do
    rsvg-convert -w "$size" -h "$size" -o "$drawn/$size.png" \
        linux/io.github.joaquinromera.Doorman.svg
done
python3 - "$drawn" windows/doorman.ico <<'END'
import struct, sys
drawn, ico = sys.argv[1:]
sizes = [16, 24, 32, 48, 64, 256]
pictures = [open(f"{drawn}/{size}.png", "rb").read() for size in sizes]
# A header, one entry per picture that says where it is, and the pictures.
at = 6 + 16 * len(sizes)
with open(ico, "wb") as out:
    out.write(struct.pack("<HHH", 0, 1, len(sizes)))
    for size, picture in zip(sizes, pictures):
        # A byte holds the size, and 0 stands for 256.
        out.write(struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(picture), at))
        at += len(picture)
    out.writelines(pictures)
END
