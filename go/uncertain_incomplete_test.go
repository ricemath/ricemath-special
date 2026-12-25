package special

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type nCase struct {
	name  string
	n     int
	plain func(v []float64) (float64, error)
	u     func(m []Measured) Result
	prop  func(v, s []float64, c [][]float64) Result
}

func nTable() []nCase {
	return []nCase{
		{"gamma_p", 2, gammaPRule.plain, func(m []Measured) Result { return GammaPU(m[0], m[1]) }, GammaPPropagate},
		{"gamma_q", 2, gammaQRule.plain, func(m []Measured) Result { return GammaQU(m[0], m[1]) }, GammaQPropagate},
		{"gamma_p_inv", 2, gammaPInvRule.plain, func(m []Measured) Result { return GammaPInvU(m[0], m[1]) }, GammaPInvPropagate},
		{"gamma_q_inv", 2, gammaQInvRule.plain, func(m []Measured) Result { return GammaQInvU(m[0], m[1]) }, GammaQInvPropagate},
		{"beta_inc", 3, betaIncRule.plain, func(m []Measured) Result { return BetaIncU(m[0], m[1], m[2]) }, BetaIncPropagate},
		{"beta_inc_c", 3, betaIncCRule.plain, func(m []Measured) Result { return BetaIncCU(m[0], m[1], m[2]) }, BetaIncCPropagate},
		{"beta_inc_inv", 3, betaIncInvRule.plain, func(m []Measured) Result { return BetaIncInvU(m[0], m[1], m[2]) }, BetaIncInvPropagate},
		{"student_t_cdf", 2, studentTRule.plain, func(m []Measured) Result { return StudentTCdfU(m[0], m[1]) }, StudentTCdfPropagate},
		{"f_cdf", 3, fCdfRule.plain, func(m []Measured) Result { return FCdfU(m[0], m[1], m[2]) }, FCdfPropagate},
	}
}

func parseVec(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, "|")
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		x, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatalf("bad number %q", p)
		}
		out = append(out, x)
	}
	return out
}

func TestIncompleteReferenceReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/uncertain_reference.tsv"))
	byName := map[string]nCase{}
	for _, c := range nTable() {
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
		v, d := parseVec(t, f[1]), parseVec(t, f[3])
		want, _ := strconv.ParseFloat(f[2], 64)
		s := make([]float64, c.n)
		m := make([]Measured, c.n)
		for i := range s {
			s[i] = 0.001 * float64(i+1)
			m[i] = Measured{v[i], s[i]}
		}
		plain, err := c.plain(v)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		u, p := c.u(m), c.prop(v, s, nil)
		if u.Err != nil || p.Err != nil {
			t.Fatalf("%s: %v %v", line, u.Err, p.Err)
		}
		if !sameBits(u.Value, plain) || !sameBits(p.Value, plain) {
			t.Errorf("%s: nominal bits differ", line)
		}
		checkRefRow(t, line, c, p, u, d, s, want, plain)
	}
	for _, c := range nTable() {
		if seen[c.name] == 0 {
			t.Errorf("no reference row for %s", c.name)
		}
	}
}

func TestIncompleteCorrelatedSeamAndLimit(t *testing.T) {
	// Correlated case.
	v, s := []float64{2.5, 3.5, 0.3}, []float64{0.1, 0.2, 0.02}
	ind := BetaIncPropagate(v, s, nil)
	corr := [][]float64{{1, 0.5, 0.1}, {0.5, 1, -0.2}, {0.1, -0.2, 1}}
	rho := BetaIncPropagate(v, s, corr)
	g := ind.Gradient
	var want float64
	for i := 0; i < 3; i++ {
		for j := 0; j < 3; j++ {
			want += g[i] * s[i] * corr[i][j] * g[j] * s[j]
		}
	}
	if rho.Err != nil || !relOK(rho.StdDev, math.Sqrt(want), 1e-12) {
		t.Errorf("correlated std_dev %v want %v", rho.StdDev, math.Sqrt(want))
	}
}

func TestIncompleteSeam(t *testing.T) {
	// Seam: x on both sides of (a+1)/(a+b+2) gives matching gradients.
	a, b := 2.5, 3.5
	seam := (a + 1) / (a + b + 2)
	lo := betaIncAB(a, b, seam-1e-9, 1-seam+1e-9)
	hi := betaIncAB(a, b, seam+1e-9, 1-seam-1e-9)
	for i := range lo {
		if !relOK(lo[i], hi[i], 1e-6) {
			t.Errorf("seam slope %d: %v vs %v", i, lo[i], hi[i])
		}
	}
	if r := BetaIncU(Measured{a, 0}, Measured{b, 0}, Measured{seam, 0.01}); r.Err != nil || !sameBits(r.Value, mustF(BetaInc(a, b, seam))) {
		t.Errorf("seam value: %v", r)
	}
}

func TestIncompleteLimitAndErrors(t *testing.T) {
	r := GammaPU(Measured{2, 0.01}, Measured{0.01, 0.01})
	if r.Err != nil || r.Warning == nil || r.Warning.String() != "near_limit: x" {
		t.Errorf("near limit: %v", r)
	}
	if r := BetaIncInvU(Measured{2, 0.01}, Measured{3, 0.01}, Measured{0.99, 0.01}); r.Err != nil || r.Warning == nil || r.Warning.Input != "p" {
		t.Errorf("near limit p: %v", r)
	}
	// Errors.
	var bs *BadStdDevError
	if r := FCdfU(Measured{4, 0.1}, Measured{6, -1}, Measured{2, 0}); !errors.As(r.Err, &bs) || bs.Input != "d2" {
		t.Errorf("want BadStdDevError for d2, got %v", r.Err)
	}
	var bc *BadCorrelationError
	if r := GammaPPropagate([]float64{2, 1}, []float64{.1, .1}, [][]float64{{1, 2}, {2, 1}}); !errors.As(r.Err, &bc) {
		t.Errorf("want BadCorrelationError, got %v", r.Err)
	}
	var in *InvalidInputError
	if r := GammaQPropagate([]float64{1}, []float64{0}, nil); !errors.As(r.Err, &in) {
		t.Errorf("want InvalidInputError, got %v", r.Err)
	}
	for _, c := range nTable() {
		x := make([]float64, c.n)
		copy(x, []float64{2.5, 0.3, 0.3})
		if c.n == 3 && (c.name == "f_cdf") {
			x = []float64{4, 6, 2}
		}
		if c.name == "student_t_cdf" {
			x = []float64{5, 1}
		}
		if a := c.prop(x, make([]float64, c.n), nil); a.Err != nil || a.StdDev != 0 || len(a.Gradient) != c.n {
			t.Errorf("%s: exact propagate %v", c.name, a)
		}
	}
}

func mustF(y float64, err error) float64 {
	if err != nil {
		panic(err)
	}
	return y
}

func checkRefRow(t *testing.T, line string, c nCase, p, u Result, d, s []float64, want, plain float64) {
	t.Helper()
	var sum float64
	for i := range d {
		sum += d[i] * s[i] * d[i] * s[i]
		if !relOK(p.Gradient[i], d[i], 1e-8) {
			t.Errorf("%s: gradient[%d] %v want %v", line, i, p.Gradient[i], d[i])
		}
	}
	if !relOK(plain, want, 1e-11) || !relOK(p.StdDev, math.Sqrt(sum), 1e-8) || u.StdDev != p.StdDev {
		t.Errorf("%s (%s): got %v std %v want std %v", line, c.name, plain, p.StdDev, math.Sqrt(sum))
	}
}
