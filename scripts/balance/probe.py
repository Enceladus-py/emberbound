"""Where the bosses of gear_drop_pickup fall, and how near the drowned knight gets."""
import json, math, re, subprocess, sys
SIM = './target/sim/sim'
IMPOSSIBLE = 'At(tick: %d, kills_at_least: 9999999),'

def states(text, ticks, name):
    """The full state at each of `ticks`, from expectations that cannot hold."""
    head, _ = text.rsplit('expect: [', 1)
    path = f'probe/{name}.ron'
    open(path, 'w').write(head + 'expect: [' + ''.join(IMPOSSIBLE % t for t in ticks) + '],\n)\n')
    out = subprocess.run([SIM, '--check', path], capture_output=True, text=True).stdout
    found = {}
    tick = None
    for line in out.splitlines():
        if m := re.match(r'at tick (\d+)', line): tick = int(m[1])
        if '  state: ' in line: found[tick] = json.loads(line.split('  state: ', 1)[1])
    if not found: print(out[:1500])
    return found, out

def check(text, name):
    path = f'probe/{name}.ron'
    open(path, 'w').write(text)
    out = subprocess.run([SIM, '--check', path], capture_output=True, text=True).stdout
    return ' | '.join(l.strip() for l in out.splitlines() if 'expected' in l or 'scenario(s)' in l or '->' in l)

gear = open('scenarios/gear_drop_pickup.ron').read()
for seed in range(1, 11):
    text = re.sub(r'seed: \d+', f'seed: {seed}', gear, count=1)
    falls = []
    for boss in range(3):
        seen, _ = states(text, range(1, 487), 'g')
        falls, before = [], []
        for t in sorted(seen):
            now = seen[t]['dragons']
            if before and not now:
                falls.append((t, before[0]['kind'], round(before[0]['x'], 1), round(before[0]['y'], 1)))
            before = now
        if len(falls) <= boss: break
        x, y = falls[boss][2:]
        spots = list(re.finditer(r'Teleport\(pos: \([^)]*\)\)', text))
        text = text[:spots[boss].start()] + f'Teleport(pos: ({x}, {y}))' + text[spots[boss].end():]
    print('gear', seed, falls, check(text, f'gear-fixed-{seed}'))
    if len(falls) == 3:
        early = text.replace('At(tick: 486, cleared: true', f'At(tick: {falls[2][0]}, cleared: true')
        print('   when the last falls:', check(early, 'g'))

knight = open('scenarios/drowned_knight.ron').read()
for seed in range(1, 11):
    text = re.sub(r'seed: \d+', f'seed: {seed}', knight, count=1)
    seen, _ = states(text, range(60, 5400, 60), 'k')
    near = []
    for t, s in sorted(seen.items()):
        h = s['hero']
        near += [(round(math.dist((h['x'], h['y']), k)), t) for k in s['monsters'].get('DrownedKnight', [])]
    done = [t for t, s in sorted(seen.items()) if s['objectives'] and s['objectives'][0]['progress']]
    print('knight', seed, 'nearest', min(near, default=None), 'first seen', near[:1], 'fell by', done[:1])
