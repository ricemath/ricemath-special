package special

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type smoothCase struct {
	name  string
	plain func(float64) (float64, error)
	u     func(Measured) Result
	prop  func(v, s []float64, c [][]float64) Result
}

func smoothTable() []smoothCase {
	return []smoothCase{
		{"erf", Erf[float64], ErfU, ErfPropagate},
		{"erfc", Erfc[float64], ErfcU, ErfcPropagate},
		{"erf_inv", ErfInv[float64], ErfInvU, ErfInvPropagate},
		{"erfc_inv", ErfcInv[float64], ErfcInvU, ErfcInvPropagate},
		{"normal_quantile", NormalQuantile[float64], NormalQuantileU, NormalQuantilePropagate},
		{"normal_quantile_upper", NormalQuantileUpper[float64], NormalQuantileUpperU, NormalQuantileUpperPropagate},
		{"ln_normal_quantile", LnNormalQuantile[float64], LnNormalQuantileU, LnNormalQuantilePropagate},
		{"erfcx", Erfcx[float64], ErfcxU, ErfcxPropagate},
		{"dawson", Dawson[float64], DawsonU, DawsonPropagate},
		{"erfi", Erfi[float64], ErfiU, ErfiPropagate},
		{"ln_erfc", LnErfc[float64], LnErfcU, LnErfcPropagate},
		{"normal_cdf", NormalCdf[float64], NormalCdfU, NormalCdfPropagate},
		{"ln_normal_cdf", LnNormalCdf[float64], LnNormalCdfU, LnNormalCdfPropagate},
		{"gamma", Gamma[float64], GammaU, GammaPropagate},
		{"ln_gamma", LnGamma[float64], LnGammaU, LnGammaPropagate},
		{"digamma", Digamma[float64], DigammaU, DigammaPropagate},
		{"trigamma", Trigamma[float64], TrigammaU, TrigammaPropagate},
		{"dilog", Dilog[float64], DilogU, DilogPropagate},
		{"struve_h0", StruveH0[float64], StruveH0U, StruveH0Propagate},
		{"struve_h1", StruveH1[float64], StruveH1U, StruveH1Propagate},
		{"struve_l0", StruveL0[float64], StruveL0U, StruveL0Propagate},
		{"struve_l1", StruveL1[float64], StruveL1U, StruveL1Propagate},
	}
}

func relOK(got, want, tol float64) bool {
	return math.Abs(got-want) <= tol*math.Abs(want)+1e-300
}

func TestSmoothReferenceReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/uncertain_reference.tsv"))
	byName := map[string]smoothCase{}
	for _, c := range smoothTable() {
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
		if !ok || strings.Contains(f[1], "|") {
			continue
		}
		seen[base]++
		checkSmoothRow(t, base, line, f, c)
	}
	for _, c := range smoothTable() {
		if seen[c.name] == 0 {
			t.Errorf("no reference row for %s", c.name)
		}
	}
}

func checkSmoothRow(t *testing.T, base, line string, f []string, c smoothCase) {
	t.Helper()
	x, e1 := strconv.ParseFloat(f[1], 64)
	want, e2 := strconv.ParseFloat(f[2], 64)
	d, e3 := strconv.ParseFloat(f[3], 64)
	if e1 != nil || e2 != nil || e3 != nil {
		t.Fatalf("bad row %q", line)
	}
	plain, err := c.plain(x)
	if err != nil {
		t.Fatalf("%s(%v): %v", base, x, err)
	}
	u := c.u(Measured{x, 0.01})
	p := c.prop([]float64{x}, []float64{0.01}, nil)
	if u.Err != nil || p.Err != nil {
		t.Fatalf("%s(%v): %v %v", base, x, u.Err, p.Err)
	}
	if math.Float64bits(u.Value) != math.Float64bits(plain) || math.Float64bits(p.Value) != math.Float64bits(plain) {
		t.Errorf("%s(%v): nominal bits differ", base, x)
	}
	if !relOK(plain, want, 1e-12) {
		t.Errorf("%s(%v): value %v vs %v", base, x, plain, want)
	}
	if !relOK(p.Gradient[0], d, 1e-9) {
		t.Errorf("%s(%v): gradient %v vs %v", base, x, p.Gradient[0], d)
	}
	if !relOK(p.StdDev, math.Abs(d)*0.01, 1e-9) || u.StdDev != p.StdDev {
		t.Errorf("%s(%v): std_dev %v %v vs %v", base, x, u.StdDev, p.StdDev, math.Abs(d)*0.01)
	}
	if ex := c.u(Exact(x)); ex.StdDev != 0 || ex.Err != nil || math.Float64bits(ex.Value) != math.Float64bits(plain) {
		t.Errorf("%s(%v): exact input", base, x)
	}
}

