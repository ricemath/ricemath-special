package special

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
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
		for _, order := range []bool{false, true} {
			f := polyUnary[T]()[name]
			if order {
				f = func(x T) (T, error) { return Polygamma(choose(i == 0, uint32(0), uint32(1)), x) }
			}
			r := replay1(t, name, f)
			t.Logf("%s float32=%t via Polygamma=%t: %+v", name, is32[T](), order, r)
			require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], r)
		}
	}
	for _, tc := range []struct {
		file string
		rows int
	}{{"dilog", 30}, {"zeta", choose(is32[T](), 47, 48)}, {"polygamma_n", 30}} {
		polyDataReplay[T](t, tc.file, tc.rows)
	}
}

func polyDataReplay[T Float](t *testing.T, name string, count int) {
	t.Helper()
	file := name + choose(is32[T](), "_f32.tsv", ".tsv")
	table, err := fixture.Read("../tests/data/" + file)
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

// Given finite x, when shifted or reflected, then the digamma and trigamma identities hold.
func TestDigammaTrigammaRouteP(t *testing.T) {
	for _, x := range []float64{.3, 1.7, 9.5, 10.5, 33, -2.6} {
		for i, f := range []func(float64) (float64, error){Digamma[float64], Trigamma[float64]} {
			p, err := f(x)
			require(t, err == nil, err)
			next, err := f(x + 1)
			term := choose(i == 0, 1/x, -1/(x*x))
			require(t, err == nil && close(next, p+term, 64), x, next, p, err)
		}
	}
	p, err := Digamma(1.0)
	require(t, err == nil && close(p, -eulerGamma, 16), p, err)
	p, err = Trigamma(1.0)
	require(t, err == nil && close(p, math.Pi*math.Pi/6, 16), p, err)
	for _, x := range []float64{.1, .3, .7, 2.25} {
		a, err := Digamma(1 - x)
		require(t, err == nil, err)
		b, err := Digamma(x)
		require(t, err == nil && close(a-b, math.Pi/math.Tan(math.Pi*x), 256), x, a, b, err)
	}
}

// Given supported orders, when shifted, then delegation and higher derivative recurrences hold.
func TestPolygammaIdentities(t *testing.T) {
	polyIdentities[float64](t)
	polyIdentities[float32](t)
}

func polyIdentities[T Float](t *testing.T) {
	t.Helper()
	for _, x := range []T{.5, 1.5, -2.5, 40} {
		for n, f := range []func(T) (T, error){Digamma[T], Trigamma[T]} {
			a, err := Polygamma(uint32(n), x)
			require(t, err == nil, err)
			b, err := f(x)
			require(t, err == nil && math.Float64bits(float64(a)) == math.Float64bits(float64(b)), a, b, err)
		}
	}
	for _, n := range []uint32{2, 3} {
		for _, x := range []T{.5, 3, 12.5} {
			p, err := Polygamma(n, x)
			require(t, err == nil, err)
			next, err := Polygamma(n, x+1)
			term := choose(n == 2, T(-2), T(6)) / powf(x, T(n+1))
			require(t, err == nil && close(p, next+term, 256), n, x, p, next, err)
		}
	}
	p, err := Polygamma(2, T(1))
	require(t, err == nil && close(p, T(-2.404_113_806_319_188_5), 64), p, err)
}

// Given invalid arguments, when checked, then errors.As reports the Rust variant and first input.
func TestDigammaTrigammaPolygammaInputEdges(t *testing.T) {
	polyInputEdges[float64](t)
	polyInputEdges[float32](t)
	for _, n := range []uint32{65, math.MaxUint32} {
		_, err := Polygamma(n, math.NaN())
		require(t, expectedError("InvalidInput:n", err), err)
	}
	_, err := Polygamma(2, 1e-300)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = Polygamma(64, float32(.001))
	require(t, errors.Is(err, ErrNoValue), err)
	a, err := Polygamma(64, float32(74))
	require(t, err == nil && isFinite(a), a, err)
	b, err := Polygamma(64, float32(75))
	require(t, err == nil && a < b && b < 0, b, err)
	p, err := Polygamma(64, 1e300)
	require(t, err == nil && math.Abs(p) <= minPositive[float64](), p, err)
}

func polyInputEdges[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []func(T) (T, error){Digamma[T], Trigamma[T], func(x T) (T, error) { return Polygamma(2, x) }} {
		for _, x := range []T{0, T(math.Copysign(0, -1)), -1, -2, -3, -1e20} {
			_, err := f(x)
			var pole *NoValueError
			require(t, errors.As(err, &pole), x, err)
		}
		for _, x := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(x)
			var input *InvalidInputError
			require(t, errors.As(err, &input) && input.Name == "x", err)
		}
	}
	_, err := Polygamma(2, T(-.5))
	require(t, expectedError("InvalidInput:x", err), err)
}

