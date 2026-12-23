package special

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

func polyUnary[T Float]() map[string]func(T) (T, error) {
	return map[string]func(T) (T, error){"digamma": Digamma[T], "trigamma": Trigamma[T], "zeta": Zeta[T], "zetac": Zetac[T], "dilog": Dilog[T], "dirichlet_eta": DirichletEta[T]}
}

// Given generated rows, when both precisions run, then all O, X, P and named errors pass.
func TestPolygammaReplay(t *testing.T) {
	polyReplay[float64](t)
	polyReplay[float32](t)
}

func polyReplay[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"digamma", "trigamma"} {
		counts := choose(is32[T](), [2][2]int{{73, 9}, {75, 10}}, [2][2]int{{81, 8}, {83, 10}})
		r := replay1(t, name, polyUnary[T]()[name])
		t.Logf("%s float32=%t: %+v", name, is32[T](), r)
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], r)
	}
	for file, rows := range map[string]int{"dilog": 30, "zeta": choose(is32[T](), 47, 48), "polygamma_n": 30} {
		polyDataReplay[T](t, file, rows)
	}
}

func polyDataReplay[T Float](t *testing.T, name string, count int) {
	t.Helper()
	file := name + choose(is32[T](), "_f32.tsv", ".tsv")
	table, err := repoTable(t, "tests/data/"+file)
	require(t, err == nil, err)
	if name == "polygamma_n" {
		table.Rows = append([][]string{table.Columns}, table.Rows...)
		table.Columns = strings.Fields("function n a1 o scale k x error")
	}
	r := report{}
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		x := T(num(col("a1")))
		var y T
		switch col("function") {
		case "polygamma":
			y, err = Polygamma(uint32(num(col("n"))), x)
		case "hurwitz_zeta":
			y, err = HurwitzZeta(x, T(num(col("a2"))))
		default:
			y, err = polyUnary[T]()[col("function")](x)
		}
		r.rows++
		if want := strings.ReplaceAll(col("error"), "InvalidInput_", "InvalidInput:"); want != "-" {
			r.errorRows++
			require(t, expectedError(want, err), row, err)
			continue
		}
		require(t, err == nil, row, err)
		o, reference, scale := num(col("o")), num(col("x")), num(col("scale"))
		bound := num(col("k")) * eps[T]() * scale
		r.worst = math.Max(r.worst, math.Abs(float64(y)-o)/(eps[T]()*scale))
		require(t, scale > 0 && num(col("k")) >= 16, row)
		require(t, isFinite(y) && math.Abs(float64(y)-o) <= bound, row, y)
		if !math.IsNaN(reference) && !math.IsInf(reference, 0) {
			r.xRows++
			require(t, math.Abs(float64(y)-reference) <= bound+1e-6*scale, row, y)
			if name == "polygamma_n" {
				require(t, math.Abs(reference-o) <= 1e-6*scale, row)
			}
		}
	}
	t.Logf("%s: %+v", file, r)
	require(t, r.rows == count, r)
}

// Given invalid inputs, when checked, then the Rust error type and input precedence match.
func TestDigammaPolygammaZetaInputEdges(t *testing.T) {
	for name, f := range polyUnary[float64]() {
		for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(x)
			field := choose(name == "dilog" || name == "digamma" || name == "trigamma", "x", "s")
			require(t, expectedError("InvalidInput:"+field, err), name, err)
		}
	}
	for _, n := range []uint32{0, 1, 2, 64, 65, math.MaxUint32} {
		_, err := Polygamma(n, math.NaN())
		require(t, expectedError("InvalidInput:"+choose(n > 64, "n", "x"), err), n, err)
		_, err = Polygamma(n, math.Copysign(0, -1))
		require(t, expectedError(choose(n > 64, "InvalidInput:n", "NoValue"), err), n, err)
	}
}

