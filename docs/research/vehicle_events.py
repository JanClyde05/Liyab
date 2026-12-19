"""Offline movement event scorer. No camera, frames, tracking IDs or external libraries.

Use --example for the input schema, --demo for synthetic results and --self-test
for the regression checks. See the companion research guide for assumptions.
"""
import argparse
from collections import Counter, defaultdict
from copy import deepcopy
import hashlib
import itertools
import json
from pathlib import Path
import random
import re


def require(test, message):
    if not test:
        raise ValueError(message)


def unique_object(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), 'duplicate JSON field')
    return obj


def keys(obj, fields):
    require(type(obj) is dict and set(obj) == set(fields.split()), 'expected fields: ' + fields)


def tag(value):
    require(type(value) is str and re.fullmatch(r'[A-Za-z0-9_.-]{1,48}', value), 'use short anonymous tags')
    return value


def positive(n):
    return type(n) is int and n > 0


def classes(values):
    require(type(values) is list and values, 'missing class or movement list')
    names = set(map(tag, values))
    require(len(names) == len(values), 'repeated class or movement')
    return names


def timestamps(events, duration, labels, moves):
    require(type(events) is list, 'events must be an array or explicit null for no data')
    table = defaultdict(list)
    for event in events:
        require(type(event) is list and len(event) == 3, 'expected [ms, movement, class]')
        at, movement, label = event
        require(type(at) is int and 0 <= at < duration, 'time out of clip')
        require(tag(movement) in moves and tag(label) in labels, 'undefined movement or class')
        # Repeated timestamps are real predictions, not a set to deduplicate.
        table[movement, label].append(at)
    return table


def match(reference, detected, tolerance):
    """Return maximum matches, then minimum total absolute time error in ms.

    For ordered times with a symmetric tolerance and absolute distance, any two
    crossing matches can be uncrossed without increasing cost or losing feasibility.
    Compare skipping either endpoint to matching both. Only two DP rows are needed.
    """
    require(type(tolerance) is int and tolerance >= 0, 'invalid tolerance')
    if len(reference) < len(detected):
        reference, detected = detected, reference
    if not detected:
        return 0, 0
    require(len(reference) * len(detected) <= 4000000, 'use shorter, predefined clips')
    left = sorted(detected)
    prev = [(0, 0)] * (len(left) + 1)
    for right in sorted(reference):
        here = [(0, 0)]
        for j, at in enumerate(left, 1):
            best = max(here[-1], prev[j])
            delay = abs(right - at)
            if delay <= tolerance:
                n, score = prev[j - 1]
                best = max(best, (n + 1, score - delay))
            here.append(best)
        prev = here
    count, negative_cost = prev[-1]
    return count, -negative_cost


def divide(a, b):
    return a / b if b else None


def summarize(row):
    tp, fp, fn = row['tp'], row['fp'], row['fn']
    return dict(tp=tp, fp=fp, fn=fn, precision=divide(tp, tp + fp), recall=divide(tp, tp + fn),
                f1=divide(2 * tp, 2 * tp + fp + fn), timing_mae_ms=divide(row['time_error_ms'], tp),
                window_count=row['windows'], count_mae=divide(row['absolute_error'], row['windows']),
                count_bias=divide(row['error'], row['windows']))


