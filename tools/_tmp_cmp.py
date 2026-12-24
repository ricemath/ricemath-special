import re

s = open("python/pyrmathspecial/_functions.py").read()
blk = s[s.find("_FUNCTIONS = (") :]
blk = blk[: blk.find("\n)\n")]
names = set(re.findall(r'^\s*\("(\w+)"', blk, re.M))
alln = {n + x for n in names for x in ("", "_f32")}
st = open("python/pyrmathspecial/__init__.pyi").read()
d = set(re.findall(r"^def (\w+)", st, re.M))
print(len(alln), sorted(alln - d), sorted(d - alln))
