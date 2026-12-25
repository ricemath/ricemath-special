"""One-off: add the # Usage and # See also sections to src/distributions.rs."""
import re
import sys

U = {
    "chi2_cdf": ("a chi-square p-value from the lower side (dimensionless, `x >= 0`, degrees of freedom `k > 0`)", "chi2_sf"),
    "chi2_sf": ("a chi-square p-value (upper tail); it keeps a tiny tail that `1 - cdf` would lose", "chi2_cdf"),
    "chi_square_quantile": ("a chi-square critical value from a lower-tail probability `p`", "chi_square_quantile_upper"),
    "chi_square_quantile_upper": ("a chi-square critical value from an upper-tail probability `q`, such as a significance level", "chi_square_quantile"),
    "gamma_dist_cdf": ("a gamma distribution lower-tail probability; `x` and `scale` share one unit", "gamma_dist_sf"),
    "gamma_dist_sf": ("a gamma distribution upper-tail probability; `x` and `scale` share one unit", "gamma_dist_cdf"),
    "gamma_dist_quantile": ("the `x` of a gamma distribution for a lower-tail probability; the result has the unit of `scale`", "gamma_dist_cdf"),
    "poisson_cdf": ("`P(X <= k)` for a count `k` (a whole number) and a mean count `mean > 0`", "poisson_sf"),
    "poisson_sf": ("`P(X > k)` for a count `k` (a whole number) and a mean count `mean > 0`", "poisson_cdf"),
    "student_t_sf": ("a one-sided Student t p-value `P(T > t)` with `df > 0` degrees of freedom", "student_t_ppf"),
    "student_t_ppf": ("a Student t critical value from a probability `p`; `df > 0` need not be a whole number", "student_t_sf"),
    "student_t_two_sided_quantile": ("the half width factor of a two-sided confidence interval (`confidence` in `[0, 1]`)", "student_t_ppf"),
    "f_quantile": ("an F critical value from a lower-tail probability `p`; `d1` and `d2` are degrees of freedom", "f_quantile_upper"),
    "f_quantile_upper": ("an F critical value from an upper-tail probability `q`; a small `q` keeps its digits", "f_quantile"),
    "binomial_sf": ("`P(X > k)` for `n` trials with success probability `p`; `k` is a whole number below `n`", "binomial_sf"),
    "neg_binomial_cdf": ("`P(X <= k)` for `k` failures before the `r`-th success with success probability `p`", "binomial_sf"),
}

path = sys.argv[1]
lines = open(path, encoding="utf-8").read().split("\n")
out = []
i = 0
block = []
for line in lines:
    if line.startswith("///"):
        block.append(line)
        continue
    m = re.match(r"pub fn (\w+)", line)
    if block and m and m.group(1) in U:
        use, see = U[m.group(1)]
        nb = []
        for b in block:
            if b == "/// # Errors":
                nb += ["/// # Usage", "///", f"/// Use it for {use}.", "///"]
            nb.append(b)
        nb += ["///", "/// # See also", "///", f"/// [`{see}`]."]
        block = nb
    out += block
    block = []
    out.append(line)
open(path, "w", encoding="utf-8").write("\n".join(out))