// Given functional equations, when evaluated in both precisions, then dilog and eta satisfy them.
func TestDilogDirichletEtaRouteP(t *testing.T) {
	dilogIdentities[float64](t)
	dilogIdentities[float32](t)
}

func dilogIdentities[T Float](t *testing.T) {
	t.Helper()
	d := func(x T) T { y, err := Dilog(x); require(t, err == nil, err); return y }
	sixth := T(T(math.Pi)*T(math.Pi)) / 6
	require(t, close(d(1), sixth, 64) && close(d(-1), -sixth/2, 64), sixth)
	eta, err := DirichletEta(T(-2))
	require(t, err == nil && eta == 0, eta, err)
	for _, v := range []float64{.01, .25, .5, .75, .99} {
		x := T(v)
		require(t, close(d(x)+d(1-x), sixth-T(ln(x)*ln1p(-x)), 64), x)
		a, b, c := d(x), d(-x), d(T(x*x))/2
		require(t, abs(a+b-c) <= T(64*epsilon[T]())*(abs(a)+abs(b)+abs(c)), x, a, b, c)
	}
}

// Given real zeta arguments, when compared to power sums, then the defining identities hold.
func TestZetaHurwitzZetaRouteP(t *testing.T) {
	zetaIdentities[float64](t)
	zetaIdentities[float32](t)
}

func zetaIdentities[T Float](t *testing.T) {
	t.Helper()
	z := func(s T) T { y, err := Zeta(s); require(t, err == nil, err); return y }
	h := func(s, q T) T { y, err := HurwitzZeta(s, q); require(t, err == nil, err); return y }
	require(t, close(z(2), T(T(math.Pi)*T(math.Pi))/6, 64) && close(z(-1), -T(1)/12, 64) && z(-2) == 0)
	for _, v := range []float64{1.1, 2, 3, 5} {
		s := T(v)
		require(t, close(h(s, 1), z(s), 64), s)
		for _, q := range []T{.125, .5, 1, 7.5} {
			require(t, close(h(s, q)-h(s, q+1), powf(q, -s), 64), s, q)
			p, err := Polygamma(2, q)
			require(t, err == nil && close(p, -2*h(3, q), 64), q, p, err)
		}
	}
}

// Given limiting or nonfinite inputs, when evaluated, then zeta-family and dilog edges match Rust.
func TestZetaZetacDilogDirichletEtaInputEdges(t *testing.T) {
	for name, f := range polyUnary[float64]() {
		for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(x)
			field := choose(name == "dilog" || name == "digamma" || name == "trigamma", "x", "s")
			require(t, expectedError("InvalidInput:"+field, err), name, err)
		}
	}
	for _, s := range []float64{1 - math.Ldexp(1, -52), 1 + math.Ldexp(1, -52)} {
		z, err := Zeta(s)
		require(t, err == nil && math.Abs((s-1)*z-1) < 8*eps[float64](), s, z, err)
		eta, err := DirichletEta(s)
		require(t, err == nil && math.Abs(eta-math.Log(2)) < 8*eps[float64](), s, eta, err)
	}
	for _, s := range []float64{math.MaxFloat64, 1e10} {
		z, err := Zeta(s)
		require(t, err == nil && z == 1, z, err)
		c, err := Zetac(s)
		require(t, err == nil && c == 0, c, err)
	}
	zetaInputEdges(t)
}

