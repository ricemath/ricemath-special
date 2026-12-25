package special

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// tailCase describes one new function: the first nExact inputs are exact and stay out of the gradient.
type tailCase struct {
	name   string
	nExact int
	plain  func(v []float64) (float64, error)
	u      func(v, s []float64) Result
	prop   func(v, s []float64, c [][]float64) Result
}

func ms(v, s []float64) []Measured {
	m := make([]Measured, len(v))
	for i := range v {
		m[i] = Measured{v[i], s[i]}
	}
	return m
}

func tailTable() []tailCase {
	return []tailCase{
		{
			"f_sf", 0, fSfRule.plain,
			func(v, s []float64) Result { m := ms(v, s); return FSfU(m[0], m[1], m[2]) }, FSfPropagate,
		},
		{
			"binomial_cdf", 2, binomialCdfRule.plain,
			func(v, s []float64) Result { return BinomialCdfU(v[0], v[1], Measured{v[2], s[2]}) },
			func(v, s []float64, c [][]float64) Result {
				return BinomialCdfPropagate(v[0], v[1], v[2:], s[2:], c)
			},
		},
		{
			"expint_en", 1, expintRule.plain,
			func(v, s []float64) Result { return ExpintEnU(uint32(v[0]), Measured{v[1], s[1]}) },
			func(v, s []float64, c [][]float64) Result { return ExpintEnPropagate(uint32(v[0]), v[1:], s[1:], c) },
		},
		{
			"polygamma", 1, polygammaRule.plain,
			func(v, s []float64) Result { return PolygammaU(uint32(v[0]), Measured{v[1], s[1]}) },
			func(v, s []float64, c [][]float64) Result { return PolygammaPropagate(uint32(v[0]), v[1:], s[1:], c) },
		},
		{
			"hurwitz_zeta", 0, hurwitzRule.plain,
			func(v, s []float64) Result { m := ms(v, s); return HurwitzZetaU(m[0], m[1]) }, HurwitzZetaPropagate,
		},
		{"zeta", 0, func(v []float64) (float64, error) { return zetaRule.plain(v[0]) }, func(v, s []float64) Result { return ZetaU(Measured{v[0], s[0]}) }, ZetaPropagate},
		{"zetac", 0, func(v []float64) (float64, error) { return zetacRule.plain(v[0]) }, func(v, s []float64) Result { return ZetacU(Measured{v[0], s[0]}) }, ZetacPropagate},
		{
			"dirichlet_eta", 0, func(v []float64) (float64, error) { return etaRule.plain(v[0]) },
			func(v, s []float64) Result { return DirichletEtaU(Measured{v[0], s[0]}) }, DirichletEtaPropagate,
		},
	}
}

func TestTailReferenceReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/uncertain_reference.tsv"))
	byName := map[string]tailCase{}
	for _, c := range tailTable() {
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
		if !ok || (f[0] != base+"_u" && f[0] != base+"_propagate") {
			continue
		}
		seen[base]++
		v := parseVec(t, f[1])
		s := make([]float64, len(v))
		for i := c.nExact; i < len(v); i++ {
			s[i] = 0.001 * float64(i+1)
		}
		checkTailRow(t, line, c, v, s, f)
	}
	for _, c := range tailTable() {
		if seen[c.name] == 0 {
			t.Errorf("no reference row for %s", c.name)
		}
	}
}

func TestTailCorrelatedFSf(t *testing.T) {
	v, s := []float64{4, 6, 2}, []float64{0.1, 0.2, 0.05}
	corr := [][]float64{{1, 0.5, 0.1}, {0.5, 1, -0.2}, {0.1, -0.2, 1}}
	g := FSfPropagate(v, s, nil).Gradient
	var want float64
	for i := 0; i < 3; i++ {
		for j := 0; j < 3; j++ {
			want += g[i] * s[i] * corr[i][j] * g[j] * s[j]
		}
	}
	if r := FSfPropagate(v, s, corr); r.Err != nil || !relOK(r.StdDev, math.Sqrt(want), 1e-12) {
		t.Errorf("correlated std %v want %v", r.StdDev, math.Sqrt(want))
	}
	hv, hs := []float64{2.5, 1.5}, []float64{0.01, 0.02}
	hc := [][]float64{{1, 0.7}, {0.7, 1}}
	hg := HurwitzZetaPropagate(hv, hs, nil).Gradient
	hw := hg[0]*hg[0]*hs[0]*hs[0] + hg[1]*hg[1]*hs[1]*hs[1] + 2*0.7*hg[0]*hg[1]*hs[0]*hs[1]
	if r := HurwitzZetaPropagate(hv, hs, hc); r.Err != nil || !relOK(r.StdDev, math.Sqrt(hw), 1e-12) {
		t.Errorf("hurwitz correlated std %v want %v", r.StdDev, math.Sqrt(hw))
	}
}