def score(plan, output):
    keys(plan, 'schema window_ms tolerance_ms classes movements development_blocks clips')
    keys(output, 'schema clips')
    require(plan['schema'] == 'crossings-v1' and output['schema'] == 'predictions-v1', 'unknown protocol')
    period, tolerance = plan['window_ms'], plan['tolerance_ms']
    require(positive(period) and type(tolerance) is int and 0 <= tolerance < period, 'invalid window or tolerance')
    require(type(plan['clips']) is list and plan['clips'] and type(output['clips']) is list, 'missing clips')
    labels, moves = classes(plan['classes']), classes(plan['movements'])
    dev = plan['development_blocks']
    require(type(dev) is list and len(set(map(tag, dev))) == len(dev), 'invalid development blocks')
    guesses = {}
    for item in output['clips']:
        keys(item, 'id events')
        key = tag(item['id'])
        require(key not in guesses, 'duplicate prediction clip')
        guesses[key] = item['events']
    routes = sorted(itertools.product(moves, labels))
    totals = Counter()
    coverage = Counter()
    blocks = defaultdict(Counter)
    conditions = defaultdict(Counter)
    uptime = defaultdict(Counter)
    breakdown = defaultdict(Counter)
    spans = defaultdict(list)
    seen = set()
    for clip in plan['clips']:
        keys(clip, 'id block start_ms duration_ms condition events')
        key, block, condition = map(tag, (clip['id'], clip['block'], clip['condition']))
        require(key not in seen and key in guesses, 'duplicate or missing clip; report outages with null')
        seen.add(key)
        require(block not in dev, 'evaluation block used in development')
        start, length = clip['start_ms'], clip['duration_ms']
        require(type(start) is int and start >= 0 and positive(length) and length % period == 0,
                'clips must contain whole fixed windows')
        spans[block].append((start, start + length))
        truth, predicted = clip['events'], guesses[key]
        actual = timestamps([] if predicted is None else predicted, length, labels, moves)
        for count in (coverage, uptime[condition]):
            count['scheduled_ms'] += length
            count['labelled_ms'] += length if truth is not None else 0
            count['served_labelled_ms'] += length if truth is not None and predicted is not None else 0
            count['outage_ms'] += length if predicted is None else 0
            if truth is None:
                count['ungraded_predictions'] += sum(map(len, actual.values()))
        if truth is None:
            continue
        reference = timestamps(truth, length, labels, moves)
        clip_counts = Counter()
        difference = Counter()
        for route in routes:
            ref, obs = reference[route], actual[route]
            n, err = match(ref, obs, tolerance)
            bucket = Counter(tp=n, fp=len(obs) - n, fn=len(ref) - n, time_error_ms=err)
            clip_counts.update(bucket)
            if predicted is not None:
                # Count buckets use the original time stamps, not the matched times.
                delta = Counter(t // period for t in obs)
                delta.subtract(t // period for t in ref)
                difference.update(delta)
                bucket.update(windows=length // period, error=sum(delta.values()),
                              absolute_error=sum(map(abs, delta.values())))
            breakdown[route].update(bucket)
        if predicted is not None:
            clip_counts.update(windows=length // period, error=sum(difference.values()),
                               absolute_error=sum(map(abs, difference.values())))
        for counter in [blocks[block], conditions[condition], totals]:
            counter.update(clip_counts)
    require(seen == set(guesses), 'unexpected prediction clips')
    for intervals in spans.values():
        intervals.sort()
        require(all(end <= start for (_, end), (start, _) in zip(intervals, intervals[1:])),
                'overlapping clips in one block')
    require(coverage['labelled_ms'], 'no labelled time to evaluate')

    def availability(c):
        return dict(scheduled_ms=c['scheduled_ms'], labelled_ms=c['labelled_ms'],
                    served_labelled_ms=c['served_labelled_ms'], outage_ms=c['outage_ms'],
                    ungraded_predictions=c['ungraded_predictions'],
                    served_fraction=divide(c['served_labelled_ms'], c['labelled_ms']))

    complete = coverage['served_labelled_ms'] == coverage['scheduled_ms']
    return dict(status='complete-inputs' if complete else 'incomplete-inputs',
                tolerance_ms=tolerance, window_ms=period, availability=availability(coverage),
                overall=summarize(totals), blocks={b: summarize(a) for b, a in sorted(blocks.items())},
                conditions={s: dict(availability=availability(t), metrics=summarize(conditions[s]))
                            for s, t in sorted(uptime.items())},
                movements=[dict(movement=m, category=label, **summarize(breakdown[m, label]))
                           for m, label in routes])


def example():
    truth = dict(schema='crossings-v1', window_ms=10000, tolerance_ms=250,
                 classes=['car', 'bus'], movements=['A.in', 'A.out'], development_blocks=['dev1'],
                 clips=[dict(id='c1', block='test1', start_ms=0, duration_ms=10000, condition='clear',
                             events=[[1200, 'A.in', 'car'], [5100, 'A.out', 'bus'], [8200, 'A.in', 'car']]),
                        dict(id='c2', block='test2', start_ms=0, duration_ms=10000, condition='wet', events=[])])
    outputs = dict(schema='predictions-v1', clips=[
        dict(id='c1', events=[[1130, 'A.in', 'car'], [1220, 'A.in', 'car'], [5090, 'A.in', 'bus']]),
        dict(id='c2', events=[])])
    return truth, outputs


def paired(reference_run, candidate_run, resample=False):
    """Same manifest and clip set. Descriptive paired deltas, not a release test."""
    require(reference_run['status'] == candidate_run['status'] == 'complete-inputs',
            'no paired comparison on outages or unlabelled time')
    old, new = reference_run['blocks'], candidate_run['blocks']
    require(set(old) == set(new), 'block mismatch')
    names = sorted(old)

    def pooled(data, sample):
        tp = sum(data[b]['tp'] for b in sample)
        nfail = sum(data[b]['fp'] + data[b]['fn'] for b in sample)
        frames = sum(data[b]['window_count'] for b in sample)
        error = sum(data[b]['count_mae'] * data[b]['window_count'] for b in sample)
        return divide(2 * tp, 2 * tp + nfail), divide(error, frames)

    def difference(sample):
        base_f, base_mae = pooled(old, sample)
        cand_f, cand_mae = pooled(new, sample)
        f = None if base_f is None or cand_f is None else cand_f - base_f
        return dict(f1=f, count_mae=cand_mae - base_mae)

    result = dict(blocks=len(names), candidate_minus_baseline=difference(names))
    if resample:
        require(len(names) >= 20, 'too few blocks for this exploratory bootstrap policy')
        seed, draws = 1927, 5000
        rng = random.Random(seed)
        deltas = [difference(rng.choices(names, k=len(names))) for _ in range(draws)]
        ranges = {}
        for key in ('f1', 'count_mae'):
            vals = [d[key] for d in deltas if d[key] is not None]
            vals.sort()
            limits = [vals[124], vals[4874]] if len(vals) == draws else None
            ranges[key] = dict(undefined=draws - len(vals), percentile_95=limits)
        result['exploratory'] = dict(seed=seed, draws=draws, intervals=ranges,
                                     assumes='independent representative acquisition blocks')
    return result


def self_test():
    # Independent exhaustive assignment, including all crossing matches.
    def brute(a, b, tol):
        if not a or not b:
            return 0, 0
        options = [brute(a[1:], b, tol)]
        for j, t in enumerate(b):
            if abs(a[0] - t) <= tol:
                count, cost = brute(a[1:], b[:j] + b[j + 1:], tol)
                options.append((count + 1, cost + abs(a[0] - t)))
        return min(options, key=lambda item: (-item[0], item[1]))

    rng = random.Random(714)
    for _ in range(500):
        a = [rng.randrange(9) for _ in range(rng.randrange(6))]
        b = [rng.randrange(9) for _ in range(rng.randrange(6))]
        tol = rng.randrange(4)
        require(match(a, b, tol) == brute(a, b, tol), 'assignment error')
    require(match([2, 5], [0, 3], 2) == (2, 4), 'nearest first can lose a match')
    require(match([4], [4, 4], 0) == (1, 0), 'duplicate should not match twice')
    truth, candidate = example()
    result = score(truth, candidate)
    main = result['overall']
    require((main['tp'], main['fp'], main['fn'], main['timing_mae_ms']) == (1, 2, 2, 20), 'wrong events')
    require(main['count_mae'] == 0 and main['f1'] == 1 / 3, 'cancellation not detected')
    require(result['conditions']['wet']['metrics']['f1'] is None, 'empty window is not F1=1')
    good = dict(schema='predictions-v1', clips=[dict(id=c['id'], events=c['events']) for c in truth['clips']])
    exact = score(truth, good)
    require(exact['overall']['f1'] == 1, 'perfect example')
    require(paired(result, exact)['candidate_minus_baseline']['f1'] > 0.66, 'wrong paired difference')
    missing = deepcopy(good)
    missing['clips'][0]['events'] = None
    report = score(truth, missing)
    require(report['availability']['served_fraction'] == 0.5 and report['overall']['fn'] == 3
            and report['overall']['window_count'] == 1, 'outage not accounted for')
    partial = deepcopy(truth)
    partial['clips'][0]['events'] = None
    require(score(partial, good)['availability']['ungraded_predictions'] == 3, 'unknown labels')
    border = deepcopy(truth)
    border['clips'][0].update(duration_ms=20000, events=[[9990, 'A.in', 'car']])
    shifted = deepcopy(good)
    shifted['clips'][0]['events'] = [[10010, 'A.in', 'car']]
    s = score(border, shifted)['overall']
    require(s['tp'] == 1 and s['count_mae'] == 2 / 3, 'window boundary disappeared')

    def reject(function, *args):
        try:
            function(*args)
        except ValueError:
            return
        raise ValueError('malformed fixture was accepted')

    reject(paired, result, report)
    reject(paired, result, exact, True)
    reject(score, dict(truth, development_blocks=['test1']), good)
    reject(score, dict(truth, window_ms=True), good)
    reject(score, dict(truth, tolerance_ms=-1), good)
    reject(score, truth, dict(good, clips=good['clips'][1:]))
    reject(score, truth, dict(good, clips=good['clips'] * 2))
    reject(score, truth, dict(good, clips=good['clips'] + [dict(id='extra', events=[])]))
    reject(score, truth, dict(good, path='unexpected'))
    reject(unique_object, [('a', 1), ('a', 2)])
    for fields in [dict(duration_ms=1), dict(block='test2'), dict(id='c2'), dict(start_ms=-1)]:
        bad = deepcopy(truth)
        bad['clips'][0].update(fields)
        reject(score, bad, good)
    for event in [[False, 'A.in', 'bus'], [10000, 'A.in', 'car'], [0, 'A.in', 'other'],
                  [5, 'other', 'bus'], [-1, 'A.in', 'car'], [3, 'A.out', 'car', 'extra']]:
        broken = deepcopy(good)
        broken['clips'][0]['events'] = [event]
        reject(score, truth, broken)
    many = dict(truth, clips=[dict(truth['clips'][0], id=str(n), block='b' + str(n)) for n in range(20)])
    ideal = dict(good, clips=[dict(good['clips'][0], id=str(n)) for n in range(20)])
    perfect = score(many, ideal)
    ci = paired(perfect, perfect, True)['exploratory']['intervals']
    require(all(c['percentile_95'] == [0, 0] for c in ci.values()), 'paired resampling error')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--self-test', action='store_true')
    group.add_argument('--demo', action='store_true')
    group.add_argument('--example', choices=['reference', 'predictions'])
    group.add_argument('--score', type=Path, nargs=2, metavar=('REFERENCE', 'CANDIDATE'))
    parser.add_argument('--baseline', type=Path, help='paired, same reference, complete data only')
    parser.add_argument('--bootstrap', action='store_true', help='only for independently sampled blocks')
    args = parser.parse_args()
    if (args.baseline and not args.score) or (args.bootstrap and not args.baseline):
        parser.error('pairing needs --score and --baseline')
    if args.self_test:
        self_test()
        print('OK: 500 exhaustive-oracle comparisons, boundaries, outages, splits, pairing, schema.')
        return 0
    if args.example:
        result = example()[0 if args.example == 'reference' else 1]
    elif args.demo:
        result = dict(synthetic=True, **score(*example()))
    else:
        hashes = {}

        def load(path, role):
            raw = path.read_bytes()
            hashes[role] = hashlib.sha256(raw).hexdigest()
            return json.loads(raw.decode('utf-8-sig'), object_pairs_hook=unique_object)

        reference = load(args.score[0], 'reference')
        candidate = score(reference, load(args.score[1], 'candidate'))
        result = dict(candidate=candidate, sha256=hashes)
        if args.baseline:
            old = score(reference, load(args.baseline, 'baseline'))
            result.update(baseline=old, comparison=paired(old, candidate, args.bootstrap))
    print(json.dumps(result, indent=2, allow_nan=False))
    if args.score and result['candidate']['status'] != 'complete-inputs':
        return 2
    return 0


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, TypeError) as error:
        raise SystemExit('Not scored: ' + str(error))
