//go:build cgo && ricemath_capi

package specialcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"testing"

	special "ricemath.com/special"
	"ricemath.com/special/internal/fixture"
)

// Each row covers both concrete C entry points and both pure Go precisions.
type function struct {
	name  string
	names []string
	calls [4]any
}

var functions = []function{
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

// Reflection adapts unary, binary and ternary public signatures only in tests.
func evaluate(f any, a []float64) (float64, error) {
	call := reflect.ValueOf(f)
	args := make([]reflect.Value, len(a))
	for i, x := range a {
		args[i] = reflect.ValueOf(x).Convert(call.Type().In(i))
	}
	out := call.Call(args)
	err, ok := out[1].Interface().(error)
	if !ok && !out[1].IsNil() {
		panic("the second result is not an error")
	}
	return out[0].Convert(reflect.TypeFor[float64]()).Float(), err
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	check(t, err == nil && ok, "number", s, err)
	return v
}

func table(t testing.TB, file string) *fixture.Table {
	t.Helper()
	v, err := fixture.Read("../testdata/fixtures/" + file)
	check(t, err == nil, err)
	return v
}

// Given eight concurrent callers, all fixture results and input errors stay local.
func TestAgreement(t *testing.T) {
	for worker := range 8 {
		t.Run(fmt.Sprint(worker), func(t *testing.T) {
			t.Parallel()
			agreement(t, "values.tsv", 0, math.Ldexp(1, -52), worker)
			agreement(t, "values_f32.tsv", 2, math.Ldexp(1, -23), worker)
		})
	}
}

func agreement(t *testing.T, file string, precision int, eps float64, worker int) {
	t.Helper()
	tab := table(t, file)
	total, equal := 0, 0
	// Rotate the functions so callers start with different valid and invalid inputs.
	for offset := range functions {
		f := functions[(worker+offset)%len(functions)]
		invalidInputs(t, precision, &f)
		rows := 0
		for _, row := range tab.Rows {
			col := func(key string) string { return row[tab.Col(key)] }
			if col("function") != f.name {
				continue
			}
			rows++
			a := make([]float64, len(f.names))
			for i, key := range []string{"a1", "a2", "a3"}[:len(a)] {
				a[i] = number(t, col(key))
			}
			g, ge := evaluate(f.calls[precision], a)
			c, ce := evaluate(f.calls[precision+1], a)
			check(t, reflect.TypeOf(ge) == reflect.TypeOf(ce), f.name, a, ge, ce)
			if ge != nil {
				continue
			}
			oracle := number(t, col("o"))
			bound := number(t, col("k")) * eps * number(t, col("scale"))
			check(t, math.Abs(g-oracle) <= bound && math.Abs(c-oracle) <= bound && math.Abs(g-c) <= 2*bound, a, g, c, oracle, bound)
			total++
			if math.Float64bits(g) == math.Float64bits(c) {
				equal++
			}
		}
		check(t, rows > 0, "no fixture rows", f.name)
	}
	t.Logf("%s: equal bits %d/%d value rows", file, equal, total)
}

// Check all invalid positions in both precisions, also from concurrent callers.
func invalidInputs(t *testing.T, precision int, f *function) {
	t.Helper()
	for i, name := range f.names {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			a := []float64{0.5, 0.5, 0.5}[:len(f.names)]
			a[i] = bad
			_, ge := evaluate(f.calls[precision], a)
			_, ce := evaluate(f.calls[precision+1], a)
			var g, c *special.InvalidInputError
			check(t, errors.As(ge, &g) && errors.As(ce, &c) && g.Name == name && c.Name == name && c.Reason != "", f.name, name, ge, ce)
		}
	}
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
			_, err := f(x)
			check(b, err == nil, err)
		}
		return
	}
	b.Fatal("no good fixture row")
}
func BenchmarkErfGo(b *testing.B)      { benchmark(b, "erf", special.Erf[float64]) }
func BenchmarkErfCgo(b *testing.B)     { benchmark(b, "erf", Erf) }
func BenchmarkDigammaGo(b *testing.B)  { benchmark(b, "digamma", special.Digamma[float64]) }
func BenchmarkDigammaCgo(b *testing.B) { benchmark(b, "digamma", Digamma) }

func check(t testing.TB, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

// Given a column with one bad row, when the Go call over the C library runs, then the good rows
// equal the pure Go bulk call, the status marks the bad row, and a constant column is widened.
func TestCallArrayOverC(t *testing.T) {
	x := []float64{1, 2.5, math.NaN(), 4}
	value, status, err := CallArray("ln_gamma", x)
	if err != nil {
		t.Fatal(err)
	}
	want, wantStatus, _ := special.CallArray("ln_gamma", x)
	for i := range x {
		if status[i] != wantStatus[i] || (status[i] == 0 && value[i] != want[i]) {
			t.Errorf("row %d: C %g/%d, Go %g/%d", i, value[i], status[i], want[i], wantStatus[i])
		}
	}
	if status[2] != special.StatusInvalidInput || !math.IsNaN(value[2]) {
		t.Errorf("bad row: %g/%d", value[2], status[2])
	}
	two, _, err := CallArray("gamma_p", []float64{2.5}, []float64{0.5, 1, 2})
	if err != nil || len(two) != 3 {
		t.Fatalf("constant column: %v %v", two, err)
	}
	if _, _, err := CallArray("nope", x); !errors.Is(err, special.ErrBulkCall) {
		t.Errorf("unknown function: %v", err)
	}
}
