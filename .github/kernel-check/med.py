import csv,sys,statistics
g={}
for f in sys.argv[1:]:
  for r in csv.DictReader(open(f)):
    g.setdefault(r['workload'],{}).setdefault(r['variant'],[]).append(int(r['ns'])/1e6)
for w,v in g.items():
  m=statistics.median(v['main'])
  print(f"{w:16} main {m:.3f}  " + "  ".join(f"{k} {statistics.median(x):.3f} ({m/statistics.median(x):.2f}x)" for k,x in v.items() if k!='main'))
