import csv
import statistics
import sys

groups = {}
for path in sys.argv[1:]:
    with open(path) as samples:
        for row in csv.DictReader(samples):
            before, after = groups.setdefault(row["workload"], ([], []))
            before.append(int(row["before_ns"]) / 1e6)
            after.append(int(row["after_ns"]) / 1e6)

assert len(groups) == 6
for case, (before, after) in groups.items():
    assert len(before) == len(after) == 60
    a, b = statistics.median(before), statistics.median(after)
    wins = sum(x > y for x, y in zip(before, after))
    print(f"{case:20} {a:.4f} ms -> {b:.4f} ms   {a/b:.3f}x   {wins}/60")
