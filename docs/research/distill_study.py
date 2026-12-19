"""Off-line trial: separate the target from the other classes in distillation.

Run with the supplied tools/lia_study.py (standard library only; Python 3.11+).
The input is a TRAINING-ONLY list of {task, group: "train", expected, features}
with optional family. No questions, predictions, test labels or live devices needed.
The JSON result goes to stdout. This trial never installs a model.
"""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
import math
from pathlib import Path
import random
import sys

TOOLS = Path(__file__).resolve().parents[2] / 'tools'
sys.path.insert(0, str(TOOLS))
import lia_study as kd
from lia_study import require

SEEDS = (1927, 3919, 5711, 8117, 9929)
METHODS = ('hard', 'smooth', 'distilled', 'decoupled')


def split_gradient(z, y, teacher, temp, other_weight=1.0):
    """Derivative of the two temperature-scaled KL terms, before the CE mix."""
    require(temp > 0 and len(z) == len(teacher) >= 2 and 0 <= y < len(z), 'bad dimensions')
    p = kd.distribution(z, temp)
    q = kd.distribution(teacher, temp)
    indexes = [k for k in range(len(z)) if k != y]
    # Re-softmax the other logits. No division by 1 - p[y] near saturation.
    a = kd.distribution([z[k] for k in indexes], temp)
    b = kd.distribution([teacher[k] for k in indexes], temp)
    g = [0.0] * len(z)
    g[y] = temp * (p[y] - q[y])
    for k, u, v in zip(indexes, a, b, strict=True):
        g[k] = -g[y] * u + other_weight * temp * (u - v)
    return g


def learner(data, labels, targets, method, seed):
    require(method in METHODS, 'unknown method')
    config = kd.CONFIG
    alpha = config['alpha'] if method in ('distilled', 'decoupled') else 0.0
    smooth = config['smoothing'] if method == 'smooth' else 0.0
    temp = config['temperature']
    terms = sorted({k for x, _ in data for k in x if ' ' not in k})
    weights = {k: [0.0] * len(labels) for k in terms}

    def encode(x):
        active = [weights[k] for k in x if k in weights]
        return active, 1.0 / math.sqrt(max(1, len(active)))

    def logits(active, scale):
        if not active:
            return [0.0] * len(labels)
        return [sum(col) * scale for col in zip(*active)]

    train = [(*encode(x), labels.index(y), targets[x], kd.distribution(targets[x], temp))
             for x, y in data]
    rng = random.Random(seed)
    for epoch in range(config['epochs']):
        rng.shuffle(train)
        rate = config['initial_rate'] / math.sqrt(1 + epoch / 8)
        for active, scale, y, teacher, soft in train:
            z = logits(active, scale)
            if method == 'decoupled':
                hard = kd.gradient(z, y, None, 0, temp, 0)
                split = split_gradient(z, y, teacher, temp)
                delta = [(1 - alpha) * h + alpha * d for h, d in zip(hard, split, strict=True)]
            else:
                delta = kd.gradient(z, y, soft, alpha, temp, smooth)
            for vector in active:
                for i, change in enumerate(delta):
                    vector[i] -= rate * scale * change

    def predict(x):
        return logits(*encode(x))

    return predict


