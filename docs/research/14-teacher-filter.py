"""Reproduce the training-only ablation in research note 14 (not a release check).

Run from this checkout after a verification build. No model is written or installed.
Each outer fold holds out groups from both the teacher and student. The inner folds
produce teacher scores for the remaining groups. The selection rule sees only the
reviewed labels on that training side. No evaluation prompts are scored here.
The earlier training prefix and original lexical features reproduce note 14.
--round6 runs a separate paired fragment-teacher trial on all round 6 training rows.
"""
from collections import Counter
from pathlib import Path
import json
import hashlib
import math
import random
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import lia_study as kd
import lia_reliability as reliability
import verify as verifier

SEEDS = (1927, 3919, 5711, 8117, 9929)
ARMS = ('hard', 'smooth', 'distilled', 'filtered', 'random_subset')


def partitions(data, labels, seed):
    rng = random.Random(seed)
    split = {}
    for label in labels:
        keys = sorted(x for x, y in data if y == label)
        rng.shuffle(keys)
        for index, key in enumerate(keys):
            split[key] = index % 5
    return split


def selected(data, targets, labels, seed):
    # An exact tie is not evidence that the teacher agreed with a reviewer.
    good = set()
    control = set()
    rng = random.Random(seed + 10000)
    for label in labels:
        keys = [x for x, y in data if y == label]
        for x in keys:
            scores = targets[x]
            if scores.count(max(scores)) == 1 and kd.top(labels, scores) == label:
                good.add(x)
        control.update(rng.sample(keys, len(good.intersection(keys))))
    assert Counter(y for x, y in data if x in good) == Counter(y for x, y in data if x in control)
    return good, control


def partial(data, labels, targets, include, seed):
    # Same student and optimizer as the production experiment. Keep every hard
    # label. Only the mixture weight varies by example.
    cfg = kd.CONFIG
    temp = cfg['temperature']
    words = sorted({term for x, _ in data for term in x if ' ' not in term})
    weights = {word: [0.0] * len(labels) for word in words}

    def encode(x):
        used = [weights[w] for w in x if w in weights]
        return used, 1.0 / math.sqrt(max(len(used), 1))

    def predict(used, scale):
        if not used:
            return [0.0] * len(labels)
        return [sum(col) * scale for col in zip(*used)]

    batch = [(*encode(x), labels.index(y), kd.distribution(targets[x], temp),
              cfg['alpha'] if x in include else 0.0) for x, y in data]
    rng = random.Random(seed)
    for epoch in range(cfg['epochs']):
        rng.shuffle(batch)
        rate = cfg['initial_rate'] / math.sqrt(1 + epoch / 8)
        for used, scale, gold, soft, weight in batch:
            change = kd.gradient(predict(used, scale), gold, soft, weight, temp, 0)
            for vector in used:
                for i, amount in enumerate(change):
                    vector[i] -= rate * scale * amount
    return lambda x: predict(*encode(x))


def crosscheck(train, seed):
    owner = {}
    for x, y in train:
        assert owner.setdefault(x, y) == y
    data = list(owner.items())
    # The student does not use bigrams. Refuse a new corpus that would split
    # equal unigram rows across folds. Do not silently count these as distinct.
    if len({tuple(w for w in x if ' ' not in w) for x in owner}) != len(owner):
        raise ValueError('review the split: identical unigram features')
    labels = sorted(set(owner.values()))
    split = partitions(data, labels, seed)
    seen = set()
    out = Counter({key: 0 for key in (*ARMS, 'lost', 'fixed')})
    previous = kd.CONFIG['seed']
    try:
        kd.CONFIG['seed'] = seed
        for fold in range(5):
            fit = [(x, y) for x, y in data if split[x] != fold]
            test = [(x, y) for x, y in data if split[x] == fold]
            targets, _ = kd.cross_fit(fit, labels, 5)
            assert set(targets).isdisjoint(x for x, _ in test)
            good, control = selected(fit, targets, labels, seed + fold)
            out.update(accepted=len(good), candidates=len(fit))
            models = {arm: kd.student(fit, labels, targets, arm)[0] for arm in ARMS[:3]}
            models['filtered'] = partial(fit, labels, targets, good, seed)
            models['random_subset'] = partial(fit, labels, targets, control, seed)
            if fold == 0:
                full = partial(fit, labels, targets, set(targets), seed)
                assert all(full(x) == models['distilled'](x) for x, _ in test)
            for x, y in test:
                assert x not in seen
                seen.add(x)
                hits = {arm: kd.top(labels, model(x)) == y for arm, model in models.items()}
                out.update(hits)
                out['fixed'] += hits['filtered'] and not hits['distilled']
                out['lost'] += hits['distilled'] and not hits['filtered']
                out['total'] += 1
        assert seen == set(owner)
        assert out['filtered'] - out['distilled'] == out['fixed'] - out['lost']
        return dict(out)
    finally:
        kd.CONFIG['seed'] = previous


def compare(training):
    return {task: [crosscheck(training[task], seed) for seed in SEEDS] for task in kd.TASKS}


def fragments(x):
    """Character fragments of normalized words only. No raw prompt or target."""
    parts = set()
    for word in x:
        if not word.isascii() or not word.isalpha() or len(word) < 3:
            continue
        marked = '^' + word + '$'
        for width in (3, 4, 5):
            for start in range(len(marked) - width + 1):
                parts.add(marked[start:start + width])
    return tuple(sorted(parts))


