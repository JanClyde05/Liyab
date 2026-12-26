"""Round 22: the average of the weights of several judges that were taught one after the other.

    soup_judge.py OUT.safetensors ONE.safetensors TWO.safetensors ...

After Wortsman et al. 2022 (model soups): networks taught from the same start lie in one valley, and the middle of it is
often a little better than each of them.
"""
from pathlib import Path
import sys

import torch
from safetensors.torch import load_file, save_file

out_path, *paths = [Path(argument) for argument in sys.argv[1:]]
parts = [load_file(str(path)) for path in paths]
names = set(parts[0])
assert all(set(part) == names for part in parts)
middle = {}
for name in names:
    if parts[0][name].is_floating_point():
        middle[name] = torch.stack([part[name].float() for part in parts]).mean(0)
    else:
        middle[name] = parts[0][name]
out_path.parent.mkdir(parents=True, exist_ok=True)
save_file(middle, str(out_path))
print(out_path, len(middle))
