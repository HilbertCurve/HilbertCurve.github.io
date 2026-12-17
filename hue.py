# use this very basic tool for generating text that has color gradient
# shenanigans!

import numpy as np

x = [0, 0.5, 1]
r = [255, 226, 226]
g = [0, 88, 243]
b = [0, 34, 35]

string = "blazingly fast"

for i, c in zip(np.linspace(0, 1, num=len(string)), string):
    v = int(np.interp(i, x, b))
    v += int(np.interp(i, x, g))*256
    v += int(np.interp(i, x, r))*256*256
    print(f'<span style="color: #{v:x};">{c}</span>', end='')

print()