func TestTailSeamAndNearLimit(t *testing.T) {
	// Seam of the series/continued fraction of the F slope: both sides of the seam agree.
	d1, d2 := 4.0, 6.0
	a, b := d1/2, d2/2
	seam := (a + 1) / (a + b + 2)
	xs := seam * d2 / (d1 * (1 - seam))
	lo := fGrad([]float64{d1, d2, xs * (1 - 1e-9)})
	hi := fGrad([]float64{d1, d2, xs * (1 + 1e-9)})
	for i := range lo {
		if !relOK(lo[i], hi[i], 1e-6) {
			t.Errorf("seam slope %d: %v vs %v", i, lo[i], hi[i])
		}
	}
	// The zeta sum switches from the direct terms to the tail at 10+s: the slope is smooth across n.
	for _, s := range []float64{1.5, 3, 7} {
		if a, b := dZetaSum(s, 1), dZetaSum(s+1e-9, 1); !relOK(a, b, 1e-6) {
			t.Errorf("zeta seam %v: %v vs %v", s, a, b)
		}
	}
	// Near limit.
	if r := ExpintE1U(Measured{0.01, 0.01}); r.Err != nil || r.Warning == nil || r.Warning.String() != "near_limit: x" {
		t.Errorf("e1 near limit: %v", r)
	}
	if r := BinomialCdfU(3, 10, Measured{0.99, 0.01}); r.Err != nil || r.Warning == nil || r.Warning.Input != "p" {
		t.Errorf("binomial near limit: %v", r)
	}
	if r := HurwitzZetaU(Measured{1.01, 0.01}, Measured{1.5, 0.01}); r.Err != nil || r.Warning == nil || r.Warning.Input != "s" {
		t.Errorf("hurwitz near limit: %v", r)
	}
	if r := PolygammaU(3, Measured{0.01, 0.01}); r.Err != nil || r.Warning == nil || r.Warning.Input != "x" {
		t.Errorf("polygamma near limit: %v", r)
	}
	if r := FSfU(Measured{4, 0.1}, Measured{6, 0.1}, Measured{0.01, 0.01}); r.Err != nil || r.Warning == nil || r.Warning.Input != "x" {
		t.Errorf("f_sf near limit: %v", r)
	}
}

func TestTailErrorsAndDelegation(t *testing.T) {
	var un *UnavailableError
	if r := ZetaU(Measured{1.001, 0.01}); !errors.As(r.Err, &un) {
		t.Errorf("zeta pole: %v", r)
	}
	if r := ZetacPropagate([]float64{1.001}, []float64{0.01}, nil); !errors.As(r.Err, &un) {
		t.Errorf("zetac pole: %v", r)
	}
	if r := PolygammaU(64, Measured{2, 0.1}); !errors.As(r.Err, &un) {
		t.Errorf("polygamma n=64 slope: %v", r)
	}
	var bs *BadStdDevError
	if r := ExpintEnU(2, Measured{1, -1}); !errors.As(r.Err, &bs) {
		t.Errorf("bad sd: %v", r)
	}
	var bc *BadCorrelationError
	if r := PolygammaPropagate(3, []float64{1.5}, []float64{0.1}, [][]float64{{2}}); !errors.As(r.Err, &bc) {
		t.Errorf("bad corr: %v", r)
	}
	var in *InvalidInputError
	if r := ZetaPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(r.Err, &in) {
		t.Errorf("bad size: %v", r)
	}
	for n, want := range map[uint32]Result{0: DigammaU(Measured{1.5, 0.01}), 1: TrigammaU(Measured{1.5, 0.01})} {
		if got := PolygammaU(n, Measured{1.5, 0.01}); got.Value != want.Value || got.StdDev != want.StdDev {
			t.Errorf("polygamma n=%d delegation: %v vs %v", n, got, want)
		}
	}
	// Exact inputs: a std_dev of 0 gives 0 and a full gradient.
	if r := PolygammaPropagate(2, []float64{1.5}, []float64{0}, nil); r.Err != nil || r.StdDev != 0 || len(r.Gradient) != 1 || r.Gradient[0] <= 0 {
		t.Errorf("exact polygamma: %v", r)
	}
	if r := ExpintEnU(0, Measured{1.5, 0.01}); r.Err != nil || r.StdDev <= 0 {
		t.Errorf("expint n=0: %v", r)
	}
}

func checkTailRow(t *testing.T, line string, c tailCase, v, s []float64, f []string) {
	t.Helper()
	want, _ := strconv.ParseFloat(f[2], 64)
	plain, err := c.plain(v)
	if err != nil {
		t.Fatalf("%s: %v", line, err)
	}
	u, p := c.u(v, s), c.prop(v, s, nil)
	if u.Err != nil || p.Err != nil {
		t.Fatalf("%s: %v %v", line, u.Err, p.Err)
	}
	if !sameBits(u.Value, plain) || !sameBits(p.Value, plain) {
		t.Errorf("%s: nominal bits differ", line)
	}
	if !relOK(plain, want, 1e-11) {
		t.Errorf("%s: plain %v want %v", line, plain, want)
	}
	var sum float64
	d := strings.Split(f[3], "|")
	if len(p.Gradient) != len(v)-c.nExact {
		t.Fatalf("%s: gradient size %d", line, len(p.Gradient))
	}
	for i := c.nExact; i < len(v); i++ {
		di, err := strconv.ParseFloat(d[i], 64)
		if err != nil {
			t.Fatalf("%s: bad derivative", line)
		}
		if !relOK(p.Gradient[i-c.nExact], di, 1e-8) {
			t.Errorf("%s: gradient[%d] %v want %v", line, i, p.Gradient[i-c.nExact], di)
		}
		sum += di * di * s[i] * s[i]
	}
	if !relOK(p.StdDev, math.Sqrt(sum), 1e-8) || u.StdDev != p.StdDev {
		t.Errorf("%s: std %v/%v want %v", line, u.StdDev, p.StdDev, math.Sqrt(sum))
	}
}