def teacher_pair(training, labels):
    # Both teachers see the same rows. Fit term weights inside this split.
    # A wordless input contributes no fragment signal. The arithmetic mixture
    # is fixed in advance and combines scores before temperature scaling.
    words = kd.teacher(training, labels)
    pieces = kd.teacher([(fragments(x), y) for x, y in training], labels)

    def predict(x):
        plain = words(x)
        char = pieces(fragments(x))
        mixed = [0.7 * a + 0.3 * b for a, b in zip(plain, char, strict=True)]
        return plain, mixed
    return predict


def paired_targets(data, labels):
    # Mirror the study's inner grouping exactly. Use the lexical representation
    # to assign both arms. An independent run below checks the ordinary targets.
    by_class = {label: [x for x, y in data if y == label] for label in labels}
    folds = kd.CONFIG['folds']
    split = {}
    for keys in by_class.values():
        assert len(keys) >= folds
        keys.sort(key=lambda x: hashlib.sha256(repr(x).encode()).digest())
        split.update({x: i % folds for i, x in enumerate(keys)})
    base = {}
    mixed = {}
    for fold in range(folds):
        train = [(x, y) for x, y in data if split[x] != fold]
        predict = teacher_pair(train, labels)
        for x, _ in data:
            if split[x] == fold:
                assert x not in base
                base[x], mixed[x] = predict(x)
    assert len(base) == len(data)
    assert base == kd.cross_fit(data, labels, folds)[0]
    return base, mixed


def subword_check(train, seed):
    # The student, optimizer, word features and outer folds do not change.
    owner = {}
    for x, y in train:
        assert owner.setdefault(x, y) == y
    data = list(owner.items())
    assert len({tuple(w for w in x if ' ' not in w) for x in owner}) == len(owner)
    assert len({tuple(w for w in x if not w.startswith('@')) for x in owner}) == len(owner)
    labels = sorted(set(owner.values()))
    split = partitions(data, labels, seed)
    counts = Counter()
    losses = Counter()
    seen = set()
    for fold in range(5):
        fit = [(x, y) for x, y in data if split[x] != fold]
        test = [(x, y) for x, y in data if split[x] == fold]
        base, mixed = paired_targets(fit, labels)
        assert set(base).isdisjoint(x for x, _ in test)
        pair = teacher_pair(fit, labels)
        models = {mode: kd.student(fit, labels, base, mode)[0]
                  for mode in ('hard', 'smooth', 'distilled')}
        models['fragment_kd'] = kd.student(fit, labels, mixed, 'distilled')[0]
        for x, gold in test:
            assert x not in seen
            seen.add(x)
            plain, mixed_scores = pair(x)
            scores = dict(teacher=plain, fragment_teacher=mixed_scores)
            scores.update({arm: predict(x) for arm, predict in models.items()})
            hits = {key: kd.top(labels, vector) == gold for key, vector in scores.items()}
            counts.update(hits)
            counts['total'] += 1
            counts['fixed'] += hits['fragment_kd'] and not hits['distilled']
            counts['lost'] += hits['distilled'] and not hits['fragment_kd']
            for key, vector in scores.items():
                losses[key] -= math.log(kd.distribution(vector)[labels.index(gold)])
    assert seen == set(owner)
    assert counts['fixed'] - counts['lost'] == counts['fragment_kd'] - counts['distilled']
    return dict(counts, log_loss_sum=dict(losses))


def subword_trial(rows):
    data = {task: [(tuple(r['features']), r['expected']) for r in rows
                   if r['group'] == 'train' and r['task'] == task] for task in kd.TASKS}
    assert {task: len(samples) for task, samples in data.items()} == kd.ROUND6_FLOORS
    original = kd.CONFIG['seed']
    results = {task: [] for task in kd.TASKS}
    try:
        for seed in SEEDS:
            kd.CONFIG['seed'] = seed
            for task, samples in data.items():
                results[task].append(subword_check(samples, seed))
    finally:
        kd.CONFIG['seed'] = original
    return results


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Run with assertions enabled.')
    target = verifier.SCRATCH / 'verification-target'
    release = target / 'release'
    env = verifier.environment(target)
    payload = json.loads(verifier.checked_cli(release, env, ['routes']))
    if sys.argv[1:] == ['--round6']:
        control = [row for task in kd.TASKS
                   for row in reliability.round6_training(verifier.CORE, payload['rows'], task)]
        proof = dict(seeds=SEEDS, config=kd.CONFIG, fragment_logit_weight=0.3,
                     checker=verifier.sha(release / 'liyab-check.exe'),
                     training={name: reliability.ROUND6_PREFIX[task][1]
                               for task, (name, _, _) in kd.TASKS.items()},
                     tasks=subword_trial(control))
        print(json.dumps(proof, indent=2))
        raise SystemExit(0)
    if len(sys.argv) != 1:
        raise SystemExit('Use no arguments for note 14, or --round6 for the new trial.')
    training = {task: [(reliability.lexical(r), r['expected'])
                       for r in reliability.fixed_training(verifier.CORE, payload['rows'], task)]
                for task in kd.TASKS}
    if any(len(training[task]) != count for task, (_, count, _) in kd.TASKS.items()):
        raise SystemExit('Training set has changed. Review the experiment.')
    proof = dict(seeds=SEEDS, config=kd.CONFIG, checker=verifier.sha(release / 'liyab-check.exe'),
                 training={name: reliability.PREFIX[task][1] for task, (name, _, _) in kd.TASKS.items()},
                 tasks=compare(training))
    print(json.dumps(proof, indent=2))
