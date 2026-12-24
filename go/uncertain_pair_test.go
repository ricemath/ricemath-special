package special

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type pairCase struct {
	name  string
	plain func(a, b float64) (float64, error)
	u     func(a, b Measured) Result
	prop  func(v, s []float64, c [][]float64) Result
}

func pairTable() []pairCase {
	return []pairCase{
		{"beta", Beta[float64], BetaU, BetaPropagate},
		{"ln_beta", LnBeta[float64], LnBetaU, LnBetaPropagate},
		{"gamma_ratio", GammaRatio[float64], GammaRatioU, GammaRatioPropagate},
		{"pochhammer", Pochhammer[float64], PochhammerU, PochhammerPropagate},
		{"ln_pochhammer", LnPochhammer[float64], LnPochhammerU, LnPochhammerPropagate},
		{"binomial", Binomial[float64], BinomialU, BinomialPropagate},
		{"ln_binomial", LnBinomial[float64], LnBinomialU, LnBinomialPropagate},
	}
}

func parsePair(t *testing.T, s string) (float64, float64) {
	t.Helper()
	p := strings.Split(s, "|")
	a, e1 := strconv.ParseFloat(p[0], 64)
	b, e2 := strconv.ParseFloat(p[1], 64)
	if e1 != nil || e2 != nil {
		t.Fatalf("bad pair %q", s)
	}
	return a, b
}

func TestPairReferenceReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/uncertain_reference.tsv"))
	byName := map[string]pairCase{}
	for _, c := range pairTable() {
		byName[c.name] = c
	}
	seen := map[string]int{}
	for _, line := range strings.Split(data, "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		base := strings.TrimSuffix(strings.TrimSuffix(f[0], "_propagate"), "_u")
		c, ok := byName[base]
		if !ok || !strings.Contains(f[1], "|") {
			continue
		}
		seen[base]++
		a, b := parsePair(t, f[1])
		da, db := parsePair(t, f[3])
		want, _ := strconv.ParseFloat(f[2], 64)
		plain, err := c.plain(a, b)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		u := c.u(Measured{a, 0.01}, Measured{b, 0.02})
		p := c.prop([]float64{a, b}, []float64{0.01, 0.02}, nil)
		if u.Err != nil || p.Err != nil {
			t.Fatalf("%s: %v %v", line, u.Err, p.Err)
		}
		if math.Float64bits(u.Value) != math.Float64bits(plain) || math.Float64bits(p.Value) != math.Float64bits(plain) {
			t.Errorf("%s: nominal bits differ", line)
		}
		sd := math.Hypot(da*0.01, db*0.02)
		if !relOK(plain, want, 1e-12) || !relOK(p.Gradient[0], da, 1e-9) || !relOK(p.Gradient[1], db, 1e-9) ||
			!relOK(p.StdDev, sd, 1e-9) || u.StdDev != p.StdDev {
			t.Errorf("%s: got %v %v std %v want std %v", line, plain, p.Gradient, p.StdDev, sd)
		}
	}
	for _, c := range pairTable() {
		if seen[c.name] == 0 {
			t.Errorf("no reference row for %s", c.name)
		}
	}
}

func TestPairCorrelationAndDiagnostics(t *testing.T) {
	v, s := []float64{2.5, 3.5}, []float64{0.1, 0.2}
	ind := BetaPropagate(v, s, nil)
	rho := BetaPropagate(v, s, [][]float64{{1, 0.5}, {0.5, 1}})
	g := ind.Gradient
	want := math.Sqrt(math.Pow(g[0]*0.1, 2) + math.Pow(g[1]*0.2, 2) + 2*0.5*g[0]*g[1]*0.1*0.2)
	if rho.Err != nil || !relOK(rho.StdDev, want, 1e-12) {
		t.Errorf("correlated std_dev %v want %v", rho.StdDev, want)
	}
	if ex := BetaU(Exact(2), Exact(3)); ex.StdDev != 0 || ex.Err != nil {
		t.Errorf("exact inputs: %v", ex)
	}
	var bc *BadCorrelationError
	if r := BetaPropagate(v, s, [][]float64{{1, 2}, {2, 1}}); !errors.As(r.Err, &bc) {
		t.Errorf("want BadCorrelationError, got %v", r.Err)
	}
	var bs *BadStdDevError
	if r := BetaU(Measured{1, 0.1}, Measured{1, -1}); !errors.As(r.Err, &bs) || bs.Input != "b" {
		t.Errorf("want BadStdDevError for b, got %v", r.Err)
	}
	var in *InvalidInputError
	if r := BetaU(Measured{-1, 0}, Measured{1, 0}); !errors.As(r.Err, &in) || in.Name != "a" {
		t.Errorf("want InvalidInputError for a, got %v", r.Err)
	}
	if r := BetaPropagate([]float64{1}, []float64{0}, nil); !errors.As(r.Err, &in) {
		t.Errorf("want InvalidInputError for a short slice, got %v", r.Err)
	}
	r := BetaU(Measured{0.15, 0.1}, Measured{2, 0.01})
	if r.Err != nil || r.Warning == nil || r.Warning.String() != "near_limit: a" {
		t.Errorf("near limit: %v", r)
	}
	for _, c := range pairTable() {
		a := c.prop([]float64{2.5, 3.5}, []float64{0, 0}, nil)
		if a.Err != nil || a.StdDev != 0 || len(a.Gradient) != 2 {
			t.Errorf("%s: exact propagate %v", c.name, a)
		}
	}
}