func zetaInputEdges(t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		s, q float64
		want string
	}{{.5, math.NaN(), "InvalidInput:s"}, {2, math.NaN(), "InvalidInput:q"}, {2, math.SmallestNonzeroFloat64, "NoValue"}} {
		_, err := HurwitzZeta(tc.s, tc.q)
		require(t, expectedError(tc.want, err), err)
	}
	_, err := Zeta(-301.0)
	require(t, errors.Is(err, ErrNoValue), err)
	z, err := Zeta(-1000.0)
	require(t, err == nil && z == 0, z, err)
	c, err := Zetac(float32(100))
	require(t, err == nil && c > 0, c, err)
	z, err = Zeta(-1e-12)
	require(t, err == nil && math.Abs(z+.5) < 1e-12, z, err)
	z, err = Zeta(-math.SmallestNonzeroFloat64)
	require(t, err == nil && z == -.5, z, err)
	h, err := HurwitzZeta(2.0, 1e300)
	require(t, err == nil && h > 0, h, err)
	for _, x := range []float64{-math.MaxFloat64, -math.MaxFloat32, math.SmallestNonzeroFloat64} {
		d, err := Dilog(x)
		require(t, err == nil && isFinite(d), x, d, err)
		if x > 0 {
			require(t, d == x, d, x)
		}
	}
	d32, err := Dilog(-float32(math.MaxFloat32))
	require(t, err == nil && isFinite(d32), d32, err)
	for _, tc := range []struct{ s, want float64 }{{math.MaxFloat64, 1}, {-1000, 0}} {
		eta, err := DirichletEta(tc.s)
		require(t, err == nil && eta == tc.want, eta, err)
	}
	_, err = DirichletEta(-1001.0)
	require(t, errors.Is(err, ErrNoValue), err)
}

// Given Rust public modules, when their function names change, then missing or extra Go ports fail.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"beta":                  Beta[float64],
		"ln_beta":               LnBeta[float64],
		"beta_inc_inv":          BetaIncInv[float64],
		"erf":                   Erf[float64],
		"erfc":                  Erfc[float64],
		"erf_inv":               ErfInv[float64],
		"erfc_inv":              ErfcInv[float64],
		"normal_quantile":       NormalQuantile[float64],
		"normal_quantile_upper": NormalQuantileUpper[float64],
		"ln_normal_quantile":    LnNormalQuantile[float64],
		"erfcx":                 Erfcx[float64],
		"dawson":                Dawson[float64],
		"erfi":                  Erfi[float64],
		"ln_erfc":               LnErfc[float64],
		"normal_cdf":            NormalCdf[float64],
		"ln_normal_cdf":         LnNormalCdf[float64],
		"gamma":                 Gamma[float64],
		"ln_gamma":              LnGamma[float64],
		"gamma_sign":            GammaSign[float64],
		"gamma_p_inv":           GammaPInv[float64],
		"gamma_q_inv":           GammaQInv[float64],
		"gamma_ratio":           GammaRatio[float64],
		"pochhammer":            Pochhammer[float64],
		"binomial":              Binomial[float64],
		"ln_binomial":           LnBinomial[float64],
		"ln_pochhammer":         LnPochhammer[float64],
		"beta_inc":              BetaInc[float64],
		"beta_inc_c":            BetaIncC[float64],
		"student_t_cdf":         StudentTCdf[float64],
		"f_cdf":                 FCdf[float64],
		"f_sf":                  FSf[float64],
		"binomial_cdf":          BinomialCdf[float64],
		"expint_en":             ExpintEn[float64],
		"expint_e1":             ExpintE1[float64],
		"gamma_p":               GammaP[float64],
		"gamma_q":               GammaQ[float64],
		"digamma":               Digamma[float64],
		"trigamma":              Trigamma[float64],
		"polygamma":             Polygamma[float64],
		"hurwitz_zeta":          HurwitzZeta[float64],
		"zeta":                  Zeta[float64],
		"zetac":                 Zetac[float64],
		"dilog":                 Dilog[float64],
		"dirichlet_eta":         DirichletEta[float64],
	}
	files := []string{"beta", "beta_inc_inv", "erf", "erf_inv", "erfcx", "gamma", "gamma_inv", "gamma_ratio", "incomplete_beta", "incomplete_gamma", "polygamma"}
	names := map[string]bool{}
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	for _, file := range files {
		source, err := fs.ReadFile(os.DirFS("../src"), file+".rs")
		require(t, err == nil, err)
		source = []byte(strings.SplitN(string(source), "#[cfg(test)]", 2)[0])
		for _, match := range declaration.FindAllSubmatch(source, -1) {
			name := string(match[1])
			require(t, !names[name], "duplicate Rust function", name)
			names[name] = true
			require(t, ports[name] != nil, "missing Go function", name)
		}
	}
	require(t, len(names) == 44 && len(ports) == len(names), len(names), len(ports))
	for name := range ports {
		require(t, names[name], "extra Go function", name)
	}
}