def family_groups(rows):
    """Union declared families, equal vectors and similar bags of words per task."""
    require(0 < len(rows) <= 5000, 'expected a small cohort of at most 5000 rows per task')
    labels = {}
    families = defaultdict(list)
    for row in rows:
        required = {'task', 'group', 'expected', 'features'}
        require(isinstance(row, dict) and required <= row.keys() <= required | {'family'},
                'invalid cohort keys; do not pass test fields or free text')
        require(row['group'] == 'train', 'a non-training row entered the trial')
        for key in ('task', 'expected', 'family'):
            if key in row:
                require(isinstance(row[key], str) and row[key].strip(), 'bad name')
        features = row['features']
        require(isinstance(features, list) and features and all(isinstance(w, str) and w for w in features)
                and features == sorted(set(features)), 'need sorted unique feature strings')
        x = tuple(features)
        require(labels.setdefault(x, row['expected']) == row['expected'], 'contradictory labels')
        if 'family' in row:
            families[row['family']].append(x)
    nodes = sorted(labels)
    parent = {x: x for x in nodes}

    def root(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    def link(a, b):
        left, right = sorted((root(a), root(b)))
        parent[right] = left

    for members in families.values():
        for x in members[1:]:
            link(members[0], x)
    words = {x: {w for w in x if ' ' not in w and not w.startswith('@')} for x in nodes}
    require(all(words.values()), 'no lexical signal')
    for pos, x in enumerate(nodes):
        for y in nodes[:pos]:
            if 3 * len(words[x] & words[y]) >= 2 * len(words[x] | words[y]):
                link(x, y)
    components = defaultdict(list)
    for x in nodes:
        components[root(x)].append((x, labels[x]))
    return list(components.values())


def partition(groups, k, seed):
    """Stratify whole connected components; never split a component."""
    require(len(groups) >= k >= 2, 'not enough independent groups')
    order = list(range(len(groups)))
    rng = random.Random(seed)
    rng.shuffle(order)
    order.sort(key=lambda i: -len(groups[i]))
    counts = [Counter() for _ in range(k)]
    sizes = [0] * k
    parts = [[] for _ in range(k)]
    for i in order:
        hist = Counter(y for _, y in groups[i])

        def cost(slot):
            return sum(n * counts[slot][y] for y, n in hist.items()), sizes[slot], slot

        slot = min(range(k), key=cost)
        parts[slot].append(i)
        counts[slot].update(hist)
        sizes[slot] += len(groups[i])
    require(all(parts) and sorted(i for part in parts for i in part) == list(range(len(groups))),
            'fold coverage changed')
    for test in parts:
        held = set(test)
        train = [g for i, g in enumerate(groups) if i not in held]
        yield train, [groups[i] for i in test]


def flatten(groups):
    return [item for group in groups for item in group]


def cross_targets(groups, labels, seed):
    targets = {}
    for train, reserved in partition(groups, 4, seed):
        data = flatten(train)
        fitted = {x for x, _ in data}
        teacher = kd.teacher(data, labels)
        for x, _ in flatten(reserved):
            require(x not in targets and x not in fitted, 'teacher leakage')
            targets[x] = teacher(x)
    require(len(targets) == len(flatten(groups)), 'missing a teacher prediction')
    return targets


def evaluate(groups, seed):
    labels = sorted({y for _, y in flatten(groups)})
    require(len(labels) >= 2, 'need at least two labels')
    scores = {m: Counter() for m in METHODS}
    split = []
    for i, (train, test) in enumerate(partition(groups, 5, seed)):
        data = flatten(train)
        targets = cross_targets(train, labels, seed + i + 1)
        split.append([len(train), len(test)])
        for method in METHODS:
            model = learner(data, labels, targets, method, seed + i)
            stats = scores[method]
            for group in test:
                correct = 0
                for x, y in group:
                    require(x not in targets, 'outer contamination')
                    probs = kd.distribution(model(x))
                    j = labels.index(y)
                    correct += kd.top(labels, probs) == y
                    stats['nll_sum'] -= math.log(max(probs[j], 1e-300))
                    stats['brier_sum'] += sum((p - (t == j)) ** 2 for t, p in enumerate(probs))
                    stats['n'] += 1
                stats['correct'] += correct
                stats['groups'] += 1
                stats['complete'] += correct == len(group)
    for score in scores.values():
        require(score['n'] == len(flatten(groups)) and score['groups'] == len(groups), 'incomplete score')
    return dict(seed=seed, partitions=split, scores=scores)


def study(rows):
    require(isinstance(rows, list) and rows, 'empty training cohort')
    tasks = defaultdict(list)
    for row in rows:
        require(isinstance(row, dict) and isinstance(row.get('task'), str), 'invalid task')
        tasks[row['task']].append(row)
    results = {}
    for name, examples in sorted(tasks.items()):
        groups = family_groups(examples)
        results[name] = dict(input_rows=len(examples), distinct=len(flatten(groups)),
                             groups=len(groups), largest=max(map(len, groups)),
                             trials=[evaluate(groups, s) for s in SEEDS])
    total = {}
    for method in METHODS:
        pooled = []
        for i in range(len(SEEDS)):
            pooled.append(sum((r['trials'][i]['scores'][method] for r in results.values()), Counter()))
        count = sum(s['n'] for s in pooled)
        total[method] = dict(correct_by_seed=[s['correct'] for s in pooled],
                             complete_by_seed=[s['complete'] for s in pooled],
                             nll=sum(s['nll_sum'] for s in pooled) / count,
                             brier=sum(s['brier_sum'] for s in pooled) / count)
    return dict(protocol='training-only Jaccard 2/3, outer 5 inner 4, no deployment',
                config=kd.CONFIG, seeds=SEEDS, methods=METHODS, results=results, total=total)


def self_test():
    def kl(p, q):
        return sum(a * math.log(a / b) for a, b in zip(p, q, strict=True))

    for width in (2, 4, 17):
        z = [(i - 2) * 0.21 for i in range(width)]
        zt = [2.1 - i * 0.13 for i in range(width)]
        for y in (0, width - 1):
            for temp in (1.0, 2.0, 3.5):
                q = kd.distribution(zt, temp)
                split = split_gradient(z, y, zt, temp)
                coupled = split_gradient(z, y, zt, temp, 1 - q[y])
                direct = kd.gradient(z, y, q, 1, temp, 0)
                require(max(abs(a - b) for a, b in zip(coupled, direct)) < 1e-10,
                        'could not recover ordinary KD')

                def loss(values):
                    p = kd.distribution(values, temp)
                    qa = kd.distribution([v for i, v in enumerate(zt) if i != y], temp)
                    pa = kd.distribution([v for i, v in enumerate(values) if i != y], temp)
                    return temp ** 2 * (kl([q[y], 1 - q[y]], [p[y], 1 - p[y]]) + kl(qa, pa))

                for i, analytic in enumerate(split):
                    def perturb(sign):
                        copy = z[:]
                        copy[i] += sign * 1e-5
                        return loss(copy)

                    numeric = (perturb(1) - perturb(-1)) / 2e-5
                    require(abs(analytic - numeric) < 1e-7, 'split derivative mismatch')
    item = dict(task='topic', expected='a', group='train', features=['a', 'b', 'c'])
    related = [item, item, dict(item, features=['a', 'b'], family='one'),
               dict(item, features=['d'], family='one'), dict(item, features=['e'])]
    require(sorted(map(len, family_groups(related))) == [1, 3], 'grouping or deduplication failure')
    for bad in (dict(item, expected='wrong'), dict(item, group='test'), dict(item, prediction='a')):
        try:
            family_groups([item, bad])
        except ValueError:
            continue
        raise ValueError('unacceptable row admitted')
    data = [((str(i),), str(i % 3)) for i in range(24)]
    labels = ['0', '1', '2']
    targets = {x: [0.3, -1.0, 0.8] for x, _ in data}
    for arm in METHODS[:3]:
        compare, _ = kd.student(data, labels, targets, arm)
        test = learner(data, labels, targets, arm, kd.CONFIG['seed'])
        require(all(test(x) == compare(x) for x, _ in data), 'ordinary implementation drift')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--train', type=Path, help='small, approved training-only JSON list')
    group.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    self_test()
    if args.self_test:
        print('OK: derivatives, ordinary KD identity, grouping, contamination and baseline parity.')
        return
    raw = args.train.read_bytes()
    result = study(json.loads(raw))
    result.update(cohort_sha256=hashlib.sha256(raw).hexdigest(),
                  script_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                  library_sha256=hashlib.sha256(Path(kd.__file__).read_bytes()).hexdigest())
    print(json.dumps(result, indent=2, sort_keys=True, allow_nan=False))


if __name__ == '__main__':
    main()