func TestSmoothCorrelationAndBadInputs(t *testing.T) {
	p := ErfPropagate([]float64{0.3}, []float64{0.1}, [][]float64{{1}})
	q := ErfPropagate([]float64{0.3}, []float64{0.1}, nil)
	if p.Err != nil || p.StdDev != q.StdDev || p.StdDev != math.Abs(p.Gradient[0])*0.1 {
		t.Errorf("1x1 correlation: %v %v", p, q)
	}
	var bc *BadCorrelationError
	if r := ErfPropagate([]float64{0.3}, []float64{0.1}, [][]float64{{2}}); !errors.As(r.Err, &bc) {
		t.Errorf("want BadCorrelationError, got %v", r.Err)
	}
	var bs *BadStdDevError
	if r := ErfU(Measured{1, -1}); !errors.As(r.Err, &bs) {
		t.Errorf("want BadStdDevError, got %v", r.Err)
	}
	if r := ErfPropagate([]float64{1}, []float64{math.NaN()}, nil); !errors.As(r.Err, &bs) || bs.Input != "x" {
		t.Errorf("want BadStdDevError for x, got %v", r.Err)
	}
	var in *InvalidInputError
	if r := ErfU(Measured{math.Inf(1), 0}); !errors.As(r.Err, &in) || !errors.Is(r.Err, ErrInvalidInput) {
		t.Errorf("want InvalidInputError, got %v", r.Err)
	}
	if r := ErfPropagate(nil, nil, nil); !errors.As(r.Err, &in) {
		t.Errorf("want InvalidInputError for empty slices, got %v", r.Err)
	}
	var nv *NoValueError
	if r := ErfInvU(Measured{1, 0}); !errors.As(r.Err, &nv) {
		t.Errorf("erf_inv(1): want NoValueError, got %v", r.Err)
	}
}

func TestSmoothDiagnostics(t *testing.T) {
	var un *UnavailableError
	if r := GammaU(Measured{-2.01, 0.01}); !errors.As(r.Err, &un) || !strings.Contains(un.Reason, "pole") {
		t.Errorf("gamma near pole: %v", r.Err)
	}
	if r := GammaU(Measured{-2.01, 0}); r.Err != nil {
		t.Errorf("exact input near a pole must work: %v", r.Err)
	}
	r := ErfInvU(Measured{0.99, 0.01})
	if r.Err != nil || r.Warning == nil || r.Warning.String() != "near_limit: p" {
		t.Errorf("erf_inv near limit: %v", r)
	}
	if rw := ErfInvU(Measured{0.1, 0.01}); rw.Warning != nil {
		t.Errorf("unexpected warning: %v", rw.Warning)
	}
	r = DilogU(Measured{0.95, 0.03})
	if r.Err != nil || r.Warning == nil || r.Warning.Input != "x" {
		t.Errorf("dilog near 1: %v", r)
	}
	if r := DilogU(Measured{1, 0.01}); !errors.As(r.Err, &un) {
		t.Errorf("dilog slope at 1: %v", r.Err)
	}
	if r := DilogU(Measured{1, 0}); r.Err != nil || r.Value == 0 {
		t.Errorf("exact dilog(1): %v", r)
	}
	if r := ErfcxU(Measured{-30, 0.1}); r.Err == nil {
		t.Errorf("erfcx overflow must error")
	}
	if r := ErfcxU(Measured{-30, 0}); r.Err == nil {
		t.Errorf("erfcx overflow must error also for an exact input")
	}
}

func TestSmoothMatchesGradientFormula(t *testing.T) {
	pts := map[string]float64{
		"gamma": 2.3, "ln_gamma": 2.3, "digamma": 2.3, "trigamma": 2.3,
		"erfc_inv": 0.7, "ln_normal_quantile": -0.9, "erf_inv": 0.4,
	}
	for _, c := range smoothTable() {
		x, ok := pts[c.name]
		if !ok {
			x = 0.4
		}
		a := c.prop([]float64{x}, []float64{0.02}, [][]float64{{1}})
		if a.Err != nil {
			t.Fatalf("%s: %v", c.name, a.Err)
		}
		h := 1e-5
		yp := must1(c.plain(x + h))
		ym := must1(c.plain(x - h))
		if !relOK(a.Gradient[0], (yp-ym)/(2*h), 1e-5) {
			t.Errorf("%s: gradient %v vs difference %v", c.name, a.Gradient[0], (yp-ym)/(2*h))
		}
		if !relOK(a.StdDev, math.Abs(a.Gradient[0])*0.02, 1e-15) {
			t.Errorf("%s: std_dev formula", c.name)
		}
	}
}
