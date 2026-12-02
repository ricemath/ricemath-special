//go:build cgo

package specialcgo

import (
	"errors"
	"math"
	"strings"
	"sync"
	"testing"

	special "github.com/ricemath/ricemath-special-rust/go"
	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

type function[T special.Float] struct {
	name            string
	names           []string
	goCall, cgoCall func([]T) (T, error)
}

func one[T special.Float](f func(T) (T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) { return f(a[0]) }
}

func two[T special.Float](f func(T, T) (T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) { return f(a[0], a[1]) }
}

func three[T special.Float](f func(T, T, T) (T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) { return f(a[0], a[1], a[2]) }
}

func functions() []function[float64] {
	return []function[float64]{
		{"gamma", []string{"x"}, one(special.Gamma[float64]), one(Gamma)},
		{"ln_gamma", []string{"x"}, one(special.LnGamma[float64]), one(LnGamma)},
		{"gamma_sign", []string{"x"}, one(special.GammaSign[float64]), one(GammaSign)},
		{"digamma", []string{"x"}, one(special.Digamma[float64]), one(Digamma)},
		{"trigamma", []string{"x"}, one(special.Trigamma[float64]), one(Trigamma)},
		{"erf", []string{"x"}, one(special.Erf[float64]), one(Erf)},
		{"erfc", []string{"x"}, one(special.Erfc[float64]), one(Erfc)},
		{"erfcx", []string{"x"}, one(special.Erfcx[float64]), one(Erfcx)},
		{"dawson", []string{"x"}, one(special.Dawson[float64]), one(Dawson)},
		{"erf_inv", []string{"p"}, one(special.ErfInv[float64]), one(ErfInv)},
		{"erfc_inv", []string{"q"}, one(special.ErfcInv[float64]), one(ErfcInv)},
		{"beta", []string{"a", "b"}, two(special.Beta[float64]), two(Beta)},
		{"ln_beta", []string{"a", "b"}, two(special.LnBeta[float64]), two(LnBeta)},
		{"gamma_ratio", []string{"a", "b"}, two(special.GammaRatio[float64]), two(GammaRatio)},
		{"pochhammer", []string{"x", "n"}, two(special.Pochhammer[float64]), two(Pochhammer)},
		{"gamma_p", []string{"a", "x"}, two(special.GammaP[float64]), two(GammaP)},
		{"gamma_q", []string{"a", "x"}, two(special.GammaQ[float64]), two(GammaQ)},
		{"gamma_p_inv", []string{"a", "p"}, two(special.GammaPInv[float64]), two(GammaPInv)},
		{"gamma_q_inv", []string{"a", "q"}, two(special.GammaQInv[float64]), two(GammaQInv)},
		{"beta_inc", []string{"a", "b", "x"}, three(special.BetaInc[float64]), three(BetaInc)},
		{"beta_inc_inv", []string{"a", "b", "p"}, three(special.BetaIncInv[float64]), three(BetaIncInv)},
	}
}

func functionsF32() []function[float32] {
	return []function[float32]{
		{"gamma", []string{"x"}, one(special.Gamma[float32]), one(GammaF32)},
		{"ln_gamma", []string{"x"}, one(special.LnGamma[float32]), one(LnGammaF32)},
		{"gamma_sign", []string{"x"}, one(special.GammaSign[float32]), one(GammaSignF32)},
		{"digamma", []string{"x"}, one(special.Digamma[float32]), one(DigammaF32)},
		{"trigamma", []string{"x"}, one(special.Trigamma[float32]), one(TrigammaF32)},
		{"erf", []string{"x"}, one(special.Erf[float32]), one(ErfF32)},
		{"erfc", []string{"x"}, one(special.Erfc[float32]), one(ErfcF32)},
		{"erfcx", []string{"x"}, one(special.Erfcx[float32]), one(ErfcxF32)},
		{"dawson", []string{"x"}, one(special.Dawson[float32]), one(DawsonF32)},
		{"erf_inv", []string{"p"}, one(special.ErfInv[float32]), one(ErfInvF32)},
		{"erfc_inv", []string{"q"}, one(special.ErfcInv[float32]), one(ErfcInvF32)},
		{"beta", []string{"a", "b"}, two(special.Beta[float32]), two(BetaF32)},
		{"ln_beta", []string{"a", "b"}, two(special.LnBeta[float32]), two(LnBetaF32)},
		{"gamma_ratio", []string{"a", "b"}, two(special.GammaRatio[float32]), two(GammaRatioF32)},
		{"pochhammer", []string{"x", "n"}, two(special.Pochhammer[float32]), two(PochhammerF32)},
		{"gamma_p", []string{"a", "x"}, two(special.GammaP[float32]), two(GammaPF32)},
		{"gamma_q", []string{"a", "x"}, two(special.GammaQ[float32]), two(GammaQF32)},
		{"gamma_p_inv", []string{"a", "p"}, two(special.GammaPInv[float32]), two(GammaPInvF32)},
		{"gamma_q_inv", []string{"a", "q"}, two(special.GammaQInv[float32]), two(GammaQInvF32)},
		{"beta_inc", []string{"a", "b", "x"}, three(special.BetaInc[float32]), three(BetaIncF32)},
		{"beta_inc_inv", []string{"a", "b", "p"}, three(special.BetaIncInv[float32]), three(BetaIncInvF32)},
	}
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func table(t testing.TB, file string) *fixture.Table {
	t.Helper()
	v, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func arguments[T special.Float](t testing.TB, tab *fixture.Table, row []string, count int) []T {
	t.Helper()
	a := make([]T, count)
	for i, name := range []string{"a1", "a2", "a3"}[:count] {
		a[i] = T(number(t, row[tab.Col(name)]))
	}
	return a
}

func errorKind(err error) string {
	switch {
	case err == nil:
		return "ok"
	case errors.Is(err, special.ErrInvalidInput):
		return "InvalidInput"
	case errors.Is(err, special.ErrNoValue):
		return "NoValue"
	case errors.Is(err, special.ErrNoConvergence):
		return "NoConvergence"
	default:
		return "unknown"
	}
}

// Given every wrapped fixture row, both implementations satisfy its oracle bound.
func TestAgreement(t *testing.T) {
	agreement(t, "values.tsv", functions(), math.Ldexp(1, -52))
	agreement(t, "values_f32.tsv", functionsF32(), math.Ldexp(1, -23))
}

func agreement[T special.Float](t *testing.T, file string, fs []function[T], eps float64) {
	t.Helper()
	tab := table(t, file)
	total, equal := 0, 0
	for _, f := range fs {
		t.Run(file+"/"+f.name, func(t *testing.T) {
			rows := 0
			for _, row := range tab.Rows {
				col := func(key string) string { return row[tab.Col(key)] }
				if col("function") != f.name {
					continue
				}
				rows++
				a := arguments[T](t, tab, row, len(f.names))
				g, ge := f.goCall(a)
				c, ce := f.cgoCall(a)
				if errorKind(ge) != errorKind(ce) {
					t.Errorf("%v: Go %v, cgo %v", a, ge, ce)
					continue
				}
				if want := col("error"); want != "-" {
					kind, name, _ := strings.Cut(want, ":")
					if errorKind(ce) != kind {
						t.Errorf("%v: want %s, got %v", a, want, ce)
					}
					if kind == "InvalidInput" {
						var input *special.InvalidInputError
						if !errors.As(ce, &input) || input.Name != name {
							t.Errorf("%v: want %s, got %v", a, want, ce)
						}
					}
					continue
				}
				if ge != nil || ce != nil {
					t.Errorf("%v: unexpected errors %v, %v", a, ge, ce)
					continue
				}
				oracle := number(t, col("o"))
				bound := number(t, col("k")) * eps * number(t, col("scale"))
				if !(math.Abs(float64(g)-oracle) <= bound && math.Abs(float64(c)-oracle) <= bound && math.Abs(float64(g)-float64(c)) <= 2*bound) {
					t.Errorf("%v: Go %g, cgo %g, oracle %g, bound %g", a, g, c, oracle, bound)
				}
				total++
				if math.Float64bits(float64(g)) == math.Float64bits(float64(c)) {
					equal++
				}
			}
			if rows == 0 {
				t.Fatal("no fixture rows")
			}
		})
	}
	t.Logf("%s: equal bits %d/%d value rows", file, equal, total)
}

// Given invalid arguments in each position, errors.As preserves the input name.
func TestInvalidInput(t *testing.T) {
	invalidInputs(t, functions())
	invalidInputs(t, functionsF32())
}

func invalidInputs[T special.Float](t *testing.T, fs []function[T]) {
	t.Helper()
	for _, f := range fs {
		for i, name := range f.names {
			for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
				a := make([]T, len(f.names))
				for j := range a {
					a[j] = T(0.5)
				}
				a[i] = T(bad)
				_, ge := f.goCall(a)
				_, ce := f.cgoCall(a)
				var g, c *special.InvalidInputError
				if !errors.As(ge, &g) || !errors.As(ce, &c) || g.Name != name || c.Name != name || c.Reason == "" {
					t.Errorf("%s argument %s: Go %v, cgo %v", f.name, name, ge, ce)
				}
			}
		}
	}
}

// Given eight concurrent callers, each value or error belongs to its own call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for worker := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for iteration := range 32 {
				x := float64(worker+iteration+1) / 10
				want, _ := special.Erf(x)
				got, err := Erf(x)
				if err != nil || math.Abs(got-want) > 1e-14 {
					t.Errorf("Erf(%g)=%g, %v; want %g", x, got, err, want)
				}
				var input *special.InvalidInputError
				var callErr error
				if worker%2 == 0 {
					_, callErr = Beta(x, math.NaN())
				} else {
					_, callErr = GammaP(math.NaN(), x)
				}
				name := "a"
				if worker%2 == 0 {
					name = "b"
				}
				if !errors.As(callErr, &input) || input.Name != name {
					t.Errorf("worker %d: %v", worker, callErr)
				}
				got32, err32 := ErfF32(float32(x))
				want32, _ := special.Erf(float32(x))
				if err32 != nil || math.Abs(float64(got32-want32)) > 1e-6 {
					t.Errorf("ErfF32(%g)=%g, %v", x, got32, err32)
				}
				_, err32 = ErfcInvF32(float32(math.NaN()))
				if !errors.As(err32, &input) || input.Name != "q" {
					t.Errorf("worker %d f32: %v", worker, err32)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, f func(float64) (float64, error)) {
	tab := table(b, "values.tsv")
	for _, row := range tab.Rows {
		if row[tab.Col("function")] != name || row[tab.Col("error")] != "-" {
			continue
		}
		x := number(b, row[tab.Col("a1")])
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			if _, err := f(x); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no good fixture row")
}
func BenchmarkErfGo(b *testing.B)      { benchmark(b, "erf", special.Erf[float64]) }
func BenchmarkErfCgo(b *testing.B)     { benchmark(b, "erf", Erf) }
func BenchmarkDigammaGo(b *testing.B)  { benchmark(b, "digamma", special.Digamma[float64]) }
func BenchmarkDigammaCgo(b *testing.B) { benchmark(b, "digamma", Digamma) }
