import sys
from fontTools.ttLib import TTFont

f = TTFont(sys.argv[1] if len(sys.argv) > 1 else "NotoSansSC-Subset.ttf")
cmap = f.getBestCmap()
cands = ["25C8","2699","2715","26F6","25A1","00D7","2212","25CF","25B6","2702",
         "2713","2605","2630","25A0","25B2","25BC","25C0","25B8","2039","203A",
         "00AB","00BB","2261","22EE","2026","21BB","21BA","2716","2718",
         "25C6","25C7","25CB","25CE","2610","2612","260E","266B","266A","266C",
         "2692","2694","26A0","26A1","2B50","2B55","23F5","2776","2460"]
out = []
for cp in cands:
    out.append("%s %s" % (cp, "YES" if int(cp, 16) in cmap else "no"))
print(" ".join(out))
# 统计字体覆盖的区间数量，便于选择安全符号
print("total_codepoints", len(cmap))
