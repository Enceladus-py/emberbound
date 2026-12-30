"""Tables from the runs report.sh played: by weapon, and who ends Kulzar runs."""
import collections
import csv
import pathlib
import statistics as st
import sys

out = pathlib.Path(sys.argv[1])


def rows(name):
    return list(csv.DictReader(open(out / f"{name}.csv"))), list(csv.DictReader(open(out / f"{name}.journal.csv")))


def mean(values):
    return st.fmean(values) if values else 0.0


def err(values):
    return st.stdev(values) / len(values) ** 0.5 if len(values) > 1 else 0.0


print("## Weapons, every realm: seconds, kills a minute, bosses a run (standard error)\n")
names = ["w_shipped", "w_mild", "w_strong"]
print("| bot | weapon | " + " | ".join(names) + " |\n|---|---|" + "---|" * len(names))
cells = collections.defaultdict(dict)
for name in names:
    group = collections.defaultdict(list)
    for run in rows(name)[0]:
        group[run["bot"], run["weapon"]].append(run)
    for key, runs in group.items():
        seconds = [float(r["seconds"]) for r in runs]
        pace = 60 * sum(int(r["kills"]) for r in runs) / sum(seconds)
        bosses = [int(r["dragons_slain"]) for r in runs]
        cells[key][name] = f"{mean(seconds):.0f} s, {pace:.0f}, {mean(bosses):.2f} ({err(bosses):.2f})"
for key in sorted(cells):
    print(f"| {key[0]} | {key[1]} | " + " | ".join(cells[key].get(n, "") for n in names) + " |")
print("\n## Kulzar, legendary gear: who struck last, in runs lost\n")
for name in ["k_shipped", "k_imp_mild", "k_imp_soft"]:
    runs, journal = rows(name)
    lost = [j for j in journal if j["outcome"] not in ("timeout", "victory")]
    last = collections.Counter(j["last_hurt_by"] for j in lost)
    met = collections.Counter()
    stood = collections.defaultdict(list)
    ended = collections.Counter()
    for j in journal:
        fights = [f.rsplit(":", 1) for f in j["fights"].split() if ":" in f]
        for boss, seconds in fights:
            met[boss] += 1
            stood[boss].append(float(seconds))
        if fights and j in lost and len(fights) > int(j["dragons_slain"]):
            ended[fights[-1][0]] += 1
    print(f"### {name}: {len(runs)} runs, {len(lost)} lost, bosses a run {mean([int(r['dragons_slain']) for r in runs]):.2f}\n")
    print("last blow by: " + ", ".join(f"{k} {v}" for k, v in last.most_common(10)) + "\n")
    print("| boss | met | runs lost while it stood | share | mean seconds |\n|---|---|---|---|---|")
    for boss, count in met.most_common():
        print(f"| {boss} | {count} | {ended[boss]} | {ended[boss] / count:.0%} | {mean(stood[boss]):.0f} |")
    print("\nsample of fights: " + (journal[0]["fights"] or "none") + "\n")