// pendingGo lists each Rust uncertain form (`_u`, `_propagate`) that Go does not have yet.
// The Go row for uncertain numbers empties this list.
var pendingGo = []string{
	"beta_u", "beta_propagate", "ln_beta_u", "ln_beta_propagate", "beta_inc_inv_u",
	"beta_inc_inv_propagate", "erf_u", "erf_propagate", "erfc_u", "erfc_propagate", "erf_inv_u",
	"erf_inv_propagate", "erfc_inv_u", "erfc_inv_propagate", "normal_quantile_u",
	"normal_quantile_propagate", "normal_quantile_upper_u", "normal_quantile_upper_propagate",
	"ln_normal_quantile_u", "ln_normal_quantile_propagate", "erfcx_u", "erfcx_propagate", "dawson_u",
	"dawson_propagate", "erfi_u", "erfi_propagate", "ln_erfc_u", "ln_erfc_propagate", "normal_cdf_u",
	"normal_cdf_propagate", "ln_normal_cdf_u", "ln_normal_cdf_propagate", "gamma_u",
	"gamma_propagate", "ln_gamma_u", "ln_gamma_propagate", "gamma_ratio_u", "gamma_ratio_propagate",
	"pochhammer_u", "pochhammer_propagate", "ln_pochhammer_u", "ln_pochhammer_propagate",
	"binomial_u", "binomial_propagate", "ln_binomial_u", "ln_binomial_propagate", "beta_inc_u",
	"beta_inc_propagate", "beta_inc_c_u", "beta_inc_c_propagate", "student_t_cdf_u",
	"student_t_cdf_propagate", "f_cdf_u", "f_cdf_propagate", "f_sf_u", "f_sf_propagate",
	"binomial_cdf_u", "binomial_cdf_propagate", "expint_en_u", "expint_en_propagate", "expint_e1_u",
	"expint_e1_propagate",
	"gamma_p_inv_u",
	"gamma_p_inv_propagate",
	"gamma_q_inv_u",
	"gamma_q_inv_propagate",
	"gamma_p_u",
	"gamma_p_propagate",
	"gamma_q_u",
	"gamma_q_propagate",
	"polygamma_u",
	"polygamma_propagate",
	"digamma_u",
	"digamma_propagate",
	"trigamma_u",
	"trigamma_propagate",
	"hurwitz_zeta_u",
	"hurwitz_zeta_propagate",
	"dilog_u",
	"dilog_propagate",
	"dirichlet_eta_u",
	"dirichlet_eta_propagate",
	"zeta_u",
	"zeta_propagate",
	"zetac_u",
	"zetac_propagate",
}

// Given Rust public modules, when their function names change, then missing or extra Go ports fail.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"beta": Beta[float64], "ln_beta": LnBeta[float64], "beta_inc_inv": BetaIncInv[float64],
		"erf": Erf[float64], "erfc": Erfc[float64], "erf_inv": ErfInv[float64],
		"erfc_inv": ErfcInv[float64], "normal_quantile": NormalQuantile[float64], "normal_quantile_upper": NormalQuantileUpper[float64],
		"ln_normal_quantile": LnNormalQuantile[float64], "erfcx": Erfcx[float64], "dawson": Dawson[float64],
		"erfi": Erfi[float64], "ln_erfc": LnErfc[float64], "normal_cdf": NormalCdf[float64],
		"ln_normal_cdf": LnNormalCdf[float64], "gamma": Gamma[float64], "ln_gamma": LnGamma[float64],
		"gamma_sign": GammaSign[float64], "gamma_p_inv": GammaPInv[float64], "gamma_q_inv": GammaQInv[float64],
		"gamma_ratio": GammaRatio[float64], "pochhammer": Pochhammer[float64], "binomial": Binomial[float64],
		"ln_binomial": LnBinomial[float64], "ln_pochhammer": LnPochhammer[float64], "beta_inc": BetaInc[float64],
		"beta_inc_c": BetaIncC[float64], "student_t_cdf": StudentTCdf[float64], "f_cdf": FCdf[float64],
		"f_sf": FSf[float64], "binomial_cdf": BinomialCdf[float64], "expint_en": ExpintEn[float64],
		"expint_e1": ExpintE1[float64], "gamma_p": GammaP[float64], "gamma_q": GammaQ[float64],
		"digamma": Digamma[float64], "trigamma": Trigamma[float64], "polygamma": Polygamma[float64],
		"hurwitz_zeta": HurwitzZeta[float64], "zeta": Zeta[float64], "zetac": Zetac[float64],
		"dilog": Dilog[float64], "dirichlet_eta": DirichletEta[float64],
	}
	files := []string{"beta", "beta_inc_inv", "erf", "erf_inv", "erfcx", "gamma", "gamma_inv", "gamma_ratio", "incomplete_beta", "incomplete_gamma", "polygamma"}
	names := map[string]bool{}
	pending := map[string]bool{}
	seenPending := map[string]bool{}
	for _, name := range pendingGo {
		require(t, !pending[name], "duplicate pendingGo name", name)
		require(t, ports[name] == nil, "pendingGo name has a Go function", name)
		pending[name] = true
	}
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	for _, file := range files {
		source, err := fs.ReadFile(repoDir(t, "src"), file+".rs")
		require(t, err == nil, err)
		source = []byte(strings.SplitN(string(source), "#[cfg(test)]", 2)[0])
		for _, match := range declaration.FindAllSubmatch(source, -1) {
			name := string(match[1])
			if pending[name] {
				seenPending[name] = true
				continue // uncertain forms: a later row ports them to Go
			}
			require(t, !names[name], "duplicate Rust function", name)
			names[name] = true
			require(t, ports[name] != nil, "missing Go function", name)
		}
	}
	require(t, len(names) == 44 && len(ports) == len(names), len(names), len(ports))
	for name := range pending {
		require(t, seenPending[name], "pendingGo name is not in Rust", name)
	}
	for name := range ports {
		require(t, names[name], "extra Go function", name)
	}
}
