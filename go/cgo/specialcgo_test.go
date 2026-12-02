//go:build cgo

package specialcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	special "github.com/ricemath/ricemath-special-rust/go"
	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

// Each row covers both concrete C entry points and both pure Go precisions.
type function struct {
	name  string
	names []string
	calls [4]any
}

func functions() []function {
	return []function{
		{"gamma", []string{"x"}, [4]any{special.Gamma[float64], Gamma, special.Gamma[float32], GammaF32}},
		{"ln_gamma", []string{"x"}, [4]any{special.LnGamma[float64], LnGamma, special.LnGamma[float32], LnGammaF32}},
		{"gamma_sign", []string{"x"}, [4]any{special.GammaSign[float64], GammaSign, special.GammaSign[float32], GammaSignF32}},
		{"digamma", []string{"x"}, [4]any{special.Digamma[float64], Digamma, special.Digamma[float32], DigammaF32}},
		{"trigamma", []string{"x"}, [4]any{special.Trigamma[float64], Trigamma, special.Trigamma[float32], TrigammaF32}},
		{"erf", []string{"x"}, [4]any{special.Erf[float64], Erf, special.Erf[float32], ErfF32}},
		{"erfc", []string{"x"}, [4]any{special.Erfc[float64], Erfc, special.Erfc[float32], ErfcF32}},
		{"erfcx", []string{"x"}, [4]any{special.Erfcx[float64], Erfcx, special.Erfcx[float32], ErfcxF32}},
		{"dawson", []string{"x"}, [4]any{special.Dawson[float64], Dawson, special.Dawson[float32], DawsonF32}},
		{"erf_inv", []string{"p"}, [4]any{special.ErfInv[float64], ErfInv, special.ErfInv[float32], ErfInvF32}},
		{"erfc_inv", []string{"q"}, [4]any{special.ErfcInv[float64], ErfcInv, special.ErfcInv[float32], ErfcInvF32}},
		{"beta", []string{"a", "b"}, [4]any{special.Beta[float64], Beta, special.Beta[float32], BetaF32}},
		{"ln_beta", []string{"a", "b"}, [4]any{special.LnBeta[float64], LnBeta, special.LnBeta[float32], LnBetaF32}},
		{"gamma_ratio", []string{"a", "b"}, [4]any{special.GammaRatio[float64], GammaRatio, special.GammaRatio[float32], GammaRatioF32}},
		{"pochhammer", []string{"x", "n"}, [4]any{special.Pochhammer[float64], Pochhammer, special.Pochhammer[float32], PochhammerF32}},
		{"gamma_p", []string{"a", "x"}, [4]any{special.GammaP[float64], GammaP, special.GammaP[float32], GammaPF32}},
		{"gamma_q", []string{"a", "x"}, [4]any{special.GammaQ[float64], GammaQ, special.GammaQ[float32], GammaQF32}},
		{"gamma_p_inv", []string{"a", "p"}, [4]any{special.GammaPInv[float64], GammaPInv, special.GammaPInv[float32], GammaPInvF32}},
		{"gamma_q_inv", []string{"a", "q"}, [4]any{special.GammaQInv[float64], GammaQInv, special.GammaQInv[float32], GammaQInvF32}},
		{"beta_inc", []string{"a", "b", "x"}, [4]any{special.BetaInc[float64], BetaInc, special.BetaInc[float32], BetaIncF32}},
		{"beta_inc_inv", []string{"a", "b", "p"}, [4]any{special.BetaIncInv[float64], BetaIncInv, special.BetaIncInv[float32], BetaIncInvF32}},
	}
}

// Reflection adapts unary, binary and ternary public signatures only in tests.
func evaluate(f any, a []float64) (float64, error) {
	call := reflect.ValueOf(f)
	args := make([]reflect.Value, len(a))
	for i, x := range a {
		args[i] = reflect.ValueOf(x).Convert(call.Type().In(i))
	}
	out := call.Call(args)
	var err error
	if !out[1].IsNil() {
		err = out[1].Interface().(error)
	}
	return out[0].Convert(reflect.TypeFor[float64]()).Float(), err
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

func arguments(t testing.TB, tab *fixture.Table, row []string, count int) []float64 {
	t.Helper()
	a := make([]float64, count)
	for i, name := range []string{"a1", "a2", "a3"}[:count] {
		a[i] = number(t, row[tab.Col(name)])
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
	agreement(t, "values.tsv", 0, math.Ldexp(1, -52))
	agreement(t, "values_f32.tsv", 2, math.Ldexp(1, -23))
}

func agreement(t *testing.T, file string, precision int, eps float64) {
	t.Helper()
	tab := table(t, file)
	total, equal := 0, 0
	for _, f := range functions() {
		t.Run(file+"/"+f.name, func(t *testing.T) {
			rows := 0
			for _, row := range tab.Rows {
				col := func(key string) string { return row[tab.Col(key)] }
				if col("function") != f.name {
					continue
				}
				rows++
				a := arguments(t, tab, row, len(f.names))
				g, ge := evaluate(f.calls[precision], a)
				c, ce := evaluate(f.calls[precision+1], a)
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
	invalidInputs(t, 0)
	invalidInputs(t, 2)
}

func invalidInputs(t *testing.T, precision int) {
	t.Helper()
	for _, f := range functions() {
		for i, name := range f.names {
			for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
				a := make([]float64, len(f.names))
				for j := range a {
					a[j] = 0.5
				}
				a[i] = bad
				_, ge := evaluate(f.calls[precision], a)
				_, ce := evaluate(f.calls[precision+1], a)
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
			invalidInputs(t, 2*(worker%2))
			x := float64(worker+1) / 10
			want, _ := special.Erf(x)
			got, err := Erf(x)
			if err != nil || math.Abs(got-want) > 1e-14 {
				t.Errorf("Erf(%g)=%g, %v; want %g", x, got, err, want)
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
