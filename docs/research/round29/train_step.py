"""Teaches a small step that brings the numbers of a whole sentence to those of the short question in it (Round 29).

    train_step.py DATA.npz STORED.npy OWNERS.npy OUT.npz [HIDDEN]

The stored questions keep their numbers. Only what somebody asks in a whole sentence goes through the step, so nothing else has to
be worked out anew. For each sentence the right stored question is known, for the sentence was written around it, and the wrong ones
are those that lie nearest to it and belong to another entry.
"""
import sys
import time

import numpy as np
import torch

torch.set_num_threads(4)
torch.manual_seed(29)
data = np.load(sys.argv[1])
stored = torch.from_numpy(np.load(sys.argv[2]))
owners = torch.from_numpy(np.load(sys.argv[3]).astype(np.int64))
hidden = int(sys.argv[5]) if len(sys.argv) > 5 else 0
x, y = torch.from_numpy(data["x"]), torch.from_numpy(data["y"])
owner = torch.from_numpy(data["owner"].astype(np.int64))
train, test = torch.from_numpy(data["train"]), torch.from_numpy(data["test"])


class Step(torch.nn.Module):
    def __init__(self, width=384):
        super().__init__()
        self.line = torch.nn.Linear(width, width, bias=False)
        torch.nn.init.zeros_(self.line.weight)
        self.down = torch.nn.Linear(width, hidden) if hidden else None
        if hidden:
            self.up = torch.nn.Linear(hidden, width, bias=False)
            torch.nn.init.zeros_(self.up.weight)

    def forward(self, rows):
        out = rows + self.line(rows)
        if hidden:
            out = out + self.up(torch.relu(self.down(rows)))
        return torch.nn.functional.normalize(out, dim=1)


def hard_ones(rows, own, count):
    """The stored questions that lie nearest and belong to something else."""
    found = torch.empty((len(rows), count), dtype=torch.int64)
    for start in range(0, len(rows), 256):
        near = rows[start:start + 256] @ stored.T
        near[own[start:start + 256, None] == owners[None, :]] = -2.0
        found[start:start + 256] = near.topk(count, dim=1).indices
    return found


def measured(rows, places):
    hits = three = 0
    nearness = 0.0
    above = 0
    for start in range(0, len(places), 256):
        here = places[start:start + 256]
        near = rows[start:start + 256] @ stored.T
        top = near.topk(12, dim=1)
        for row in range(len(here)):
            named = []
            for one in owners[top.indices[row]].tolist():
                if one not in named:
                    named.append(one)
            wanted = int(owner[here[row]])
            hits += named[0] == wanted
            three += wanted in named[:3]
        nearness += float((rows[start:start + 256] * y[here]).sum())
        above += int((top.values[:, 0] >= 0.9).sum())
    count = len(places)
    return f"first {100 * hits / count:.1f}, among three {100 * three / count:.1f}, nearness {nearness / count:.3f}, at 0.9 {100 * above / count:.1f}"


model = Step()
print("before:", measured(x[test], test), flush=True)
optimizer = torch.optim.AdamW(model.parameters(), lr=1e-3, weight_decay=0.02)
heat = 0.05
began = time.time()
for epoch in range(12):
    if epoch % 3 == 0:
        with torch.no_grad():
            negatives = hard_ones(model(x[train]), owner[train], 24)
    order = torch.randperm(len(train))
    total = 0.0
    for start in range(0, len(train) - 127, 128):
        batch = order[start:start + 128]
        places = train[batch]
        rows = model(x[places])
        right = (rows * y[places]).sum(1, keepdim=True)
        hard = torch.einsum("bd,bnd->bn", rows, stored[negatives[batch]])
        beside = rows @ y[places].T
        same = owner[places][:, None] == owner[places][None, :]
        beside = beside.masked_fill(same, -2.0)
        scores = torch.cat([right, hard, beside], dim=1) / heat
        loss = torch.nn.functional.cross_entropy(scores, torch.zeros(len(places), dtype=torch.int64))
        # It has to lie near as well, for the program asks how near it lies.
        loss = loss + 2.0 * (1.0 - right).mean()
        optimizer.zero_grad()
        loss.backward()
        optimizer.step()
        total += float(loss.detach())
    with torch.no_grad():
        print(epoch + 1, f"loss {total / (len(train) // 128):.3f}", measured(model(x[test]), test), f"{time.time() - began:.0f} s", flush=True)
state = {name: value.numpy() for name, value in model.state_dict().items()}
np.savez(sys.argv[4], **state)
